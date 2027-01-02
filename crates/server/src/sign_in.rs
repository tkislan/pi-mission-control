use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Request, State};
use axum::http::header::{AUTHORIZATION, HOST, ORIGIN, UPGRADE};
use axum::http::{HeaderMap, Method};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use diesel::prelude::*;
use diesel_async::pooled_connection::deadpool::Pool;
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use jsonwebtoken::get_current_timestamp;
use protocol::{Credentials, Object, SignedIn};
use tokio::sync::Semaphore;
use tokio::task::spawn_blocking;
use tokio::time::timeout;
use uuid::Uuid;

use crate::bearer::bearer_value;
use crate::error::Error;
use crate::password;
use crate::schema::users;
use crate::token::{Claims, SigningKey};

const COOKIE_NAME: &str = "sign_in";

// Each check takes as much memory as the stored hash asks for.
pub const PASSWORD_CHECKS_AT_ONCE: usize = 4;
const CHECK_WAIT_LIMIT: Duration = Duration::from_secs(1);

pub async fn create(
    State(pool): State<Pool<AsyncPgConnection>>,
    State(signing_key): State<SigningKey>,
    State(password_checks): State<Arc<Semaphore>>,
    Json(Object(Credentials { username, password })): Json<Object<Credentials>>,
) -> Result<(CookieJar, Json<SignedIn>), Error> {
    let Ok(permit) = timeout(CHECK_WAIT_LIMIT, password_checks.acquire_owned()).await else {
        return Err(Error::TooManySignIns);
    };
    let permit = permit.expect("nothing closes the semaphore");

    let user: Option<(Uuid, String)> = users::table
        .filter(users::username.eq(&username))
        .select((users::id, users::password_hash))
        .first(&mut pool.get().await?)
        .await
        .optional()?;

    let user_id = spawn_blocking(move || {
        let _permit = permit;
        let Some((user_id, password_hash)) = user else {
            // Takes as long as a wrong password, so the time doesn't show which usernames exist.
            password::hash(&password)?;
            return Err(Error::WrongCredentials);
        };
        if password::matches(&password, &password_hash)? {
            Ok(user_id)
        } else {
            Err(Error::WrongCredentials)
        }
    })
    .await
    .expect("a password check doesn't panic")?;

    let claims = Claims::new(user_id, username.clone(), get_current_timestamp())?;
    Ok((
        cookie_with(&signing_key, &claims),
        Json(SignedIn { username }),
    ))
}

pub async fn me(Extension(Claims { username, .. }): Extension<Claims>) -> Json<SignedIn> {
    Json(SignedIn { username })
}

pub async fn require(
    State(signing_key): State<SigningKey>,
    mut request: Request,
    next: Next,
) -> Result<Response, Error> {
    let claims = claims_in(request.headers(), &signing_key)?;
    let renewed = claims.renewed(get_current_timestamp());
    request.extensions_mut().insert(claims);

    let response = next.run(request).await;
    Ok(match renewed {
        Some(claims) => (cookie_with(&signing_key, &claims), response).into_response(),
        None => response,
    })
}

pub async fn refuse_other_sites(request: Request, next: Next) -> Result<Response, Error> {
    let headers = request.headers();
    let is_websocket = headers.contains_key(UPGRADE);
    let only_reads = !is_websocket
        && matches!(
            *request.method(),
            Method::GET | Method::HEAD | Method::OPTIONS
        );
    let is_allowed = only_reads
        || match headers.get("Sec-Fetch-Site") {
            Some(site) => site == "same-origin" || site == "none",
            None if is_websocket => is_from_same_host(headers),
            None => !headers.contains_key(ORIGIN),
        };

    if is_allowed {
        Ok(next.run(request).await)
    } else {
        Err(Error::OtherSite)
    }
}

/// For Chromium, which sends no `Sec-Fetch-Site` when it opens a WebSocket.
fn is_from_same_host(headers: &HeaderMap) -> bool {
    let Some(origin) = headers.get(ORIGIN) else {
        // Every browser sends one with a WebSocket, so this client isn't a browser.
        return true;
    };
    let origin = origin.to_str().ok();
    let host = headers.get(HOST).and_then(|host| host.to_str().ok());
    origin
        .and_then(|origin| origin.split_once("://"))
        .is_some_and(|(_, origin_host)| Some(origin_host) == host)
}

fn claims_in(headers: &HeaderMap, signing_key: &SigningKey) -> Result<Claims, Error> {
    let from_cookie = CookieJar::from_headers(headers)
        .get(COOKIE_NAME)
        .map(|cookie| signing_key.verify(cookie.value()))
        .transpose()?;
    let from_header = headers
        .get(AUTHORIZATION)
        .map(|header| signing_key.verify(bearer_value(header).ok_or(Error::InvalidToken)?))
        .transpose()?;

    match (from_cookie, from_header) {
        (Some(cookie), Some(header)) if cookie.user_id != header.user_id => {
            Err(Error::TokensOfTwoUsers)
        }
        (Some(claims), _) | (None, Some(claims)) => Ok(claims),
        (None, None) => Err(Error::MissingToken),
    }
}

fn cookie_with(signing_key: &SigningKey, claims: &Claims) -> CookieJar {
    let lifetime = Duration::from_secs(claims.expires_at.saturating_sub(claims.issued_at));
    let cookie = Cookie::build((COOKIE_NAME, signing_key.sign(claims)))
        .http_only(true)
        .secure(true)
        .same_site(SameSite::Strict)
        .path("/")
        .max_age(
            lifetime
                .try_into()
                .expect("a token lives for 7 days at most"),
        );
    CookieJar::new().add(cookie)
}

#[cfg(test)]
#[path = "sign_in_tests.rs"]
mod tests;
