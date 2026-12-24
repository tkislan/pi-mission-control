use std::time::Duration;

use axum::Router;
use axum::extract::FromRef;
use axum::routing::get;
use diesel_async::AsyncPgConnection;
use diesel_async::pooled_connection::AsyncDieselConnectionManager;
use diesel_async::pooled_connection::deadpool::Pool;
use tokio::net::TcpListener;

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
    let router = Router::new()
        .route("/api/hosts", get(hosts::list))
        .route("/api/hosts/connect", get(hosts::connect))
        .with_state(app);

    axum::serve(listener, router).await
}

#[cfg(test)]
mod tests {
    use std::net::SocketAddr;
    use std::time::Instant;

    use diesel::prelude::*;
    use diesel_async::RunQueryDsl;
    use futures_util::{SinkExt, StreamExt};
    use reqwest::StatusCode;
    use serde_json::{Value, json};
    use tokio::net::TcpStream;
    use tokio_tungstenite::tungstenite::client::ClientRequestBuilder;
    use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
    use tokio_tungstenite::tungstenite::{self, Message};
    use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};
    use uuid::Uuid;

    use super::*;
    use crate::schema::{api_keys, users};
    use crate::test_database::TestDatabase;

    const KEY: &str = "some-key";
    const LONG_SILENCE: Duration = Duration::from_secs(60);

    type HostSocket = WebSocketStream<MaybeTlsStream<TcpStream>>;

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
                    start.elapsed() < Duration::from_secs(10),
                    "expected {expected}, got {hosts}"
                );
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        }
    }

    fn build_box(hostname: &str, state: &str) -> Value {
        json!([{"name": "build-box", "hostname": hostname, "state": state, "gitStatus": null}])
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn lists_a_host_as_offline_once_it_closes_its_connection() {
        let server = TestServer::start(LONG_SILENCE).await;
        let _laptop = server.connect_host(KEY, "laptop", "box-2").await;
        let mut build_box = server.connect_host(KEY, "build-box", "box-1").await;
        let expected = |build_box_state| {
            json!([
                {
                    "name": "build-box",
                    "hostname": "box-1",
                    "state": build_box_state,
                    "gitStatus": null,
                },
                {"name": "laptop", "hostname": "box-2", "state": "online", "gitStatus": null},
            ])
        };
        server.wait_for(KEY, expected("online")).await;

        build_box.close(None).await.unwrap();

        server.wait_for(KEY, expected("offline")).await;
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
        server.wait_for(KEY, build_box("box-1", "online")).await;

        let mut second = server.connect_host(KEY, "build-box", "box-2").await;

        let Some(Ok(Message::Close(Some(close)))) = second.next().await else {
            panic!("the second host wasn't refused");
        };
        assert_eq!(close.code, CloseCode::Policy);
        assert_eq!(close.reason, "a host with this name is already connected");
        assert_eq!(server.hosts(KEY).await, build_box("box-1", "online"));

        first.close(None).await.unwrap();
        server.wait_for(KEY, build_box("box-1", "offline")).await;
        let _second = server.connect_host(KEY, "build-box", "box-2").await;
        server.wait_for(KEY, build_box("box-2", "online")).await;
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

        first.close(None).await.unwrap();
        server.wait_for(KEY, build_box("box-1", "offline")).await;
        assert_eq!(
            server.hosts("another-key").await,
            build_box("box-2", "online")
        );
    }
}
