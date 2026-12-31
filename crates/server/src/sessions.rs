use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use protocol::{
    JsonRpcVersion, SendPromptParams, ServerRequest, SessionList, SessionParams, SessionTranscript,
    StartSessionParams, StartedSession,
};
use serde_json::value::RawValue;

use crate::error::Error;
use crate::hosts::ConnectedHosts;
use crate::rest::{no_content, parse_object};
use crate::token::Claims;

/// Half of axum's body limit, above which axum stops reading and the client can miss the 413.
const MAX_PROMPT_BYTES: usize = 1024 * 1024;

pub async fn start(
    Extension(Claims { user_id, .. }): Extension<Claims>,
    State(connected_hosts): State<ConnectedHosts>,
    Path(name): Path<String>,
    Json(body): Json<Box<RawValue>>,
) -> Result<(StatusCode, Json<StartedSession>), Error> {
    let params = parse_prompt(&body)?;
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

pub async fn send_prompt(
    Extension(Claims { user_id, .. }): Extension<Claims>,
    State(connected_hosts): State<ConnectedHosts>,
    Path((name, session_id)): Path<(String, String)>,
    Json(body): Json<Box<RawValue>>,
) -> Result<StatusCode, Error> {
    let StartSessionParams { prompt } = parse_prompt(&body)?;
    let call = connected_hosts.next_call(user_id, &name)?;
    let request = |id| ServerRequest::SendPrompt {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params: SendPromptParams {
            id: session_id,
            prompt,
        },
    };
    no_content(&call.make(request).await?)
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

fn parse_prompt(body: &RawValue) -> Result<StartSessionParams, Error> {
    let params: StartSessionParams = parse_object(body)?;
    if params.prompt.len() > MAX_PROMPT_BYTES {
        return Err(Error::PromptTooLarge);
    }
    Ok(params)
}

#[cfg(test)]
#[path = "sessions_tests.rs"]
mod tests;
