//! What the REST handlers that pass a request on to a host share.

use axum::Json;
use axum::http::StatusCode;
use protocol::Object;
use serde::de::DeserializeOwned;
use serde_json::Value;
use serde_json::value::RawValue;

use crate::error::Error;

/// Reads the object in a body that `Json` has already checked for its syntax.
///
/// In one step, a wrong value in front of broken JSON would get 422 instead of 400.
pub fn parse_object<T: DeserializeOwned>(body: &RawValue) -> Result<T, Error> {
    let Json(Object(value)) = Json::<Object<T>>::from_bytes(body.get().as_bytes())?;
    Ok(value)
}

pub fn no_content(result: &Value) -> Result<StatusCode, Error> {
    if result.is_null() {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(Error::WrongResult)
    }
}
