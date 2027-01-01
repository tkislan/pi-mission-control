use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::{DefaultBodyLimit, FromRef};
use axum::http::header::CACHE_CONTROL;
use axum::middleware::{from_fn, from_fn_with_state, map_response};
use axum::response::Response;
use axum::routing::{get, post};
use diesel_async::AsyncPgConnection;
use diesel_async::pooled_connection::AsyncDieselConnectionManager;
use diesel_async::pooled_connection::deadpool::Pool;
use tokio::sync::Semaphore;

use crate::hosts::{self, ConnectedHosts};
use crate::token::SigningKey;
use crate::{files, git, github, sessions, sign_in, terminals};

// Anyone can send a sign-in, and axum would read up to 2 MB of each into memory.
const SIGN_IN_BODY_BYTES: usize = 16 * 1024;

#[expect(
    missing_debug_implementations,
    reason = "a pool of AsyncPgConnection has none"
)]
#[derive(Clone)]
pub struct App {
    pub pool: Pool<AsyncPgConnection>,
    signing_key: SigningKey,
    password_checks: Arc<Semaphore>,
    connected_hosts: ConnectedHosts,
    host_silence_limit: Duration,
}

impl App {
    /// Doesn't connect, so a wrong `database_url` fails on the first `pool.get()`.
    pub fn new(database_url: &str, signing_key: SigningKey, host_silence_limit: Duration) -> App {
        let pool = Pool::builder(AsyncDieselConnectionManager::new(database_url))
            .build()
            .expect("only a pool with timeouts can fail to build");

        App {
            pool,
            signing_key,
            password_checks: Arc::new(Semaphore::new(sign_in::PASSWORD_CHECKS_AT_ONCE)),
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

impl FromRef<App> for SigningKey {
    fn from_ref(input: &App) -> Self {
        input.signing_key.clone()
    }
}

impl FromRef<App> for Arc<Semaphore> {
    fn from_ref(input: &App) -> Self {
        Arc::clone(&input.password_checks)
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

pub fn router(app: App) -> Router {
    let directory = get(files::list_directory)
        .post(files::create_directory)
        .delete(files::delete_directory);
    let file = get(files::read_file)
        .put(files::write_file)
        .delete(files::delete_file);
    let git_routes = Router::new()
        .route("/changes", get(git::list_changes))
        .route("/branches", get(git::list_branches))
        .route("/stage", post(git::stage))
        .route("/unstage", post(git::unstage))
        .route("/reject", post(git::reject))
        .route("/commit", post(git::commit))
        .route("/pull", post(git::pull))
        .route("/push", post(git::push))
        .route("/sync", post(git::sync))
        .route("/checkout", post(git::checkout))
        .route("/stash", get(git::list_stash).delete(git::drop_stash))
        .route("/stash/restore", post(git::restore_stash));
    let user_routes = Router::new()
        .route("/api/me", get(sign_in::me))
        .route("/api/hosts", get(hosts::list))
        .route("/api/hosts/{name}/directory", directory)
        .route("/api/hosts/{name}/file", file)
        .nest("/api/hosts/{name}/git", git_routes)
        .route(
            "/api/hosts/{name}/github/pull-request",
            get(github::read_pull_request),
        )
        .route(
            "/api/hosts/{name}/sessions",
            get(sessions::list).post(sessions::start),
        )
        .route("/api/hosts/{name}/sessions/{id}", get(sessions::read))
        .route(
            "/api/hosts/{name}/sessions/{id}/prompt",
            post(sessions::send_prompt),
        )
        .route("/api/hosts/{name}/terminals/{id}", get(terminals::connect));
    let require_sign_in = from_fn_with_state(app.clone(), sign_in::require);

    Router::new()
        .route(
            "/api/sign-in",
            post(sign_in::create).layer(DefaultBodyLimit::max(SIGN_IN_BODY_BYTES)),
        )
        .route("/api/hosts/connect", get(hosts::connect))
        .merge(user_routes.route_layer(require_sign_in))
        .layer(from_fn(sign_in::refuse_other_sites))
        .layer(map_response(async |response: Response| {
            ([(CACHE_CONTROL, "no-store")], response)
        }))
        .with_state(app)
}
