//! Carries calls and answers between a request's handler and the task that owns the WebSocket.

use std::collections::HashMap;
use std::future;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::ws::Message;
use protocol::{HostResponse, ReadFileResult, ReceivedParams, ServerRequest};
use serde_json::Value;
use tokio::sync::{Notify, mpsc, oneshot, watch};
use tokio::time::timeout;

use crate::error::Error;

/// In bytes. The host has the same limit, so change both together.
pub const CONTENT_LIMIT: usize = 5 * 1024 * 1024;
const PIECE_SIZE: usize = 64 * 1024;
// With more unconfirmed, a ping and other calls' messages would wait longer behind a file.
const WINDOW: usize = 4 * PIECE_SIZE;
// With a longer queue, another call's message would wait behind more pieces of a file.
const QUEUE_LENGTH: usize = 1;

/// Holds the content for `readFile`, and the `result` for any other call.
#[derive(Debug)]
pub struct Answer {
    pub result: Value,
    pub content: Vec<u8>,
}

/// The sending end of a connection's call queue, not the connection itself.
#[derive(Debug)]
pub struct Connection {
    queue: mpsc::Sender<Outgoing>,
    silence_limit: Duration,
    last_id: u32,
}

impl Connection {
    pub fn new(silence_limit: Duration) -> (Connection, mpsc::Receiver<Outgoing>) {
        let (queue, outgoing) = mpsc::channel(QUEUE_LENGTH);
        let connection = Connection {
            queue,
            silence_limit,
            last_id: 0,
        };
        (connection, outgoing)
    }

    pub fn next_call(&mut self) -> NextCall {
        self.last_id = self.last_id.wrapping_add(1);
        NextCall {
            id: self.last_id,
            queue: self.queue.clone(),
            silence_limit: self.silence_limit,
        }
    }
}

/// Kept apart from its connection, whose lock can't be held while the call waits.
#[derive(Debug)]
pub struct NextCall {
    id: u32,
    queue: mpsc::Sender<Outgoing>,
    silence_limit: Duration,
}

impl NextCall {
    /// Sends the call with its content, and waits for the answer.
    ///
    /// The call goes on when the returned future is dropped.
    ///
    /// # Errors
    /// If the connection ends, the call makes no progress for the silence limit, the host answers
    /// with an error, or its answer is invalid.
    pub async fn make(
        self,
        request: impl FnOnce(u32) -> ServerRequest,
        content: Bytes,
    ) -> Result<Answer, Error> {
        let request = request(self.id);
        tokio::spawn(self.run(request, content))
            .await
            .expect("the task of a call neither panics nor is cancelled")
    }

    async fn run(self, request: ServerRequest, content: Bytes) -> Result<Answer, Error> {
        let progress = Arc::new(Notify::new());
        let (outcome, final_outcome) = oneshot::channel();
        let (confirmed_size, mut confirmations) = watch::channel(0_usize);
        let waiting = WaitingCall {
            outcome,
            progress: Arc::clone(&progress),
            confirmed_size,
            reads_content: matches!(request, ServerRequest::ReadFile { .. }),
            partial: None,
        };
        let text = serde_json::to_string(&request).expect("a call is always valid JSON");
        let first = Outgoing {
            message: Message::text(text),
            progress: Arc::clone(&progress),
            new_call: Some((self.id, waiting)),
        };
        let pieces = content.chunks(PIECE_SIZE).map(|piece| Outgoing {
            message: Message::binary([&self.id.to_be_bytes(), piece].concat()),
            progress: Arc::clone(&progress),
            new_call: None,
        });

        let sending = async {
            if self.queue.send(first).await.is_ok() {
                for (offset, piece) in (0..).step_by(PIECE_SIZE).zip(pieces) {
                    let open = |&size: &usize| offset < size.saturating_add(WINDOW);
                    if confirmations.wait_for(open).await.is_err() {
                        break;
                    }
                    if self.queue.send(piece).await.is_err() {
                        break;
                    }
                }
            }
            // Only the outcome ends the call, and after a failed wait or send it is already there.
            future::pending().await
        };
        tokio::select! {
            // An outcome that is already there wins over the silence limit and over sending more.
            biased;
            outcome = final_outcome => outcome.unwrap_or(Err(Error::HostDisconnected)),
            () = stalled(&progress, self.silence_limit) => Err(Error::CallStalled),
            never = sending => never,
        }
    }
}

async fn stalled(progress: &Notify, limit: Duration) {
    while timeout(limit, progress.notified()).await.is_ok() {}
}

#[derive(Debug)]
pub struct Outgoing {
    message: Message,
    progress: Arc<Notify>,
    new_call: Option<(u32, WaitingCall)>,
}

#[derive(Debug)]
struct WaitingCall {
    outcome: oneshot::Sender<Result<Answer, Error>>,
    progress: Arc<Notify>,
    confirmed_size: watch::Sender<usize>,
    reads_content: bool,
    /// The answer whose content is still arriving, and the announced size.
    partial: Option<(Answer, usize)>,
}

impl WaitingCall {
    fn finish(self, outcome: Result<Answer, Error>) {
        let _ = self.outcome.send(outcome);
    }
}

/// Fails every call in it with `Error::HostDisconnected` when dropped.
#[derive(Debug, Default)]
pub struct WaitingCalls(HashMap<u32, WaitingCall>);

impl WaitingCalls {
    /// Returns what to send, and what to notify once it is sent.
    pub fn take(&mut self, outgoing: Outgoing) -> (Message, Arc<Notify>) {
        if let Some((id, call)) = outgoing.new_call {
            self.0.retain(|_, call| !call.outcome.is_closed());
            self.0.insert(id, call);
        }
        (outgoing.message, outgoing.progress)
    }

    pub fn receive_text(&mut self, text: &str) {
        match serde_json::from_str(text) {
            Ok(HostResponse::Result { id, result, .. }) => self.receive_result(id, result),
            Ok(HostResponse::Error { id, error, .. }) => self.fail(id, Error::Call(error)),
            Err(_) => {
                if let Some(id) = numeric_id(text) {
                    self.fail(id, Error::InvalidAnswer);
                }
            }
        }
    }

    /// Returns the confirmation to send, if the call takes the piece.
    pub fn receive_binary(&mut self, frame: &[u8]) -> Option<ReceivedParams> {
        let (id, piece) = frame.split_first_chunk()?;
        let id = u32::from_be_bytes(*id);
        let mut call = self.0.remove(&id)?;
        call.progress.notify_one();
        match call.partial.take() {
            Some((mut answer, size)) if answer.content.len() + piece.len() <= size => {
                answer.content.extend_from_slice(piece);
                let received_size = u32::try_from(answer.content.len())
                    .expect("the content is at most CONTENT_LIMIT");
                self.keep_until_complete(id, call, answer, size);
                Some(ReceivedParams { id, received_size })
            }
            _ => {
                call.finish(Err(Error::UnannouncedContent));
                None
            }
        }
    }

    pub fn receive_confirmation(&mut self, ReceivedParams { id, received_size }: ReceivedParams) {
        if let Some(call) = self.0.get(&id) {
            call.progress.notify_one();
            call.confirmed_size
                .send_modify(|size| *size = (*size).max(received_size as usize));
        }
    }

    fn receive_result(&mut self, id: u32, result: Value) {
        let Some(call) = self.0.remove(&id) else {
            return;
        };
        call.progress.notify_one();
        if call.partial.is_some() {
            return call.finish(Err(Error::InvalidAnswer));
        }
        if !call.reads_content {
            let answer = Answer {
                result,
                content: Vec::new(),
            };
            return call.finish(Ok(answer));
        }
        let Ok(ReadFileResult { content_size }) = serde_json::from_value(result) else {
            return call.finish(Err(Error::WrongResult));
        };
        let size = content_size as usize;
        if size > CONTENT_LIMIT {
            return call.finish(Err(Error::OversizedContent));
        }
        let answer = Answer {
            result: Value::Null,
            content: Vec::with_capacity(size),
        };
        self.keep_until_complete(id, call, answer, size);
    }

    fn keep_until_complete(&mut self, id: u32, mut call: WaitingCall, answer: Answer, size: usize) {
        if answer.content.len() < size {
            call.partial = Some((answer, size));
            self.0.insert(id, call);
        } else {
            call.finish(Ok(answer));
        }
    }

    fn fail(&mut self, id: u32, error: Error) {
        if let Some(call) = self.0.remove(&id) {
            call.finish(Err(error));
        }
    }
}

fn numeric_id(text: &str) -> Option<u32> {
    let message: Value = serde_json::from_str(text).ok()?;
    u32::try_from(message.get("id")?.as_u64()?).ok()
}

#[cfg(test)]
mod tests {
    use protocol::{JsonRpcVersion, WriteFileParams};

    use super::*;

    const WAIT_LIMIT: Duration = Duration::from_secs(10);

    #[tokio::test]
    async fn sends_all_content_after_its_caller_is_gone() {
        let (mut connection, mut outgoing) = Connection::new(WAIT_LIMIT);
        let next_call = connection.next_call();
        drop(connection);
        let call = next_call.make(
            |id| ServerRequest::WriteFile {
                jsonrpc: JsonRpcVersion::V2,
                id,
                params: WriteFileParams {
                    path: "a".to_owned(),
                    content_size: 196_608,
                },
            },
            vec![7; 196_608].into(),
        );

        let first = tokio::select! {
            answer = call => panic!("the call ended with {answer:?}"),
            // Holds the waiting call, as the socket's task does.
            first = outgoing.recv() => first,
        };
        assert!(first.is_some());

        for piece in 1..=3 {
            let next = timeout(WAIT_LIMIT, outgoing.recv()).await;
            assert!(matches!(next, Ok(Some(_))), "piece {piece}: {next:?}");
        }
    }
}
