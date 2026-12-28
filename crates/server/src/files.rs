use std::future::poll_fn;
use std::pin::Pin;

use axum::body::{Body, HttpBody};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use base64::prelude::{BASE64_STANDARD, Engine};
use protocol::{
    DirectoryListing, JsonRpcVersion, PathParams, ReadFileResult, RecursiveParams, ServerRequest,
    WriteFileParams,
};
use serde_json::Value;

use crate::error::Error;
use crate::hosts::ConnectedHosts;
use crate::token::Claims;

/// The host has the same limit, so change both together.
const MAX_CONTENT_BYTES: usize = 2 * 1024 * 1024;

// A client still sending when the server answers can miss the answer, so a body is read up to here.
const DRAIN_LIMIT: usize = 64 * 1024 * 1024;

pub async fn list_directory(
    Extension(Claims { user_id, .. }): Extension<Claims>,
    State(connected_hosts): State<ConnectedHosts>,
    Path(name): Path<String>,
    Query(params): Query<PathParams>,
) -> Result<Json<DirectoryListing>, Error> {
    let call = connected_hosts.next_call(user_id, &name)?;
    let request = |id| ServerRequest::ListDirectory {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params,
    };
    let result = call.make(request).await?;
    let Ok(listing) = serde_json::from_value(result) else {
        return Err(Error::WrongResult);
    };
    Ok(Json(listing))
}

pub async fn create_directory(
    Extension(Claims { user_id, .. }): Extension<Claims>,
    State(connected_hosts): State<ConnectedHosts>,
    Path(name): Path<String>,
    Query(params): Query<RecursiveParams>,
) -> Result<StatusCode, Error> {
    let call = connected_hosts.next_call(user_id, &name)?;
    let request = |id| ServerRequest::CreateDirectory {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params,
    };
    no_content(&call.make(request).await?)
}

pub async fn delete_directory(
    Extension(Claims { user_id, .. }): Extension<Claims>,
    State(connected_hosts): State<ConnectedHosts>,
    Path(name): Path<String>,
    Query(params): Query<RecursiveParams>,
) -> Result<StatusCode, Error> {
    let call = connected_hosts.next_call(user_id, &name)?;
    let request = |id| ServerRequest::DeleteDirectory {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params,
    };
    no_content(&call.make(request).await?)
}

pub async fn read_file(
    Extension(Claims { user_id, .. }): Extension<Claims>,
    State(connected_hosts): State<ConnectedHosts>,
    Path(name): Path<String>,
    Query(params): Query<PathParams>,
) -> Result<Vec<u8>, Error> {
    let call = connected_hosts.next_call(user_id, &name)?;
    let request = |id| ServerRequest::ReadFile {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params,
    };
    let result = call.make(request).await?;
    let Ok(ReadFileResult { content }) = serde_json::from_value(result) else {
        return Err(Error::WrongResult);
    };
    match BASE64_STANDARD.decode(content) {
        Ok(content) if content.len() <= MAX_CONTENT_BYTES => Ok(content),
        _ => Err(Error::InvalidAnswer),
    }
}

pub async fn write_file(
    Extension(Claims { user_id, .. }): Extension<Claims>,
    State(connected_hosts): State<ConnectedHosts>,
    Path(name): Path<String>,
    Query(PathParams { path }): Query<PathParams>,
    body: Body,
) -> Result<StatusCode, Error> {
    let content = read_content(body).await?;
    let call = connected_hosts.next_call(user_id, &name)?;
    let request = |id| ServerRequest::WriteFile {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params: WriteFileParams {
            path,
            content: BASE64_STANDARD.encode(content),
        },
    };
    no_content(&call.make(request).await?)
}

pub async fn delete_file(
    Extension(Claims { user_id, .. }): Extension<Claims>,
    State(connected_hosts): State<ConnectedHosts>,
    Path(name): Path<String>,
    Query(params): Query<PathParams>,
) -> Result<StatusCode, Error> {
    let call = connected_hosts.next_call(user_id, &name)?;
    let request = |id| ServerRequest::DeleteFile {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params,
    };
    no_content(&call.make(request).await?)
}

async fn read_content(mut body: Body) -> Result<Vec<u8>, Error> {
    let mut content = Vec::new();
    let mut size = 0;
    while let Some(frame) = poll_fn(|context| Pin::new(&mut body).poll_frame(context)).await {
        let Ok(data) = frame.map_err(Error::UnreadableBody)?.into_data() else {
            continue;
        };
        size += data.len();
        if size <= MAX_CONTENT_BYTES {
            content.extend_from_slice(&data);
        } else if size > DRAIN_LIMIT {
            break;
        }
    }
    if size > MAX_CONTENT_BYTES {
        return Err(Error::BodyTooLarge);
    }
    Ok(content)
}

pub fn no_content(result: &Value) -> Result<StatusCode, Error> {
    if result.is_null() {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(Error::WrongResult)
    }
}

#[cfg(test)]
#[path = "files_tests.rs"]
mod tests;
