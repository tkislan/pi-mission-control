//! Carries calls and answers between a request's handler and the task that owns the WebSocket.

use std::collections::HashMap;
use std::time::Duration;

use axum::extract::ws::Message;
use protocol::{HostResponse, ServerRequest};
use serde_json::Value;
use tokio::sync::{mpsc, oneshot};
use tokio::time::timeout;

use crate::error::Error;

// A longer queue would hold more calls that are sent although their requests have ended.
const QUEUE_LENGTH: usize = 1;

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
    /// Sends the call, and waits for the host's result.
    ///
    /// # Errors
    /// If the connection ends, the call isn't answered within the silence limit, the host answers
    /// with an error, or its answer is invalid.
    pub async fn make(self, request: impl FnOnce(u32) -> ServerRequest) -> Result<Value, Error> {
        let (outcome, final_outcome) = oneshot::channel();
        let text = serde_json::to_string(&request(self.id)).expect("a call is always valid JSON");
        let outgoing = Outgoing {
            id: self.id,
            message: Message::text(text),
            outcome,
        };

        let answer = async {
            // A closed queue drops `outcome`, which ends the wait below.
            let _ = self.queue.send(outgoing).await;
            final_outcome.await.unwrap_or(Err(Error::HostDisconnected))
        };
        timeout(self.silence_limit, answer)
            .await
            .unwrap_or(Err(Error::CallTimedOut))
    }
}

#[derive(Debug)]
pub struct Outgoing {
    id: u32,
    message: Message,
    outcome: oneshot::Sender<Result<Value, Error>>,
}

/// Fails every call in it with `Error::HostDisconnected` when dropped.
#[derive(Debug, Default)]
pub struct WaitingCalls(HashMap<u32, oneshot::Sender<Result<Value, Error>>>);

impl WaitingCalls {
    /// Starts waiting for the call's answer, and returns the message to send.
    pub fn take(&mut self, outgoing: Outgoing) -> Message {
        self.0.retain(|_, outcome| !outcome.is_closed());
        self.0.insert(outgoing.id, outgoing.outcome);
        outgoing.message
    }

    pub fn receive_text(&mut self, text: &str) {
        match serde_json::from_str(text) {
            Ok(HostResponse::Result { id, result, .. }) => self.finish(id, Ok(result)),
            Ok(HostResponse::Error { id, error, .. }) => self.finish(id, Err(Error::Call(error))),
            Err(_) => {
                if let Some(id) = call_id(text) {
                    self.finish(id, Err(Error::InvalidAnswer));
                }
            }
        }
    }

    fn finish(&mut self, id: u32, outcome: Result<Value, Error>) {
        if let Some(call) = self.0.remove(&id) {
            let _ = call.send(outcome);
        }
    }
}

fn call_id(text: &str) -> Option<u32> {
    let message: Value = serde_json::from_str(text).ok()?;
    u32::try_from(message.get("id")?.as_u64()?).ok()
}

#[cfg(test)]
#[path = "calls_tests.rs"]
mod tests;
