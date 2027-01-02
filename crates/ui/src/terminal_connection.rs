//! Connects a terminal's screen, which `terminal.js` shows with xterm.js, to its host.

use std::future::poll_fn;
use std::num::NonZeroU16;
use std::pin::pin;

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use futures_util::{FutureExt, SinkExt, StreamExt, select_biased};
use gloo_net::websocket::futures::WebSocket;
use gloo_net::websocket::{Message, State, WebSocketError};
use gloo_timers::future::TimeoutFuture;
use protocol::TerminalInput;
use serde::Deserialize;

use crate::api;
use crate::visitor::Visitor;

const RETRY_MS: u32 = 1_000;
/// xterm.js throws output away from 50 MB on, and needs seconds to show much less.
const MAX_WAITING: usize = 1_000_000;

/// Connects again and again, until the terminal has ended or the user is signed out.
///
/// # Errors
/// If the browser refuses `url`, for example because the terminal's ID has a `#`, or if `terminal.js` sends something
/// else than a size or a `ScreenEvent`.
pub async fn keep_connected(
    url: &str,
    screen: Eval,
    mut offline: Signal<bool>,
    mut visitor: Signal<Option<Visitor>>,
) -> Result<(), EvalError> {
    let mut screen = Screen::new(screen).await?;
    loop {
        let mut socket =
            WebSocket::open(url).map_err(|error| EvalError::Communication(error.to_string()))?;
        let opened = poll_fn(|context| socket.poll_ready_unpin(context).map(drop));
        screen.ignore_input_until(opened).await?;
        if matches!(socket.state(), State::Open) {
            offline.set(false);
        }
        send(&mut socket, &screen.start()).await;
        let has_ended = relay(&mut socket, &mut screen).await?;
        let was_offline = offline.replace(true);
        if has_ended {
            return screen.show_end();
        }
        if !was_offline {
            // The redraw after the next connection removes it.
            screen.show("\r\n[Not connected, trying again]")?;
        }

        // A browser doesn't tell why the server refused a WebSocket.
        let is_signed_out = async {
            TimeoutFuture::new(RETRY_MS).await;
            matches!(api::me().await, Ok(None))
        };
        if screen.ignore_input_until(is_signed_out).await? {
            visitor.set(Some(Visitor::SignedOut { error: None }));
            return Ok(());
        }
    }
}

/// Returns whether the terminal has ended, which the server tells with the close code 1000.
async fn relay(socket: &mut WebSocket, screen: &mut Screen) -> Result<bool, EvalError> {
    loop {
        select_biased! {
            input = pin!(screen.next_input().fuse()) => send(socket, &input?).await,
            message = socket.next().fuse() => match message {
                Some(Ok(Message::Text(output))) => screen.show_output(&output)?,
                Some(Err(WebSocketError::ConnectionClose(event))) => return Ok(event.code == 1000),
                None => return Ok(false),
                Some(_) => {}
            },
        }
    }
}

async fn send(socket: &mut WebSocket, input: &TerminalInput) {
    let text = serde_json::to_string(input).expect("an input is always valid JSON");
    // The browser refuses it only before the connection is open.
    let _ = socket.send(Message::Text(text)).await;
}

#[derive(Debug, Clone, Copy, Deserialize)]
struct Size {
    columns: NonZeroU16,
    rows: NonZeroU16,
}

/// What `terminal.js` reports.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
enum ScreenEvent {
    Resized(Size),
    Typed(String),
    /// As much of the output as JavaScript counts in a string's `length`.
    Drawn(usize),
}

struct Screen {
    eval: Eval,
    size: Size,
    has_output: bool,
    waiting: usize,
    is_behind: bool,
    is_incomplete: bool,
}

impl Screen {
    async fn new(mut eval: Eval) -> Result<Self, EvalError> {
        Ok(Self {
            size: eval.recv().await?,
            eval,
            has_output: false,
            waiting: 0,
            is_behind: false,
            is_incomplete: false,
        })
    }

    /// Asks for the current screen, which every connection has to start with.
    fn start(&self) -> TerminalInput {
        let Size { columns, rows } = self.size;
        if self.has_output {
            // A new shell would look like the one that has ended.
            TerminalInput::Attach { columns, rows }
        } else {
            TerminalInput::Open { columns, rows }
        }
    }

    /// Also asks for a redraw, once the screen has caught up after it fell behind.
    async fn next_input(&mut self) -> Result<TerminalInput, EvalError> {
        loop {
            match self.eval.recv().await? {
                ScreenEvent::Resized(size) => {
                    self.size = size;
                    let Size { columns, rows } = size;
                    return Ok(TerminalInput::Resize { columns, rows });
                }
                ScreenEvent::Typed(data) => return Ok(TerminalInput::Write(data)),
                ScreenEvent::Drawn(length) => {
                    self.waiting -= length;
                    if self.is_behind && self.waiting == 0 {
                        self.is_behind = false;
                        return Ok(self.start());
                    }
                }
            }
        }
    }

    /// Without a connection, the user can't see where the keys would end up.
    async fn ignore_input_until<T>(
        &mut self,
        work: impl Future<Output = T>,
    ) -> Result<T, EvalError> {
        let mut work = pin!(work.fuse());
        loop {
            select_biased! {
                result = work => return Ok(result),
                input = pin!(self.next_input().fuse()) => {
                    input?;
                }
            }
        }
    }

    fn show_output(&mut self, output: &str) -> Result<(), EvalError> {
        self.has_output = true;
        self.is_behind |= self.waiting > MAX_WAITING;
        // Every redraw starts with this, and has what was skipped before.
        if output.starts_with("\x1bc") {
            self.is_incomplete = false;
        }
        self.is_incomplete |= self.is_behind;
        if self.is_behind {
            return Ok(());
        }
        self.show(output)
    }

    fn show_end(&mut self) -> Result<(), EvalError> {
        self.show(if self.is_incomplete {
            "\r\n[This terminal has ended. Some of its last output was skipped.]"
        } else {
            "\r\n[This terminal has ended]"
        })
    }

    fn show(&mut self, text: &str) -> Result<(), EvalError> {
        self.waiting += text.encode_utf16().count();
        self.eval.send(text)
    }
}
