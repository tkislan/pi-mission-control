use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};

use argon2::{Argon2, Params, PasswordHasher};
use axum::Router;
use axum::body::Bytes;
use axum::extract::FromRef;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use futures_util::{SinkExt, StreamExt};
use jsonwebtoken::get_current_timestamp;
use reqwest::{Method, RequestBuilder, StatusCode};
use serde_json::{Value, json};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Semaphore;
use tokio::task::JoinHandle;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::client::ClientRequestBuilder;
use tokio_tungstenite::tungstenite::{self, Message};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};
use uuid::Uuid;

use crate::app::{App, router};
use crate::schema::{api_keys, users};
use crate::test_database::TestDatabase;
use crate::token::{Claims, SigningKey};

pub const KEY: &str = "some-key";
pub const USERNAME: &str = "someone";
pub const PASSWORD: &str = "a test password";
pub const LONG_SILENCE: Duration = Duration::from_secs(60);
pub const WAIT_LIMIT: Duration = Duration::from_secs(10);

pub type HostSocket = WebSocketStream<MaybeTlsStream<TcpStream>>;
pub type Pending = JoinHandle<reqwest::Result<reqwest::Response>>;

pub async fn send_json(socket: &mut HostSocket, message: &Value) {
    socket
        .send(Message::text(message.to_string()))
        .await
        .unwrap();
}

pub async fn send_result(socket: &mut HostSocket, id: u32, result: &Value) {
    send_json(
        socket,
        &json!({"jsonrpc": "2.0", "id": id, "result": result}),
    )
    .await;
}

pub struct TestServer {
    pub address: SocketAddr,
    pub signing_key: SigningKey,
    pub token: String,
    pub password_checks: Arc<Semaphore>,
    database: TestDatabase,
}

impl TestServer {
    pub async fn start(silence_limit: Duration) -> TestServer {
        TestServer::start_with(Ipv4Addr::LOCALHOST, silence_limit, |router| router).await
    }

    pub async fn start_with(
        ip: Ipv4Addr,
        silence_limit: Duration,
        extend: impl FnOnce(Router) -> Router,
    ) -> TestServer {
        let database = TestDatabase::create().await;
        let listener = TcpListener::bind((ip, 0)).await.unwrap();
        let address = listener.local_addr().unwrap();
        let signing_key = SigningKey::new("the signing key of the tests' server").unwrap();
        let app = App::new(&database.url(), signing_key.clone(), silence_limit);
        let password_checks = FromRef::from_ref(&app);
        let router = extend(router(app));
        tokio::spawn(async { axum::serve(listener, router).await });

        let mut server = TestServer {
            address,
            signing_key,
            token: String::new(),
            password_checks,
            database,
        };
        server.token = server.add_user(USERNAME, KEY).await;
        server
    }

    pub async fn add_user(&self, username: &str, key: &str) -> String {
        // The server's own settings take 0.4 seconds for each hash in a debug build.
        let lowest_cost = Params::new(Params::MIN_M_COST, 1, 1, None).unwrap();
        let password_hash = Argon2::from(lowest_cost)
            .hash_password(PASSWORD.as_bytes())
            .unwrap()
            .to_string();
        let mut connection = self.database.connect().await;
        let user_id: Uuid = diesel::insert_into(users::table)
            .values((
                users::username.eq(username),
                users::password_hash.eq(password_hash),
            ))
            .returning(users::id)
            .get_result(&mut connection)
            .await
            .unwrap();
        diesel::insert_into(api_keys::table)
            .values((api_keys::user_id.eq(user_id), api_keys::key.eq(key)))
            .execute(&mut connection)
            .await
            .unwrap();

        let now = get_current_timestamp();
        let claims = Claims::new(user_id, username.to_owned(), now).unwrap();
        self.signing_key.sign(&claims)
    }

    pub async fn open_socket(&self, key: Option<&str>) -> Result<HostSocket, tungstenite::Error> {
        let url = format!("ws://{}/api/hosts/connect", self.address);
        let mut request = ClientRequestBuilder::new(url.parse().unwrap());
        if let Some(key) = key {
            // reqwest sends `Bearer`, so the tests cover both spellings.
            request = request.with_header("Authorization", format!("bearer {key}"));
        }
        connect_async(request).await.map(|(socket, _)| socket)
    }

    pub async fn open_terminal(&self, host: &str, id: &str) -> HostSocket {
        let url = format!("ws://{}/api/hosts/{host}/terminals/{id}", self.address);
        let request = ClientRequestBuilder::new(url.parse().unwrap())
            .with_header("Authorization", format!("Bearer {}", self.token));
        connect_async(request).await.unwrap().0
    }

    pub async fn connect_host(&self, key: &str, name: &str, hostname: &str) -> HostSocket {
        let mut socket = self.open_socket(Some(key)).await.unwrap();
        let message = json!({
            "jsonrpc": "2.0",
            "method": "register",
            "params": {"name": name, "hostname": hostname},
        });
        send_json(&mut socket, &message).await;
        socket
    }

    pub async fn registered_host(&self) -> HostSocket {
        let mut host = self.connect_host(KEY, "build-box", "box-1").await;
        wait_until_registered(&mut host).await;
        host
    }

    pub fn request(&self, method: Method, path: &str) -> RequestBuilder {
        let url = format!("http://{}/api/hosts/{path}", self.address);
        reqwest::Client::new()
            .request(method, url)
            .bearer_auth(&self.token)
    }

    pub async fn get_hosts(&self, token: &str) -> reqwest::Response {
        let request = reqwest::Client::new().get(format!("http://{}/api/hosts", self.address));
        request.bearer_auth(token).send().await.unwrap()
    }

    pub async fn hosts(&self, token: &str) -> Value {
        self.get_hosts(token).await.json().await.unwrap()
    }

    pub async fn wait_for(&self, token: &str, expected: Value) {
        let start = Instant::now();
        loop {
            let hosts = self.hosts(token).await;
            if hosts == expected {
                return;
            }
            assert!(
                start.elapsed() < WAIT_LIMIT,
                "expected {expected}, got {hosts}"
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }
}

pub async fn receive(socket: &mut HostSocket) -> Option<Result<Message, tungstenite::Error>> {
    timeout(WAIT_LIMIT, socket.next())
        .await
        .expect("nothing arrived from the server")
}

pub async fn wait_until_registered(socket: &mut HostSocket) {
    let reply = receive(socket).await;
    let Some(Ok(Message::Text(text))) = reply else {
        panic!("expected `registered`, got {reply:?}");
    };
    assert_eq!(
        serde_json::from_str::<Value>(&text).unwrap(),
        json!({"type": "notification", "jsonrpc": "2.0", "method": "registered"})
    );
}

pub async fn assert_nothing_sent(socket: &mut HostSocket) {
    // The server reads in order, so its pong shows that it has handled every earlier message.
    socket.send(Message::Ping(Bytes::new())).await.unwrap();
    let reply = receive(socket).await;
    assert!(matches!(reply, Some(Ok(Message::Pong(_)))), "got {reply:?}");
}

pub fn start_request(request: RequestBuilder) -> Pending {
    tokio::spawn(request.send())
}

pub async fn response(pending: Pending) -> reqwest::Response {
    timeout(WAIT_LIMIT, pending)
        .await
        .expect("no response arrived")
        .unwrap()
        .unwrap()
}

pub async fn status_and_text(pending: Pending) -> (StatusCode, String) {
    let response = response(pending).await;
    (response.status(), response.text().await.unwrap())
}

pub async fn receive_call(socket: &mut HostSocket) -> Value {
    let next_call = async {
        loop {
            match socket.next().await {
                Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
                Some(Ok(Message::Text(text))) => return serde_json::from_str(&text).unwrap(),
                other => panic!("expected a call, got {other:?}"),
            }
        }
    };
    timeout(WAIT_LIMIT, next_call)
        .await
        .expect("no call arrived")
}

pub fn id_of(call: &Value) -> u32 {
    u32::try_from(call["id"].as_u64().unwrap()).unwrap()
}
