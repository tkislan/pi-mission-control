use std::net::SocketAddr;
use std::time::{Duration, Instant};

use axum::body::Bytes;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use futures_util::{SinkExt, StreamExt};
use reqwest::{Method, RequestBuilder, StatusCode};
use serde_json::{Value, json};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::client::ClientRequestBuilder;
use tokio_tungstenite::tungstenite::{self, Message};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};
use uuid::Uuid;

use crate::app::{App, serve};
use crate::schema::{api_keys, users};
use crate::test_database::TestDatabase;

pub const KEY: &str = "some-key";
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
    database: TestDatabase,
}

impl TestServer {
    pub async fn start(silence_limit: Duration) -> TestServer {
        let database = TestDatabase::create().await;
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(serve(listener, App::new(&database.url(), silence_limit)));

        let server = TestServer { address, database };
        server.add_user("someone", KEY).await;
        server
    }

    pub async fn add_user(&self, username: &str, key: &str) {
        let mut connection = self.database.connect().await;
        let user_id: Uuid = diesel::insert_into(users::table)
            .values((users::username.eq(username), users::password_hash.eq("")))
            .returning(users::id)
            .get_result(&mut connection)
            .await
            .unwrap();
        diesel::insert_into(api_keys::table)
            .values((api_keys::user_id.eq(user_id), api_keys::key.eq(key)))
            .execute(&mut connection)
            .await
            .unwrap();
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
        reqwest::Client::new().request(method, url).bearer_auth(KEY)
    }

    pub async fn get_hosts(&self, key: Option<&str>) -> reqwest::Response {
        let mut request = reqwest::Client::new().get(format!("http://{}/api/hosts", self.address));
        if let Some(key) = key {
            request = request.bearer_auth(key);
        }
        request.send().await.unwrap()
    }

    pub async fn hosts(&self, key: &str) -> Value {
        self.get_hosts(Some(key)).await.json().await.unwrap()
    }

    pub async fn wait_for(&self, key: &str, expected: Value) {
        let start = Instant::now();
        loop {
            let hosts = self.hosts(key).await;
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
        json!({"jsonrpc": "2.0", "method": "registered"})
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
