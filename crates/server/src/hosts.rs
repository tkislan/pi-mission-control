use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use axum::Json;
use axum::body::Bytes;
use axum::extract::State;
use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade, close_code};
use axum::response::Response;
use diesel::prelude::*;
use diesel::upsert::excluded;
use diesel_async::pooled_connection::deadpool::Pool;
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use protocol::{Host, HostNotification, HostState, Registration};
use tokio::time::timeout;
use uuid::Uuid;

use crate::api_key::KeyOwner;
use crate::error::Error;
use crate::schema::hosts;

const REGISTRATION_LIMIT: Duration = Duration::from_secs(10);
const PINGS_BEFORE_GONE: u32 = 3;

#[derive(Clone, Default)]
pub struct ConnectedHosts(Arc<Mutex<HashSet<(Uuid, String)>>>);

impl ConnectedHosts {
    fn add(&self, user_id: Uuid, name: &str) -> Option<ConnectedHostGuard> {
        let host = (user_id, name.to_owned());
        self.lock()
            .insert(host.clone())
            .then(|| ConnectedHostGuard {
                connected_hosts: self.clone(),
                host,
            })
    }

    fn lock(&self) -> MutexGuard<'_, HashSet<(Uuid, String)>> {
        self.0
            .lock()
            .expect("no code can panic while it holds the lock")
    }
}

struct ConnectedHostGuard {
    connected_hosts: ConnectedHosts,
    host: (Uuid, String),
}

impl Drop for ConnectedHostGuard {
    fn drop(&mut self) {
        self.connected_hosts.lock().remove(&self.host);
    }
}

pub async fn list(
    KeyOwner(user_id): KeyOwner,
    State(pool): State<Pool<AsyncPgConnection>>,
    State(connected_hosts): State<ConnectedHosts>,
) -> Result<Json<Vec<Host>>, Error> {
    let hosts: Vec<(String, String)> = hosts::table
        .filter(hosts::user_id.eq(user_id))
        .order(hosts::name)
        .select((hosts::name, hosts::hostname))
        .load(&mut pool.get().await?)
        .await?;

    let connected = connected_hosts.lock();
    let hosts = hosts.into_iter().map(|(name, hostname)| Host {
        state: if connected.contains(&(user_id, name.clone())) {
            HostState::Online
        } else {
            HostState::Offline
        },
        name,
        hostname,
        git_status: None,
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
        let registration = timeout(REGISTRATION_LIMIT, receive_registration(&mut socket)).await;
        let Ok(Some(registration)) = registration else {
            return refuse(socket, "expected a valid register message with a name").await;
        };
        let Some(_connected) = connected_hosts.add(user_id, &registration.name) else {
            return refuse(socket, "a host with this name is already connected").await;
        };
        if let Err(error) = save(&pool, user_id, &registration).await {
            tracing::error!("{error}");
            return;
        }
        wait_until_gone(&mut socket, silence_limit).await;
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
                return Some(params).filter(|registration| !registration.name.trim().is_empty());
            }
            Message::Ping(_) | Message::Pong(_) => {}
            Message::Binary(_) | Message::Close(_) => return None,
        }
    }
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

async fn wait_until_gone(socket: &mut WebSocket, silence_limit: Duration) {
    let mut silent_periods = 0;
    while silent_periods <= PINGS_BEFORE_GONE {
        let next_message = async {
            if silent_periods > 0 {
                socket.send(Message::Ping(Bytes::new())).await.ok()?;
            }
            socket.recv().await?.ok()
        };
        match timeout(silence_limit / (PINGS_BEFORE_GONE + 1), next_message).await {
            // axum answers a close frame only on the next read.
            Ok(Some(_)) => silent_periods = 0,
            Ok(None) => return,
            Err(_) => silent_periods += 1,
        }
    }
}
