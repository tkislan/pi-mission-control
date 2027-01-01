use axum::extract::{Path, Query, State};
use axum::{Extension, Json};
use protocol::{GitDirectoryParams, JsonRpcVersion, PullRequest, ServerRequest};

use crate::error::Error;
use crate::hosts::ConnectedHosts;
use crate::token::Claims;

pub async fn read_pull_request(
    Extension(Claims { user_id, .. }): Extension<Claims>,
    State(connected_hosts): State<ConnectedHosts>,
    Path(name): Path<String>,
    Query(params): Query<GitDirectoryParams>,
) -> Result<Json<Option<PullRequest>>, Error> {
    let call = connected_hosts.next_call(user_id, &name)?;
    let request = |id| ServerRequest::ReadPullRequest {
        jsonrpc: JsonRpcVersion::V2,
        id,
        params,
    };
    let result = call.make(request).await?;
    let Ok(pull_request) = serde_json::from_value(result) else {
        return Err(Error::WrongResult);
    };
    Ok(Json(pull_request))
}

#[cfg(test)]
#[path = "github_tests.rs"]
mod tests;
