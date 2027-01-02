use std::future::poll_fn;
use std::pin::Pin;
use std::sync::LazyLock;

use axum::body::{Body, HttpBody};
use axum::extract::{Path, Query, State};
use axum::http::header::{ETAG, IF_MATCH};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::{Extension, Json};
use base64::prelude::{BASE64_STANDARD, Engine};
use protocol::{
    DirectoryListing, JsonRpcVersion, PathParams, ReadFileResult, RecursiveParams, ServerRequest,
    WriteFileParams,
};
use regex::Regex;
use sha2::{Digest, Sha256};

use crate::error::Error;
use crate::hosts::ConnectedHosts;
use crate::rest::no_content;
use crate::token::Claims;

/// The host has the same limit, so change both together.
const MAX_CONTENT_BYTES: usize = 2 * 1024 * 1024;

// A client still sending when the server answers can miss the answer, so a body is read up to here.
const DRAIN_LIMIT: usize = 64 * 1024 * 1024;

static ETAG_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^"([A-Za-z0-9+/]{43}=)"$"#).expect("the pattern is a valid regex")
});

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
) -> Result<([(HeaderName, String); 1], Vec<u8>), Error> {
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
        Ok(content) if content.len() <= MAX_CONTENT_BYTES => {
            Ok(([(ETAG, etag_of(&content))], content))
        }
        _ => Err(Error::InvalidAnswer),
    }
}

pub async fn write_file(
    Extension(Claims { user_id, .. }): Extension<Claims>,
    State(connected_hosts): State<ConnectedHosts>,
    Path(name): Path<String>,
    Query(PathParams { path }): Query<PathParams>,
    headers: HeaderMap,
    body: Body,
) -> Result<(StatusCode, [(HeaderName, String); 1]), Error> {
    let content = read_content(body).await?;
    // After the body, because a client that is still sending it can miss the answer.
    let expected_sha256 = expected_sha256_in(&headers)?;
    let etag = etag_of(&content);
    let call = connected_hosts.next_call(user_id, &name)?;
    let request = |id| ServerRequest::WriteFile {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params: WriteFileParams {
            path,
            content: BASE64_STANDARD.encode(content),
            expected_sha256,
        },
    };
    let status = no_content(&call.make(request).await?)?;
    Ok((status, [(ETAG, etag)]))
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

fn etag_of(content: &[u8]) -> String {
    format!("\"{}\"", BASE64_STANDARD.encode(Sha256::digest(content)))
}

fn expected_sha256_in(headers: &HeaderMap) -> Result<Option<String>, Error> {
    let mut etags = headers.get_all(IF_MATCH).iter();
    let Some(etag) = etags.next() else {
        return Ok(None);
    };
    match (sha256_in(etag), etags.next()) {
        (Some(sha256), None) => Ok(Some(sha256.to_owned())),
        _ => Err(Error::InvalidIfMatch),
    }
}

fn sha256_in(etag: &HeaderValue) -> Option<&str> {
    let (_, [sha256]) = ETAG_REGEX.captures(etag.to_str().ok()?)?.extract();
    Some(sha256)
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

#[cfg(test)]
#[path = "files_tests.rs"]
mod tests;
