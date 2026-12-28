use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use protocol::{
    JsonRpcVersion, Object, ServerRequest, SessionList, SessionParams, SessionTranscript,
    StartSessionParams, StartedSession,
};
use serde::de::DeserializeOwned;
use serde_json::value::RawValue;

use crate::error::Error;
use crate::hosts::ConnectedHosts;
use crate::token::Claims;

/// Half of axum's body limit, above which axum stops reading and the client can miss the 413.
const MAX_PROMPT_BYTES: usize = 1024 * 1024;

pub async fn start(
    Extension(Claims { user_id, .. }): Extension<Claims>,
    State(connected_hosts): State<ConnectedHosts>,
    Path(name): Path<String>,
    Json(body): Json<Box<RawValue>>,
) -> Result<(StatusCode, Json<StartedSession>), Error> {
    let params: StartSessionParams = parse_object(&body)?;
    if params.prompt.len() > MAX_PROMPT_BYTES {
        return Err(Error::PromptTooLarge);
    }
    let call = connected_hosts.next_call(user_id, &name)?;
    let request = |id| ServerRequest::StartSession {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params,
    };
    let result = call.make(request).await?;
    let Ok(session) = serde_json::from_value(result) else {
        return Err(Error::WrongResult);
    };
    Ok((StatusCode::CREATED, Json(session)))
}

pub async fn list(
    Extension(Claims { user_id, .. }): Extension<Claims>,
    State(connected_hosts): State<ConnectedHosts>,
    Path(name): Path<String>,
) -> Result<Json<SessionList>, Error> {
    let call = connected_hosts.next_call(user_id, &name)?;
    let request = |id| ServerRequest::ListSessions {
        jsonrpc: JsonRpcVersion::V2,
        id,
    };
    let result = call.make(request).await?;
    let Ok(sessions) = serde_json::from_value(result) else {
        return Err(Error::WrongResult);
    };
    Ok(Json(sessions))
}

pub async fn read(
    Extension(Claims { user_id, .. }): Extension<Claims>,
    State(connected_hosts): State<ConnectedHosts>,
    Path((name, session_id)): Path<(String, String)>,
) -> Result<Json<SessionTranscript>, Error> {
    let call = connected_hosts.next_call(user_id, &name)?;
    let request = |id| ServerRequest::ReadSession {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params: SessionParams { id: session_id },
    };
    let result = call.make(request).await?;
    let Ok(transcript) = serde_json::from_value(result) else {
        return Err(Error::WrongResult);
    };
    Ok(Json(transcript))
}

/// Reads the object in a body that `Json` has already checked for its syntax.
///
/// In one step, a wrong value in front of broken JSON would get 422 instead of 400.
pub fn parse_object<T: DeserializeOwned>(body: &RawValue) -> Result<T, Error> {
    let Json(Object(value)) = Json::<Object<T>>::from_bytes(body.get().as_bytes())?;
    Ok(value)
}

#[cfg(test)]
#[path = "sessions_tests.rs"]
mod tests;
