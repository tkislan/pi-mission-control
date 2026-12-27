use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use protocol::{
    JsonRpcVersion, Object, ServerRequest, SessionList, SessionParams, SessionTranscript,
    StartSessionParams, StartedSession,
};

use crate::error::Error;
use crate::hosts::ConnectedHosts;
use crate::token::Claims;

pub async fn start(
    Extension(Claims { user_id, .. }): Extension<Claims>,
    State(connected_hosts): State<ConnectedHosts>,
    Path(name): Path<String>,
    Json(Object(params)): Json<Object<StartSessionParams>>,
) -> Result<(StatusCode, Json<StartedSession>), Error> {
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

#[cfg(test)]
#[path = "sessions_tests.rs"]
mod tests;
