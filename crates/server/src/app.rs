use std::time::Duration;

use axum::Router;
use axum::extract::FromRef;
use axum::routing::get;
use diesel_async::AsyncPgConnection;
use diesel_async::pooled_connection::AsyncDieselConnectionManager;
use diesel_async::pooled_connection::deadpool::Pool;
use tokio::net::TcpListener;

use crate::files;
use crate::hosts::{self, ConnectedHosts};

#[expect(
    missing_debug_implementations,
    reason = "a pool of AsyncPgConnection has none"
)]
#[derive(Clone)]
pub struct App {
    pub pool: Pool<AsyncPgConnection>,
    connected_hosts: ConnectedHosts,
    host_silence_limit: Duration,
}

impl App {
    /// Doesn't connect, so a wrong `database_url` fails on the first `pool.get()`.
    pub fn new(database_url: &str, host_silence_limit: Duration) -> App {
        let pool = Pool::builder(AsyncDieselConnectionManager::new(database_url))
            .build()
            .expect("only a pool with timeouts can fail to build");

        App {
            pool,
            connected_hosts: ConnectedHosts::default(),
            host_silence_limit,
        }
    }
}

impl FromRef<App> for Pool<AsyncPgConnection> {
    fn from_ref(input: &App) -> Self {
        input.pool.clone()
    }
}

impl FromRef<App> for ConnectedHosts {
    fn from_ref(input: &App) -> Self {
        input.connected_hosts.clone()
    }
}

impl FromRef<App> for Duration {
    fn from_ref(input: &App) -> Self {
        input.host_silence_limit
    }
}

pub async fn serve(listener: TcpListener, app: App) -> std::io::Result<()> {
    let directory = get(files::list_directory)
        .post(files::create_directory)
        .delete(files::delete_directory);
    let file = get(files::read_file)
        .put(files::write_file)
        .delete(files::delete_file);
    let router = Router::new()
        .route("/api/hosts", get(hosts::list))
        .route("/api/hosts/connect", get(hosts::connect))
        .route("/api/hosts/{name}/directory", directory)
        .route("/api/hosts/{name}/file", file)
        .with_state(app);

    axum::serve(listener, router).await
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::net::SocketAddr;
    use std::time::Instant;

    use axum::body::Bytes;
    use diesel::prelude::*;
    use diesel_async::RunQueryDsl;
    use futures_util::{SinkExt, StreamExt};
    use reqwest::{Method, RequestBuilder, StatusCode};
    use serde_json::{Value, json};
    use tokio::net::TcpStream;
    use tokio::task::JoinHandle;
    use tokio::time::timeout;
    use tokio_tungstenite::tungstenite::client::ClientRequestBuilder;
    use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
    use tokio_tungstenite::tungstenite::{self, Message};
    use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};
    use uuid::Uuid;

    use super::*;
    use crate::error::Error;
    use crate::schema::{api_keys, users};
    use crate::test_database::TestDatabase;

    const KEY: &str = "some-key";
    const LONG_SILENCE: Duration = Duration::from_secs(60);
    const WAIT_LIMIT: Duration = Duration::from_secs(10);

    type HostSocket = WebSocketStream<MaybeTlsStream<TcpStream>>;
    type Pending = JoinHandle<reqwest::Result<reqwest::Response>>;

    enum Reply {
        Fields(Value),
        Piece(&'static [u8]),
        Text(&'static str),
    }

    struct TestServer {
        address: SocketAddr,
        database: TestDatabase,
    }

    impl TestServer {
        async fn start(silence_limit: Duration) -> TestServer {
            let database = TestDatabase::create().await;
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let address = listener.local_addr().unwrap();
            tokio::spawn(serve(listener, App::new(&database.url(), silence_limit)));

            let server = TestServer { address, database };
            server.add_user("someone", KEY).await;
            server
        }

        async fn add_user(&self, username: &str, key: &str) {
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

        async fn open_socket(&self, key: Option<&str>) -> Result<HostSocket, tungstenite::Error> {
            let url = format!("ws://{}/api/hosts/connect", self.address);
            let mut request = ClientRequestBuilder::new(url.parse().unwrap());
            if let Some(key) = key {
                // reqwest sends `Bearer`, so the tests cover both spellings.
                request = request.with_header("Authorization", format!("bearer {key}"));
            }
            connect_async(request).await.map(|(socket, _)| socket)
        }

        async fn connect_host(&self, key: &str, name: &str, hostname: &str) -> HostSocket {
            let mut socket = self.open_socket(Some(key)).await.unwrap();
            let message = json!({
                "jsonrpc": "2.0",
                "method": "register",
                "params": {"name": name, "hostname": hostname},
            });
            socket
                .send(Message::text(message.to_string()))
                .await
                .unwrap();
            socket
        }

        async fn registered_host(&self) -> HostSocket {
            let mut host = self.connect_host(KEY, "build-box", "box-1").await;
            wait_until_registered(&mut host).await;
            host
        }

        fn request(&self, method: Method, path: &str) -> RequestBuilder {
            let url = format!("http://{}/api/hosts/{path}", self.address);
            reqwest::Client::new().request(method, url).bearer_auth(KEY)
        }

        async fn get_hosts(&self, key: Option<&str>) -> reqwest::Response {
            let mut request =
                reqwest::Client::new().get(format!("http://{}/api/hosts", self.address));
            if let Some(key) = key {
                request = request.bearer_auth(key);
            }
            request.send().await.unwrap()
        }

        async fn hosts(&self, key: &str) -> Value {
            self.get_hosts(Some(key)).await.json().await.unwrap()
        }

        async fn wait_for(&self, key: &str, expected: Value) {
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

    fn build_box(hostname: &str, state: &str) -> Value {
        json!([{"name": "build-box", "hostname": hostname, "state": state, "gitStatus": null}])
    }

    fn build_box_with(hostname: &str, state: &str, git_status: &Value) -> Value {
        let mut hosts = build_box(hostname, state);
        hosts[0]["gitStatus"] = git_status.clone();
        hosts
    }

    fn on_main() -> Value {
        json!({"head": "branch", "branch": "main", "commit": "1111"})
    }

    async fn receive(socket: &mut HostSocket) -> Option<Result<Message, tungstenite::Error>> {
        timeout(WAIT_LIMIT, socket.next())
            .await
            .expect("nothing arrived from the server")
    }

    async fn wait_until_registered(socket: &mut HostSocket) {
        let reply = receive(socket).await;
        let Some(Ok(Message::Text(text))) = reply else {
            panic!("expected `registered`, got {reply:?}");
        };
        assert_eq!(
            serde_json::from_str::<Value>(&text).unwrap(),
            json!({"jsonrpc": "2.0", "method": "registered"})
        );
    }

    async fn assert_handled_without_reply(socket: &mut HostSocket) {
        // The server reads in order, so its pong follows everything sent before the ping.
        socket.send(Message::Ping(Bytes::new())).await.unwrap();
        let reply = receive(socket).await;
        assert!(matches!(reply, Some(Ok(Message::Pong(_)))), "got {reply:?}");
    }

    async fn report(socket: &mut HostSocket, git_status: &Value) {
        let message = json!({
            "jsonrpc": "2.0",
            "method": "gitStatus",
            "params": {"status": git_status},
        });
        socket
            .send(Message::text(message.to_string()))
            .await
            .unwrap();
        assert_handled_without_reply(socket).await;
    }

    fn start_request(request: RequestBuilder) -> Pending {
        tokio::spawn(request.send())
    }

    async fn response(pending: Pending) -> reqwest::Response {
        timeout(WAIT_LIMIT, pending)
            .await
            .expect("no response arrived")
            .unwrap()
            .unwrap()
    }

    async fn status_and_text(pending: Pending) -> (StatusCode, String) {
        let response = response(pending).await;
        (response.status(), response.text().await.unwrap())
    }

    async fn receive_data(socket: &mut HostSocket) -> Message {
        let next_data = async {
            loop {
                match socket.next().await {
                    Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
                    Some(Ok(message)) => return message,
                    other => panic!("expected a message, got {other:?}"),
                }
            }
        };
        timeout(WAIT_LIMIT, next_data)
            .await
            .expect("nothing arrived from the server")
    }

    async fn receive_json(socket: &mut HostSocket) -> Value {
        let Message::Text(text) = receive_data(socket).await else {
            panic!("expected a JSON message");
        };
        serde_json::from_str(&text).unwrap()
    }

    async fn receive_call(socket: &mut HostSocket) -> Value {
        let next_call = async {
            loop {
                let message = receive_json(socket).await;
                if message["method"] != "received" {
                    return message;
                }
            }
        };
        timeout(WAIT_LIMIT, next_call)
            .await
            .expect("no call arrived")
    }

    async fn receive_piece(socket: &mut HostSocket) -> (u32, Vec<u8>) {
        let Message::Binary(frame) = receive_data(socket).await else {
            panic!("expected a piece of content");
        };
        let (id, piece) = frame.split_first_chunk().unwrap();
        (u32::from_be_bytes(*id), piece.to_vec())
    }

    async fn skip_pieces(socket: &mut HostSocket, count: usize) {
        for _ in 0..count {
            receive_piece(socket).await;
        }
    }

    fn received(id: u32, received_size: usize) -> Value {
        let params = json!({"id": id, "receivedSize": received_size});
        json!({"jsonrpc": "2.0", "method": "received", "params": params})
    }

    async fn confirm(socket: &mut HostSocket, id: u32, received_size: usize) {
        send_json(socket, &received(id, received_size)).await;
    }

    async fn receive_and_confirm(socket: &mut HostSocket, id: u32, size: usize) -> Vec<Vec<u8>> {
        let mut pieces = Vec::new();
        let mut received_size = 0;
        while received_size < size {
            let (piece_id, piece) = receive_piece(socket).await;
            assert_eq!(piece_id, id);
            received_size += piece.len();
            confirm(socket, id, received_size).await;
            pieces.push(piece);
        }
        pieces
    }

    fn id_of(call: &Value) -> u32 {
        u32::try_from(call["id"].as_u64().unwrap()).unwrap()
    }

    async fn send_json(socket: &mut HostSocket, message: &Value) {
        socket
            .send(Message::text(message.to_string()))
            .await
            .unwrap();
    }

    async fn send_result(socket: &mut HostSocket, id: u32, result: &Value) {
        send_json(
            socket,
            &json!({"jsonrpc": "2.0", "id": id, "result": result}),
        )
        .await;
    }

    async fn send_piece(socket: &mut HostSocket, id: u32, piece: &[u8]) {
        let frame = [&id.to_be_bytes(), piece].concat();
        socket.send(Message::binary(frame)).await.unwrap();
    }

    async fn answer_call(
        server: &TestServer,
        host: &mut HostSocket,
        method: Method,
        path: &str,
        replies: Vec<Reply>,
    ) -> (StatusCode, String) {
        let pending = start_request(server.request(method, path));
        let id = id_of(&receive_call(host).await);
        for reply in replies {
            match reply {
                Reply::Fields(mut message) => {
                    message["jsonrpc"] = "2.0".into();
                    message["id"] = id.into();
                    send_json(host, &message).await;
                }
                Reply::Piece(piece) => send_piece(host, id, piece).await,
                Reply::Text(text) => host.send(Message::text(text)).await.unwrap(),
            }
        }
        status_and_text(pending).await
    }

    /// Sends a request as written, and returns the status line of its response.
    fn status_line_of(server: &TestServer, request: &str) -> String {
        let mut stream = std::net::TcpStream::connect(server.address).unwrap();
        stream.set_read_timeout(Some(WAIT_LIMIT)).unwrap();
        stream.write_all(request.as_bytes()).unwrap();
        let mut status_line = String::new();
        BufReader::new(stream).read_line(&mut status_line).unwrap();
        status_line
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn lists_a_host_as_offline_once_it_closes_its_connection() {
        let server = TestServer::start(LONG_SILENCE).await;
        let _laptop = server.connect_host(KEY, "laptop", "box-2").await;
        let mut build_box = server.connect_host(KEY, "build-box", "box-1").await;
        wait_until_registered(&mut build_box).await;
        report(&mut build_box, &on_main()).await;
        let expected = |build_box_state| {
            json!([
                {
                    "name": "build-box",
                    "hostname": "box-1",
                    "state": build_box_state,
                    "gitStatus": on_main(),
                },
                {"name": "laptop", "hostname": "box-2", "state": "online", "gitStatus": null},
            ])
        };
        server.wait_for(KEY, expected("online")).await;

        build_box.close(None).await.unwrap();

        server.wait_for(KEY, expected("offline")).await;
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn lists_the_last_git_status_that_a_host_sent() {
        let server = TestServer::start(LONG_SILENCE).await;
        let detached = json!({"head": "detached", "commit": "2222"});
        let mut host = server.connect_host(KEY, "build-box", "box-1").await;
        wait_until_registered(&mut host).await;
        report(&mut host, &on_main()).await;
        let listed = build_box_with("box-1", "online", &on_main());
        assert_eq!(server.hosts(KEY).await, listed);

        let register_again = json!({
            "jsonrpc": "2.0",
            "method": "register",
            "params": {"name": "build-box", "hostname": "box-9"},
        })
        .to_string();
        let unknown = r#"{"jsonrpc": "2.0", "method": "unknown"}"#;
        for ignored in ["not JSON", unknown, &register_again] {
            host.send(Message::text(ignored)).await.unwrap();
        }
        assert_handled_without_reply(&mut host).await;
        assert_eq!(server.hosts(KEY).await, listed);

        report(&mut host, &detached).await;
        let listed = build_box_with("box-1", "online", &detached);
        assert_eq!(server.hosts(KEY).await, listed);

        host.close(None).await.unwrap();
        let listed = build_box_with("box-1", "offline", &detached);
        server.wait_for(KEY, listed).await;

        let mut host = server.connect_host(KEY, "build-box", "box-1").await;
        wait_until_registered(&mut host).await;
        let listed = build_box_with("box-1", "online", &detached);
        assert_eq!(server.hosts(KEY).await, listed);

        report(&mut host, &Value::Null).await;
        assert_eq!(server.hosts(KEY).await, build_box("box-1", "online"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn does_not_confirm_a_registration_that_it_cannot_save() {
        let server = TestServer::start(LONG_SILENCE).await;

        // Postgres refuses a NUL byte in text.
        let mut host = server.connect_host(KEY, "build-box", "box\0").await;

        let reply = receive(&mut host).await;
        assert!(matches!(reply, None | Some(Err(_))), "got {reply:?}");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn answers_401_without_a_valid_key() {
        let server = TestServer::start(LONG_SILENCE).await;

        for key in [None, Some("unknown-key")] {
            let list = server.get_hosts(key).await;
            assert_eq!(list.status(), StatusCode::UNAUTHORIZED, "key {key:?}");

            let Err(tungstenite::Error::Http(handshake)) = server.open_socket(key).await else {
                panic!("the handshake with key {key:?} wasn't refused");
            };
            assert_eq!(handshake.status().as_u16(), 401, "key {key:?}");
        }
        assert_eq!(server.get_hosts(Some(KEY)).await.status(), StatusCode::OK);
        server.open_socket(Some(KEY)).await.unwrap();
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn refuses_a_second_host_with_a_connected_name() {
        let server = TestServer::start(LONG_SILENCE).await;
        let mut first = server.connect_host(KEY, "build-box", "box-1").await;
        wait_until_registered(&mut first).await;
        report(&mut first, &on_main()).await;

        let mut second = server.connect_host(KEY, "build-box", "box-2").await;

        let Some(Ok(Message::Close(Some(close)))) = receive(&mut second).await else {
            panic!("the second host wasn't refused");
        };
        assert_eq!(close.code, CloseCode::Policy);
        assert_eq!(close.reason, "a host with this name is already connected");
        let listed = build_box_with("box-1", "online", &on_main());
        assert_eq!(server.hosts(KEY).await, listed);

        first.close(None).await.unwrap();
        let listed = build_box_with("box-1", "offline", &on_main());
        server.wait_for(KEY, listed).await;
        let _second = server.connect_host(KEY, "build-box", "box-2").await;
        let listed = build_box_with("box-2", "online", &on_main());
        server.wait_for(KEY, listed).await;
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn lists_a_host_as_offline_once_it_stops_answering_pings() {
        let silence_limit = Duration::from_secs(1);
        let server = TestServer::start(silence_limit).await;
        let mut host = server.connect_host(KEY, "build-box", "box-1").await;
        server.wait_for(KEY, build_box("box-1", "online")).await;

        // The client answers pings only while it is being read.
        tokio::select! {
            () = async { while host.next().await.is_some() {} } => {
                panic!("the server closed the connection of a host that answers pings");
            }
            () = async {
                tokio::time::sleep(2 * silence_limit).await;
                assert_eq!(server.hosts(KEY).await, build_box("box-1", "online"));
            } => {}
        }

        let stopped = Instant::now();
        server.wait_for(KEY, build_box("box-1", "offline")).await;
        assert!(
            stopped.elapsed() < 2 * silence_limit,
            "took {:?}",
            stopped.elapsed()
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn keeps_the_hosts_of_two_users_apart() {
        let server = TestServer::start(LONG_SILENCE).await;
        server.add_user("someone else", "another-key").await;

        let mut first = server.connect_host(KEY, "build-box", "box-1").await;
        let _second = server
            .connect_host("another-key", "build-box", "box-2")
            .await;
        server.wait_for(KEY, build_box("box-1", "online")).await;
        server
            .wait_for("another-key", build_box("box-2", "online"))
            .await;
        wait_until_registered(&mut first).await;
        report(&mut first, &on_main()).await;

        first.close(None).await.unwrap();
        let listed = build_box_with("box-1", "offline", &on_main());
        server.wait_for(KEY, listed).await;
        assert_eq!(
            server.hosts("another-key").await,
            build_box("box-2", "online")
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn turns_a_request_into_a_call_and_the_result_into_its_response() {
        let server = TestServer::start(LONG_SILENCE).await;
        let mut host = server.registered_host().await;
        let listing = json!({"entries": [
            {"name": "src", "type": "directory"},
            {"name": "main.rs", "type": "file"},
            {"name": "latest", "type": "symlink"},
            {"name": "pipe", "type": "other"},
        ]});
        let list = start_request(server.request(Method::GET, "build-box/directory?path=src"));
        assert_eq!(
            receive_call(&mut host).await,
            json!({"jsonrpc": "2.0", "id": 1, "method": "listDirectory", "params": {"path": "src"}})
        );
        send_result(&mut host, 1, &listing).await;
        let list = response(list).await;
        assert_eq!(list.status(), StatusCode::OK);
        assert_eq!(list.json::<Value>().await.unwrap(), listing);

        let operations = [
            (
                Method::POST,
                "directory?path=a/b&recursive=true",
                "createDirectory",
                json!({"path": "a/b", "recursive": true}),
            ),
            (
                Method::POST,
                "directory?path=a",
                "createDirectory",
                json!({"path": "a", "recursive": false}),
            ),
            (
                Method::DELETE,
                "directory?path=a%20b&recursive=true",
                "deleteDirectory",
                json!({"path": "a b", "recursive": true}),
            ),
            (
                Method::DELETE,
                "directory?path=a",
                "deleteDirectory",
                json!({"path": "a", "recursive": false}),
            ),
            (
                Method::DELETE,
                "file?path=/tmp/a",
                "deleteFile",
                json!({"path": "/tmp/a"}),
            ),
        ];

        for (id, (method, endpoint, call, params)) in (2..).zip(operations) {
            let path = format!("build-box/{endpoint}");
            let pending = start_request(server.request(method, &path));
            assert_eq!(
                receive_call(&mut host).await,
                json!({"jsonrpc": "2.0", "id": id, "method": call, "params": params})
            );
            send_result(&mut host, id, &Value::Null).await;

            assert_eq!(
                status_and_text(pending).await,
                (StatusCode::NO_CONTENT, String::new()),
                "{path}"
            );
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn transfers_files_of_several_pieces_in_both_directions() {
        let server = TestServer::start(LONG_SILENCE).await;
        let mut host = server.registered_host().await;
        let path = "build-box/file?path=a.bin";

        for size in [2 * 65_536 + 3, 5 * 1024 * 1024] {
            // Repeats every 251 bytes, so that no two pieces are the same, and isn't valid UTF-8.
            let content: Vec<u8> = (0..=250).cycle().take(size).collect();

            let write = start_request(server.request(Method::PUT, path).body(content.clone()));
            let call = receive_call(&mut host).await;
            let id = id_of(&call);
            assert_eq!(
                call,
                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "method": "writeFile",
                    "params": {"path": "a.bin", "contentSize": size},
                })
            );
            let pieces = receive_and_confirm(&mut host, id, size).await;
            assert!(
                pieces.iter().map(Vec::as_slice).eq(content.chunks(65_536)),
                "the pieces of {size} bytes differ"
            );
            send_result(&mut host, id, &Value::Null).await;
            assert_eq!(response(write).await.status(), StatusCode::NO_CONTENT);

            let read = start_request(server.request(Method::GET, path));
            let call = receive_call(&mut host).await;
            let id = id_of(&call);
            assert_eq!(
                call,
                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "method": "readFile",
                    "params": {"path": "a.bin"},
                })
            );
            send_result(&mut host, id, &json!({"contentSize": size})).await;
            for piece in content.chunks(65_536) {
                send_piece(&mut host, id, piece).await;
            }
            let response = response(read).await;
            assert_eq!(response.status(), StatusCode::OK);
            assert_eq!(
                response.headers()["content-type"],
                "application/octet-stream"
            );
            assert!(
                response.bytes().await.unwrap() == content,
                "the {size} bytes differ"
            );
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn transfers_an_empty_file_without_a_binary_frame() {
        let server = TestServer::start(LONG_SILENCE).await;
        let mut host = server.registered_host().await;
        let path = "build-box/file?path=empty";

        let write = start_request(server.request(Method::PUT, path));
        assert_eq!(
            receive_call(&mut host).await,
            json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "writeFile",
                "params": {"path": "empty", "contentSize": 0},
            })
        );
        send_result(&mut host, 1, &Value::Null).await;
        assert_eq!(response(write).await.status(), StatusCode::NO_CONTENT);
        assert_handled_without_reply(&mut host).await;

        let read = start_request(server.request(Method::GET, path));
        assert_eq!(receive_call(&mut host).await["method"], "readFile");
        send_result(&mut host, 2, &json!({"contentSize": 0})).await;
        assert_eq!(status_and_text(read).await, (StatusCode::OK, String::new()));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn gives_each_read_its_own_content_when_pieces_of_two_files_alternate() {
        let server = TestServer::start(LONG_SILENCE).await;
        let mut host = server.registered_host().await;
        let first = start_request(server.request(Method::GET, "build-box/file?path=first"));
        let second = start_request(server.request(Method::GET, "build-box/file?path=second"));
        // The two requests can reach the host in either order.
        let calls = [receive_call(&mut host).await, receive_call(&mut host).await];
        let [(earlier, earlier_content), (later, later_content)] = calls.map(|call| {
            let content = format!("content of {}", call["params"]["path"].as_str().unwrap());
            (id_of(&call), content.into_bytes())
        });

        let size = json!({"contentSize": later_content.len()});
        send_result(&mut host, later, &size).await;
        send_piece(&mut host, later, &later_content[..4]).await;
        send_piece(&mut host, 99, b"stray").await;
        // Too short to name a call.
        host.send(Message::binary(vec![0, 0])).await.unwrap();
        let size = json!({"contentSize": earlier_content.len()});
        send_result(&mut host, earlier, &size).await;
        send_piece(&mut host, earlier, &earlier_content[..4]).await;
        send_piece(&mut host, earlier, &earlier_content[4..]).await;
        send_piece(&mut host, later, &later_content[4..]).await;

        assert_eq!(
            status_and_text(first).await,
            (StatusCode::OK, "content of first".to_owned())
        );
        assert_eq!(
            status_and_text(second).await,
            (StatusCode::OK, "content of second".to_owned())
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn answers_a_failed_operation_with_the_status_of_its_reason() {
        let server = TestServer::start(LONG_SILENCE).await;
        let mut host = server.registered_host().await;
        let cases = [
            (
                json!({"code": 1, "data": "notFound"}),
                StatusCode::NOT_FOUND,
            ),
            (
                json!({"code": 1, "data": "alreadyExists"}),
                StatusCode::CONFLICT,
            ),
            (json!({"code": 1, "data": "notEmpty"}), StatusCode::CONFLICT),
            (
                json!({"code": 1, "data": "wrongType"}),
                StatusCode::CONFLICT,
            ),
            (
                json!({"code": 1, "data": "permissionDenied"}),
                StatusCode::FORBIDDEN,
            ),
            (
                json!({"code": 1, "data": "tooLarge"}),
                StatusCode::PAYLOAD_TOO_LARGE,
            ),
            (json!({"code": 1, "data": "other"}), StatusCode::BAD_GATEWAY),
            (json!({"code": 1, "data": null}), StatusCode::BAD_GATEWAY),
            (
                json!({"code": 2, "data": "notFound"}),
                StatusCode::BAD_GATEWAY,
            ),
            (json!({"code": -32601}), StatusCode::BAD_GATEWAY),
        ];

        for (mut error, status) in cases {
            error["message"] = "the host's words".into();
            let replies = vec![Reply::Fields(json!({"error": error}))];

            let path = "build-box/file?path=a";
            let response = answer_call(&server, &mut host, Method::DELETE, path, replies).await;

            assert_eq!(response, (status, "the host's words".to_owned()), "{error}");
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn answers_502_to_an_answer_that_breaks_the_protocol() {
        let server = TestServer::start(LONG_SILENCE).await;
        let mut host = server.registered_host().await;
        let result = |result: Value| Reply::Fields(json!({"result": result}));
        let announce = |size: u32| Reply::Fields(json!({"result": {"contentSize": size}}));
        let cases = [
            (
                Method::DELETE,
                "file",
                vec![Reply::Fields(json!({"error": {"code": 1}}))],
                Error::InvalidAnswer,
            ),
            (
                Method::DELETE,
                "file",
                vec![Reply::Fields(
                    json!({"error": {"code": 1, "message": "", "data": "busy"}}),
                )],
                Error::InvalidAnswer,
            ),
            (
                Method::DELETE,
                "file",
                vec![Reply::Fields(json!({}))],
                Error::InvalidAnswer,
            ),
            (
                Method::GET,
                "file",
                vec![announce(2), announce(2)],
                Error::InvalidAnswer,
            ),
            (
                Method::DELETE,
                "file",
                vec![result(json!({"entries": []}))],
                Error::WrongResult,
            ),
            (
                Method::GET,
                "directory",
                vec![result(Value::Null)],
                Error::WrongResult,
            ),
            (
                Method::GET,
                "file",
                vec![result(Value::Null)],
                Error::WrongResult,
            ),
            (
                Method::GET,
                "file",
                vec![announce(5_242_881)],
                Error::OversizedContent,
            ),
            (
                Method::GET,
                "file",
                vec![announce(4), Reply::Piece(b"abc"), Reply::Piece(b"abc")],
                Error::UnannouncedContent,
            ),
            (
                Method::GET,
                "file",
                vec![Reply::Piece(b"a")],
                Error::UnannouncedContent,
            ),
            (
                Method::DELETE,
                "file",
                vec![Reply::Piece(b"a")],
                Error::UnannouncedContent,
            ),
        ];

        for (number, (method, endpoint, replies, error)) in cases.into_iter().enumerate() {
            let path = format!("build-box/{endpoint}?path=a");

            let response = answer_call(&server, &mut host, method, &path, replies).await;

            let expected = (StatusCode::BAD_GATEWAY, error.to_string());
            assert_eq!(response, expected, "case {number}");
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn ignores_messages_that_answer_no_waiting_call() {
        let server = TestServer::start(LONG_SILENCE).await;
        let mut host = server.registered_host().await;
        let replies = vec![
            Reply::Text("not JSON"),
            Reply::Text(r#"{"id": "1"}"#),
            Reply::Text(r#"{"id": 99}"#),
            Reply::Text(r#"{"jsonrpc": "2.0", "id": 99, "result": null}"#),
            Reply::Text(
                r#"{"jsonrpc": "2.0", "method": "received", "params": {"id": 99, "receivedSize": 1}}"#,
            ),
            Reply::Text(
                r#"{"jsonrpc": "2.0", "method": "received", "params": {"id": 1, "receivedSize": 4294967295}}"#,
            ),
            Reply::Fields(json!({"result": null})),
        ];

        let path = "build-box/file?path=a";
        let response = answer_call(&server, &mut host, Method::DELETE, path, replies).await;

        assert_eq!(response, (StatusCode::NO_CONTENT, String::new()));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn fails_a_call_at_once_when_its_host_disconnects() {
        let server = TestServer::start(LONG_SILENCE).await;
        let mut host = server.registered_host().await;
        let read = start_request(server.request(Method::GET, "build-box/file?path=a"));
        let id = id_of(&receive_call(&mut host).await);
        send_result(&mut host, id, &json!({"contentSize": 10})).await;
        send_piece(&mut host, id, b"half").await;
        assert_eq!(receive_json(&mut host).await, received(id, 4));

        host.close(None).await.unwrap();

        let reply = receive(&mut host).await;
        assert!(
            matches!(reply, Some(Ok(Message::Close(_)))),
            "got {reply:?}"
        );
        let (status, body) = status_and_text(read).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body, Error::HostDisconnected.to_string());
        assert!(body.contains("may still have happened"), "{body}");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn answers_504_to_a_call_that_a_responsive_host_never_answers() {
        let silence_limit = Duration::from_secs(1);
        let server = TestServer::start(silence_limit).await;
        let mut host = server.registered_host().await;
        let start = Instant::now();
        let delete = start_request(server.request(Method::DELETE, "build-box/file?path=a"));
        receive_call(&mut host).await;

        // The client answers pings only while it is being read.
        let (status, body) = tokio::select! {
            () = async { while host.next().await.is_some() {} } => {
                panic!("the server closed the connection of a host that answers pings");
            }
            response = status_and_text(delete) => response,
        };

        let elapsed = start.elapsed();
        assert!(
            (silence_limit..2 * silence_limit).contains(&elapsed),
            "took {elapsed:?}"
        );
        assert_eq!(status, StatusCode::GATEWAY_TIMEOUT);
        assert_eq!(body, Error::CallStalled.to_string());
        assert!(body.contains("may still have happened"), "{body}");
        assert_eq!(server.hosts(KEY).await, build_box("box-1", "online"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn lists_a_silent_host_as_offline_while_calls_to_it_keep_coming() {
        let silence_limit = Duration::from_secs(1);
        let server = TestServer::start(silence_limit).await;
        let _host = server.registered_host().await;

        let start = Instant::now();
        while server.hosts(KEY).await != build_box("box-1", "offline") {
            assert!(
                start.elapsed() < 2 * silence_limit,
                "the host is still online after {:?}",
                start.elapsed()
            );
            start_request(server.request(Method::DELETE, "build-box/file?path=a"));
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn lists_a_host_as_offline_once_it_stops_reading_uploads() {
        let silence_limit = Duration::from_secs(1);
        let server = TestServer::start(silence_limit).await;
        let _host = server.registered_host().await;

        let start = Instant::now();
        // Their windows, 4 MiB together, are more than the socket buffers take in.
        let writes: Vec<Pending> = (0..16)
            .map(|_| {
                let write = server.request(Method::PUT, "build-box/file?path=a");
                start_request(write.body(vec![0; 4 * 65_536]))
            })
            .collect();
        server.wait_for(KEY, build_box("box-1", "offline")).await;

        let elapsed = start.elapsed();
        assert!(elapsed < 2 * silence_limit, "took {elapsed:?}");
        for write in writes {
            response(write).await;
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn keeps_a_host_online_while_it_slowly_takes_an_upload() {
        let silence_limit = Duration::from_secs(1);
        let server = TestServer::start(silence_limit).await;
        let mut host = server.registered_host().await;
        let write = server.request(Method::PUT, "build-box/file?path=a");
        let write = start_request(write.body(vec![0; 8 * 65_536]));
        let id = id_of(&receive_call(&mut host).await);

        for number in 1..=8 {
            receive_piece(&mut host).await;
            // Four pieces outlast the limit, so only confirmations keep the host and call going.
            tokio::time::sleep(Duration::from_millis(300)).await;
            confirm(&mut host, id, number * 65_536).await;
        }
        send_result(&mut host, id, &Value::Null).await;

        assert_eq!(response(write).await.status(), StatusCode::NO_CONTENT);
        assert_eq!(server.hosts(KEY).await, build_box("box-1", "online"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn sends_four_pieces_of_an_upload_ahead_of_the_hosts_confirmations() {
        let server = TestServer::start(LONG_SILENCE).await;
        let mut host = server.registered_host().await;
        let write = server.request(Method::PUT, "build-box/file?path=a");
        let write = start_request(write.body(vec![0; 7 * 65_536]));
        let id = id_of(&receive_call(&mut host).await);
        skip_pieces(&mut host, 4).await;
        confirm(&mut host, id, 65_536).await;
        confirm(&mut host, id, 2 * 65_536).await;
        skip_pieces(&mut host, 2).await;

        // A seventh piece would arrive before this call.
        let list = start_request(server.request(Method::GET, "build-box/directory?path=a"));
        let list_id = id_of(&receive_call(&mut host).await);
        send_result(&mut host, list_id, &json!({"entries": []})).await;
        assert_eq!(response(list).await.status(), StatusCode::OK);

        confirm(&mut host, id, 6 * 65_536).await;
        skip_pieces(&mut host, 1).await;
        send_result(&mut host, id, &Value::Null).await;
        assert_eq!(response(write).await.status(), StatusCode::NO_CONTENT);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn ends_a_waiting_upload_once_the_host_refuses_it_or_disconnects() {
        let server = TestServer::start(LONG_SILENCE).await;
        let mut host = server.registered_host().await;
        let upload = || {
            let write = server.request(Method::PUT, "build-box/file?path=a");
            start_request(write.body(vec![0; 5 * 65_536]))
        };

        let refused = upload();
        let id = id_of(&receive_call(&mut host).await);
        skip_pieces(&mut host, 4).await;
        let error = json!({"code": 1, "message": "no space", "data": "tooLarge"});
        send_json(
            &mut host,
            &json!({"jsonrpc": "2.0", "id": id, "error": error}),
        )
        .await;
        assert_eq!(
            status_and_text(refused).await,
            (StatusCode::PAYLOAD_TOO_LARGE, "no space".to_owned())
        );

        let cut_off = upload();
        receive_call(&mut host).await;
        skip_pieces(&mut host, 4).await;
        drop(host);
        assert_eq!(
            status_and_text(cut_off).await,
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Error::HostDisconnected.to_string()
            )
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn confirms_each_piece_of_a_download_with_the_size_so_far() {
        let server = TestServer::start(LONG_SILENCE).await;
        let mut host = server.registered_host().await;
        let read = start_request(server.request(Method::GET, "build-box/file?path=a"));
        let id = id_of(&receive_call(&mut host).await);
        send_result(&mut host, id, &json!({"contentSize": 131_075})).await;

        for (piece_size, received_size) in [(65_536, 65_536), (65_536, 131_072), (3, 131_075)] {
            send_piece(&mut host, id, &vec![0; piece_size]).await;
            assert_eq!(receive_json(&mut host).await, received(id, received_size));
        }
        assert_eq!(response(read).await.status(), StatusCode::OK);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn reaches_only_the_hosts_of_the_keys_user() {
        let server = TestServer::start(LONG_SILENCE).await;
        server.add_user("someone else", "another-key").await;
        let mut host = server
            .connect_host("another-key", "build-box", "box-2")
            .await;
        wait_until_registered(&mut host).await;

        let path = "build-box/directory?path=a";
        let list = start_request(server.request(Method::GET, path));

        let (status, body) = status_and_text(list).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body, Error::HostNotConnected.to_string());
        assert!(!body.contains("may still have happened"), "{body}");
        assert_handled_without_reply(&mut host).await;
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn answers_413_to_a_file_above_5_mib_without_calling_the_host() {
        let server = TestServer::start(LONG_SILENCE).await;
        let mut host = server.registered_host().await;

        // A client that can't finish sending the larger one, as nobody reads it, gets no answer.
        for size in [5_242_881, 50 * 1024 * 1024] {
            let write = server.request(Method::PUT, "build-box/file?path=a");

            let response = status_and_text(start_request(write.body(vec![0; size]))).await;

            let expected = (
                StatusCode::PAYLOAD_TOO_LARGE,
                Error::BodyTooLarge.to_string(),
            );
            assert_eq!(response, expected, "{size} bytes");
        }
        assert_handled_without_reply(&mut host).await;
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn answers_401_to_a_file_operation_without_a_key() {
        let server = TestServer::start(LONG_SILENCE).await;

        for (method, endpoint) in [
            (Method::GET, "directory"),
            (Method::POST, "directory"),
            (Method::DELETE, "directory"),
            (Method::GET, "file"),
            (Method::PUT, "file"),
            (Method::DELETE, "file"),
        ] {
            let address = server.address;
            let url = format!("http://{address}/api/hosts/build-box/{endpoint}?path=a");
            let request = reqwest::Client::new().request(method.clone(), url);

            let status = response(start_request(request)).await.status();

            assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {endpoint}");
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn answers_401_before_it_reads_a_body_that_is_too_large() {
        let server = TestServer::start(LONG_SILENCE).await;
        // Announces a body and never sends it, so that only the key can decide the response.
        let request = "PUT /api/hosts/build-box/file?path=a HTTP/1.1\r\n\
                       Host: localhost\r\n\
                       Content-Length: 5242881\r\n\r\n";

        let status_line = status_line_of(&server, request);

        assert_eq!(status_line, "HTTP/1.1 401 Unauthorized\r\n");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn answers_400_to_an_upload_that_breaks_off_without_calling_the_host() {
        let server = TestServer::start(LONG_SILENCE).await;
        let mut host = server.registered_host().await;
        // `zz` isn't a chunk's size, so the body breaks off while the client is still connected.
        let request = format!(
            "PUT /api/hosts/build-box/file?path=a HTTP/1.1\r\n\
             Host: localhost\r\n\
             Authorization: Bearer {KEY}\r\n\
             Transfer-Encoding: chunked\r\n\r\n\
             4\r\nhalf\r\nzz\r\n"
        );

        let status_line = status_line_of(&server, &request);

        assert_eq!(status_line, "HTTP/1.1 400 Bad Request\r\n");
        assert_handled_without_reply(&mut host).await;
    }
}
