use std::sync::LazyLock;

use axum::extract::{FromRef, FromRequestParts};
use axum::http::HeaderValue;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use diesel::prelude::*;
use diesel_async::pooled_connection::deadpool::Pool;
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use regex::Regex;
use uuid::Uuid;

use crate::error::Error;
use crate::schema::api_keys;

static BEARER_REGEX: LazyLock<Regex> = LazyLock::new(|| {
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
        let header = parts.headers.get(AUTHORIZATION);
        let key = header.and_then(bearer_value).ok_or(Error::InvalidApiKey)?;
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

pub fn bearer_value(header: &HeaderValue) -> Option<&str> {
    let (_, [value]) = BEARER_REGEX.captures(header.to_str().ok()?)?.extract();
    Some(value)
}
