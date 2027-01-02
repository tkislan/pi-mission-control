use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::State;
use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade, close_code};
use axum::response::Response;
use axum::{Extension, Json};
use diesel::prelude::*;
use diesel::upsert::excluded;
use diesel_async::pooled_connection::deadpool::Pool;
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use protocol::{
    GitStatus, Host, HostNotification, HostState, JsonRpcVersion, Registration, ServerMessage,
    ServerNotification,
};
use regex::Regex;
use tokio::sync::{broadcast, mpsc};
use tokio::time::{Instant, sleep_until, timeout, timeout_at};
use uuid::Uuid;

use crate::api_key::KeyOwner;
use crate::calls::{Connection, NextCall, Notifications, Outgoing, WaitingCalls};
use crate::error::Error;
use crate::schema::hosts;
use crate::token::Claims;

const REGISTRATION_TIMEOUT: Duration = Duration::from_secs(10);
const PINGS_BEFORE_GONE: u32 = 3;

static HOST_NAME_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("^[a-z0-9_-]+$").expect("the pattern is a valid regex"));

#[derive(Clone, Default)]
pub struct ConnectedHosts(Arc<Mutex<HashMap<(Uuid, String), HostMemory>>>);

#[derive(Default)]
struct HostMemory {
    connection: Option<Connection>,
    last_git_status: Option<GitStatus>,
    terminals: Vec<String>,
}

impl ConnectedHosts {
    pub fn next_call(&self, user_id: Uuid, name: &str) -> Result<NextCall, Error> {
        let mut hosts = self.lock();
        let memory = hosts.get_mut(&(user_id, name.to_owned()));
        let connection = memory.and_then(|memory| memory.connection.as_mut());
        connection
            .map(Connection::next_call)
            .ok_or(Error::HostNotConnected)
    }

    pub fn watch_terminals(
        &self,
        user_id: Uuid,
        name: &str,
    ) -> Result<(broadcast::Receiver<Arc<HostNotification>>, Notifications), Error> {
        let hosts = self.lock();
        let memory = hosts.get(&(user_id, name.to_owned()));
        memory
            .and_then(|memory| memory.connection.as_ref())
            .map(Connection::watch_terminals)
            .ok_or(Error::HostNotConnected)
    }

    fn add(&self, user_id: Uuid, name: &str, connection: Connection) -> Option<ConnectedHostGuard> {
        let host = (user_id, name.to_owned());
        let mut hosts = self.lock();
        let memory = hosts.entry(host.clone()).or_default();
        if memory.connection.is_some() {
            return None;
        }
        memory.connection = Some(connection);
        Some(ConnectedHostGuard {
            connected_hosts: self.clone(),
            host,
        })
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<(Uuid, String), HostMemory>> {
        self.0
            .lock()
            .expect("no code can panic while it holds the lock")
    }
}

struct ConnectedHostGuard {
    connected_hosts: ConnectedHosts,
    host: (Uuid, String),
}

impl ConnectedHostGuard {
    fn set_git_status(&self, git_status: Option<GitStatus>) {
        if let Some(memory) = self.connected_hosts.lock().get_mut(&self.host) {
            memory.last_git_status = git_status;
        }
    }

    fn set_terminals(&self, terminals: Vec<String>) {
        if let Some(memory) = self.connected_hosts.lock().get_mut(&self.host) {
            memory.terminals = terminals;
        }
    }

    fn publish(&self, notification: HostNotification) {
        if let Some(memory) = self.connected_hosts.lock().get(&self.host)
            && let Some(connection) = &memory.connection
        {
            connection.publish(notification);
        }
    }
}

impl Drop for ConnectedHostGuard {
    fn drop(&mut self) {
        if let Some(memory) = self.connected_hosts.lock().get_mut(&self.host) {
            memory.connection = None;
            memory.terminals.clear();
        }
    }
}

pub async fn list(
    Extension(Claims { user_id, .. }): Extension<Claims>,
    State(pool): State<Pool<AsyncPgConnection>>,
    State(connected_hosts): State<ConnectedHosts>,
) -> Result<Json<Vec<Host>>, Error> {
    let hosts: Vec<(String, String)> = hosts::table
        .filter(hosts::user_id.eq(user_id))
        .order(hosts::name)
        .select((hosts::name, hosts::hostname))
        .load(&mut pool.get().await?)
        .await?;

    let memory = connected_hosts.lock();
    let hosts = hosts.into_iter().map(|(name, hostname)| {
        let host = (user_id, name);
        let memory = memory.get(&host);
        Host {
            state: if memory.is_some_and(|memory| memory.connection.is_some()) {
                HostState::Online
            } else {
                HostState::Offline
            },
            git_status: memory.and_then(|memory| memory.last_git_status.clone()),
            terminals: memory.map_or_else(Vec::new, |memory| memory.terminals.clone()),
            name: host.1,
            hostname,
        }
    });
    Ok(Json(hosts.collect()))
}

pub async fn connect(
    KeyOwner(user_id): KeyOwner,
    State(pool): State<Pool<AsyncPgConnection>>,
    State(connected_hosts): State<ConnectedHosts>,
    State(silence_limit): State<Duration>,
    upgrade: WebSocketUpgrade,
) -> Response {
    upgrade.on_upgrade(async move |mut socket| {
        let registration = timeout(REGISTRATION_TIMEOUT, receive_registration(&mut socket)).await;
        let Ok(Some(registration)) = registration else {
            let reason = "expected a valid register message with a name of only a-z, 0-9, - and _";
            return refuse(socket, reason).await;
        };
        let (connection, outgoing) = Connection::new(silence_limit);
        let Some(connected) = connected_hosts.add(user_id, &registration.name, connection) else {
            return refuse(socket, "a host with this name is already connected").await;
        };
        if let Err(error) = save(&pool, user_id, &registration).await {
            tracing::error!("{error}");
            return;
        }
        if send_registered(&mut socket).await.is_err() {
            return;
        }
        serve_until_gone(&mut socket, silence_limit, &connected, outgoing).await;
    })
}

async fn receive_registration(socket: &mut WebSocket) -> Option<Registration> {
    loop {
        match socket.recv().await?.ok()? {
            Message::Text(text) => {
                let HostNotification::Register { params, .. } = serde_json::from_str(&text).ok()?
                else {
                    return None;
                };
                return Some(params)
                    .filter(|registration| HOST_NAME_REGEX.is_match(&registration.name));
            }
            Message::Ping(_) | Message::Pong(_) => {}
            Message::Binary(_) | Message::Close(_) => return None,
        }
    }
}

async fn send_registered(socket: &mut WebSocket) -> Result<(), axum::Error> {
    let registered = ServerMessage::Notification(ServerNotification::Registered {
        jsonrpc: JsonRpcVersion::V2,
    });
    let text = serde_json::to_string(&registered).expect("a notification is always valid JSON");
    socket.send(Message::text(text)).await
}

/// `reason` can have at most 123 bytes, the limit of a WebSocket close frame.
async fn refuse(mut socket: WebSocket, reason: &'static str) {
    let frame = CloseFrame {
        code: close_code::POLICY,
        reason: reason.into(),
    };
    let _ = socket.send(Message::Close(Some(frame))).await;
}

async fn save(
    pool: &Pool<AsyncPgConnection>,
    user_id: Uuid,
    registration: &Registration,
) -> Result<(), Error> {
    diesel::insert_into(hosts::table)
        .values((
            hosts::user_id.eq(user_id),
            hosts::name.eq(&registration.name),
            hosts::hostname.eq(&registration.hostname),
        ))
        .on_conflict((hosts::user_id, hosts::name))
        .do_update()
        .set(hosts::hostname.eq(excluded(hosts::hostname)))
        .execute(&mut pool.get().await?)
        .await?;
    Ok(())
}

async fn serve_until_gone(
    socket: &mut WebSocket,
    silence_limit: Duration,
    host: &ConnectedHostGuard,
    mut outgoing: mpsc::Receiver<Outgoing>,
) {
    let mut waiting = WaitingCalls::default();
    let mut last_heard = Instant::now();
    let mut silent_periods = 0;
    loop {
        let gone_at = last_heard + silence_limit;
        let next_ping = last_heard + silence_limit / (PINGS_BEFORE_GONE + 1) * (silent_periods + 1);
        let message = tokio::select! {
            // A send can take long, so what the host sent meanwhile is read before the next send.
            biased;
            received = socket.recv() => {
                let Some(Ok(message)) = received else { return };
                if matches!(message, Message::Close(_)) {
                    // axum answers a close frame only on the next read.
                    let _ = timeout_at(gone_at, socket.recv()).await;
                    return;
                }
                last_heard = Instant::now();
                silent_periods = 0;
                receive(&message, host, &mut waiting);
                continue;
            }
            () = sleep_until(next_ping) => {
                silent_periods += 1;
                if silent_periods > PINGS_BEFORE_GONE {
                    return;
                }
                Message::Ping(Bytes::new())
            }
            Some(next) = outgoing.recv() => waiting.take(next),
        };
        let Ok(Ok(())) = timeout_at(gone_at, socket.send(message)).await else {
            return;
        };
    }
}

fn receive(message: &Message, host: &ConnectedHostGuard, waiting: &mut WaitingCalls) {
    if let Message::Text(text) = message {
        match serde_json::from_str(text) {
            Ok(HostNotification::GitStatus { params, .. }) => host.set_git_status(params.status),
            Ok(HostNotification::Terminals { params, .. }) => host.set_terminals(params.ids),
            Ok(
                notification @ (HostNotification::TerminalOutput { .. }
                | HostNotification::TerminalEnded { .. }),
            ) => host.publish(notification),
            Ok(HostNotification::Register { .. }) => {}
            Err(_) => waiting.receive_text(text),
        }
    }
}

#[cfg(test)]
#[path = "hosts_tests.rs"]
mod tests;
