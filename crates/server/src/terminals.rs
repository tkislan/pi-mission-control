use std::sync::Arc;
use std::time::Duration;

use axum::Extension;
use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade, close_code};
use axum::extract::{Path, State};
use axum::response::Response;
use jsonwebtoken::get_current_timestamp;
use protocol::{
    HostNotification, JsonRpcVersion, ServerNotification, TerminalInput, TerminalSize, TerminalText,
};
use tokio::sync::broadcast;
use tokio::time::timeout;

use crate::calls::Notifications;
use crate::error::Error;
use crate::hosts::ConnectedHosts;
use crate::token::Claims;

pub async fn connect(
    Extension(claims): Extension<Claims>,
    State(connected_hosts): State<ConnectedHosts>,
    Path((name, id)): Path<(String, String)>,
    upgrade: WebSocketUpgrade,
) -> Result<Response, Error> {
    let (from_host, to_host) = connected_hosts.watch_terminals(claims.user_id, &name)?;
    Ok(upgrade.on_upgrade(async move |socket| {
        let sign_in_left = claims.expires_at.saturating_sub(get_current_timestamp());
        let relay = relay(socket, id, from_host, to_host);
        let _ = timeout(Duration::from_secs(sign_in_left), relay).await;
    }))
}

/// A normal close tells the client that the terminal has ended.
async fn relay(
    mut socket: WebSocket,
    terminal_id: String,
    mut from_host: broadcast::Receiver<Arc<HostNotification>>,
    to_host: Notifications,
) {
    loop {
        tokio::select! {
            // axum answers a close frame only on the next read, and can't send after one.
            biased;
            received = socket.recv() => {
                let Some(Ok(message)) = received else { return };
                if let Message::Text(text) = message
                    && let Ok(input) = serde_json::from_str(&text)
                {
                    to_host.send(to_notification(terminal_id.clone(), input)).await;
                }
            }
            message = from_host.recv() => {
                let sent = match message.as_deref() {
                    Ok(HostNotification::TerminalOutput { params, .. })
                        if params.id == terminal_id =>
                    {
                        socket.send(Message::text(params.data.as_str())).await
                    }
                    Ok(HostNotification::TerminalEnded { params, .. })
                        if params.id == terminal_id =>
                    {
                        let ended = CloseFrame { code: close_code::NORMAL, reason: "".into() };
                        let _ = socket.send(Message::Close(Some(ended))).await;
                        return;
                    }
                    Ok(_) => Ok(()),
                    // The host has disconnected, or this client is too slow for the output.
                    Err(_) => return,
                };
                if sent.is_err() {
                    return;
                }
            }
        }
    }
}

fn to_notification(id: String, input: TerminalInput) -> ServerNotification {
    let jsonrpc = JsonRpcVersion::V2;
    match input {
        TerminalInput::Open { columns, rows } => ServerNotification::OpenTerminal {
            jsonrpc,
            params: TerminalSize { id, columns, rows },
        },
        TerminalInput::Attach { columns, rows } => ServerNotification::AttachTerminal {
            jsonrpc,
            params: TerminalSize { id, columns, rows },
        },
        TerminalInput::Resize { columns, rows } => ServerNotification::ResizeTerminal {
            jsonrpc,
            params: TerminalSize { id, columns, rows },
        },
        TerminalInput::Write(data) => ServerNotification::WriteTerminal {
            jsonrpc,
            params: TerminalText { id, data },
        },
    }
}

#[cfg(test)]
#[path = "terminals_tests.rs"]
mod tests;
