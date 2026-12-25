use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use protocol::{
    DirectoryListing, JsonRpcVersion, PathParams, RecursiveParams, ServerRequest, WriteFileParams,
};
use serde_json::Value;

use crate::api_key::KeyOwner;
use crate::error::Error;
use crate::hosts::ConnectedHosts;

pub async fn list_directory(
    KeyOwner(user_id): KeyOwner,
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
    let answer = call.make(request, Bytes::new()).await?;
    let Ok(listing) = serde_json::from_value(answer.result) else {
        return Err(Error::WrongResult);
    };
    Ok(Json(listing))
}

pub async fn create_directory(
    KeyOwner(user_id): KeyOwner,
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
    no_content(&call.make(request, Bytes::new()).await?.result)
}

pub async fn delete_directory(
    KeyOwner(user_id): KeyOwner,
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
    no_content(&call.make(request, Bytes::new()).await?.result)
}

pub async fn read_file(
    KeyOwner(user_id): KeyOwner,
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
    Ok(call.make(request, Bytes::new()).await?.content)
}

pub async fn write_file(
    KeyOwner(user_id): KeyOwner,
    State(connected_hosts): State<ConnectedHosts>,
    Path(name): Path<String>,
    Query(PathParams { path }): Query<PathParams>,
    content: Bytes,
) -> Result<StatusCode, Error> {
    let call = connected_hosts.next_call(user_id, &name)?;
    let content_size = u32::try_from(content.len()).expect("the route limits the body to 5 MiB");
    let request = |id| ServerRequest::WriteFile {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params: WriteFileParams { path, content_size },
    };
    no_content(&call.make(request, content).await?.result)
}

pub async fn delete_file(
    KeyOwner(user_id): KeyOwner,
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
    no_content(&call.make(request, Bytes::new()).await?.result)
}

fn no_content(result: &Value) -> Result<StatusCode, Error> {
    if result.is_null() {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(Error::WrongResult)
    }
}
