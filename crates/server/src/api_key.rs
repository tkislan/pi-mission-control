use axum::extract::{FromRef, FromRequestParts};
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use diesel::prelude::*;
use diesel_async::pooled_connection::deadpool::Pool;
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use uuid::Uuid;

use crate::bearer::bearer_value;
use crate::error::Error;
use crate::schema::api_keys;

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
