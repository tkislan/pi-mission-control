use std::time::Duration;

use axum::extract::{Request, State};
use axum::http::header::{AUTHORIZATION, ORIGIN};
use axum::http::{HeaderMap, Method};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use diesel::prelude::*;
use diesel_async::pooled_connection::deadpool::Pool;
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use jsonwebtoken::get_current_timestamp;
use protocol::{Credentials, MAXIMUM_USERNAME_CHARACTERS, SignedIn};
use tokio::sync::Semaphore;
use tokio::task::spawn_blocking;
use uuid::Uuid;

use crate::api_key::bearer_value;
use crate::error::Error;
use crate::password;
use crate::schema::users;
use crate::token::{Claims, SigningKey};

const COOKIE_NAME: &str = "sign_in";

// Each check takes as much memory as the stored hash asks for.
static PASSWORD_CHECKS: Semaphore = Semaphore::const_new(4);

pub async fn create(
    State(pool): State<Pool<AsyncPgConnection>>,
    State(signing_key): State<SigningKey>,
    Json(Credentials { username, password }): Json<Credentials>,
) -> Result<(CookieJar, Json<SignedIn>), Error> {
    if username.chars().count() > MAXIMUM_USERNAME_CHARACTERS {
        return Err(Error::UsernameTooLong);
    }
    // Postgres refuses this character in a query, instead of finding no user.
    if username.contains('\0') {
        return Err(Error::WrongCredentials);
    }

    let user: Option<(Uuid, String)> = users::table
        .filter(users::username.eq(&username))
        .select((users::id, users::password_hash))
        .first(&mut pool.get().await?)
        .await
        .optional()?;

    let permit = PASSWORD_CHECKS
        .acquire()
        .await
        .expect("nothing closes the semaphore");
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

pub async fn read(Extension(Claims { username, .. }): Extension<Claims>) -> Json<SignedIn> {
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
    let is_allowed = matches!(
        *request.method(),
        Method::GET | Method::HEAD | Method::OPTIONS
    ) || match headers.get("Sec-Fetch-Site") {
        Some(site) => site == "same-origin" || site == "none",
        None => !headers.contains_key(ORIGIN),
    };

    if is_allowed {
        Ok(next.run(request).await)
    } else {
        Err(Error::OtherSite)
    }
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
