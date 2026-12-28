use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use protocol::{
    GitBranchList, GitChanges, GitCheckoutResult, GitDirectoryParams, GitStashList, GitStashParams,
    JsonRpcVersion, ServerRequest,
};
use serde_json::Value;
use serde_json::value::RawValue;

use crate::error::Error;
use crate::files::no_content;
use crate::hosts::ConnectedHosts;
use crate::sessions::parse_object;
use crate::token::Claims;

type TargetHost = (Extension<Claims>, State<ConnectedHosts>, Path<String>);

pub async fn list_changes(
    target: TargetHost,
    Query(params): Query<GitDirectoryParams>,
) -> Result<Json<GitChanges>, Error> {
    let request = |id| ServerRequest::GitListChanges {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params,
    };
    let result = call(target, request).await?;
    let Ok(changes) = serde_json::from_value(result) else {
        return Err(Error::WrongResult);
    };
    Ok(Json(changes))
}

pub async fn list_branches(
    target: TargetHost,
    Query(params): Query<GitDirectoryParams>,
) -> Result<Json<GitBranchList>, Error> {
    let request = |id| ServerRequest::GitListBranches {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params,
    };
    let result = call(target, request).await?;
    let Ok(branches) = serde_json::from_value(result) else {
        return Err(Error::WrongResult);
    };
    Ok(Json(branches))
}

pub async fn stage(
    target: TargetHost,
    Json(body): Json<Box<RawValue>>,
) -> Result<StatusCode, Error> {
    let params = parse_object(&body)?;
    let request = |id| ServerRequest::GitStage {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params,
    };
    no_content(&call(target, request).await?)
}

pub async fn unstage(
    target: TargetHost,
    Json(body): Json<Box<RawValue>>,
) -> Result<StatusCode, Error> {
    let params = parse_object(&body)?;
    let request = |id| ServerRequest::GitUnstage {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params,
    };
    no_content(&call(target, request).await?)
}

pub async fn reject(
    target: TargetHost,
    Json(body): Json<Box<RawValue>>,
) -> Result<StatusCode, Error> {
    let params = parse_object(&body)?;
    let request = |id| ServerRequest::GitReject {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params,
    };
    no_content(&call(target, request).await?)
}

pub async fn commit(
    target: TargetHost,
    Json(body): Json<Box<RawValue>>,
) -> Result<StatusCode, Error> {
    let params = parse_object(&body)?;
    let request = |id| ServerRequest::GitCommit {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params,
    };
    no_content(&call(target, request).await?)
}

pub async fn pull(
    target: TargetHost,
    Json(body): Json<Box<RawValue>>,
) -> Result<StatusCode, Error> {
    let params = parse_object(&body)?;
    let request = |id| ServerRequest::GitPull {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params,
    };
    no_content(&call(target, request).await?)
}

pub async fn push(
    target: TargetHost,
    Json(body): Json<Box<RawValue>>,
) -> Result<StatusCode, Error> {
    let params = parse_object(&body)?;
    let request = |id| ServerRequest::GitPush {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params,
    };
    no_content(&call(target, request).await?)
}

pub async fn sync(
    target: TargetHost,
    Json(body): Json<Box<RawValue>>,
) -> Result<StatusCode, Error> {
    let params = parse_object(&body)?;
    let request = |id| ServerRequest::GitSync {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params,
    };
    no_content(&call(target, request).await?)
}

pub async fn checkout(
    target: TargetHost,
    Json(body): Json<Box<RawValue>>,
) -> Result<Json<GitCheckoutResult>, Error> {
    let params = parse_object(&body)?;
    let request = |id| ServerRequest::GitCheckout {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params,
    };
    let result = call(target, request).await?;
    let Ok(outcome) = serde_json::from_value(result) else {
        return Err(Error::WrongResult);
    };
    Ok(Json(outcome))
}

pub async fn list_stash(
    target: TargetHost,
    Query(params): Query<GitDirectoryParams>,
) -> Result<Json<GitStashList>, Error> {
    let request = |id| ServerRequest::GitListStash {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params,
    };
    let result = call(target, request).await?;
    let Ok(stash) = serde_json::from_value(result) else {
        return Err(Error::WrongResult);
    };
    Ok(Json(stash))
}

pub async fn drop_stash(
    target: TargetHost,
    Query(params): Query<GitStashParams>,
) -> Result<StatusCode, Error> {
    let request = |id| ServerRequest::GitDropStash {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params,
    };
    no_content(&call(target, request).await?)
}

pub async fn restore_stash(
    target: TargetHost,
    Json(body): Json<Box<RawValue>>,
) -> Result<StatusCode, Error> {
    let params = parse_object(&body)?;
    let request = |id| ServerRequest::GitRestoreStash {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params,
    };
    no_content(&call(target, request).await?)
}

async fn call(
    (Extension(claims), State(connected_hosts), Path(name)): TargetHost,
    request: impl FnOnce(u32) -> ServerRequest,
) -> Result<Value, Error> {
    let call = connected_hosts.next_call(claims.user_id, &name)?;
    call.make(request).await
}

#[cfg(test)]
#[path = "git_tests.rs"]
mod tests;
