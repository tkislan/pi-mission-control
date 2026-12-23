use std::sync::LazyLock;

use axum::extract::{FromRef, FromRequestParts};
use axum::http::HeaderMap;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use diesel::prelude::*;
use diesel_async::pooled_connection::deadpool::Pool;
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use regex::Regex;
use uuid::Uuid;

use crate::error::Error;
use crate::schema::api_keys;

static BEARER_KEY_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new("^(?i:Bearer) +([[:graph:]]+)$").expect("the pattern is a valid regex")
});

pub struct KeyOwner(pub Uuid);

impl<S> FromRequestParts<S> for KeyOwner
where
    Pool<AsyncPgConnection>: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = Error;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<KeyOwner, Error> {
        let key = bearer_key(&parts.headers).ok_or(Error::InvalidApiKey)?;
        let mut connection = Pool::from_ref(state).get().await?;
        let user_id = api_keys::table
            .filter(api_keys::key.eq(key))
            .select(api_keys::user_id)
            .first(&mut connection)
            .await
            .optional()?;

        user_id.map(KeyOwner).ok_or(Error::InvalidApiKey)
    }
}

fn bearer_key(headers: &HeaderMap) -> Option<&str> {
    let header = headers.get(AUTHORIZATION)?.to_str().ok()?;
    let (_, [key]) = BEARER_KEY_REGEX.captures(header)?.extract();
    Some(key)
}
