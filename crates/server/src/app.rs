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
use crate::sessions;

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
        .route(
            "/api/hosts/{name}/sessions",
            get(sessions::list).post(sessions::start),
        )
        .route("/api/hosts/{name}/sessions/{id}", get(sessions::read))
        .with_state(app);

    axum::serve(listener, router).await
}
