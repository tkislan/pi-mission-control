use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use super::harness::DevHost;
use crate::test_server::{LONG_SILENCE, TestServer, start_request, status_and_text};

#[tokio::test(flavor = "multi_thread")]
async fn reads_a_pull_request_through_the_gh_of_a_real_dev_host() {
    let server = TestServer::start(LONG_SILENCE).await;
    let host = DevHost::start(&server);
    server
        .wait_for(&server.token, host.listed_as("online"))
        .await;

    let output = json!({
        "number": 7,
        "url": "https://github.com/owner/repository/pull/7",
        "state": "OPEN",
        "isDraft": true,
        "additions": 120,
        "deletions": 30,
        "changedFiles": 4,
        "reviewDecision": "REVIEW_REQUIRED",
    });
    host.install("gh", &format!("echo '{output}'"));
    assert_eq!(
        read(&server).await,
        json!({
            "number": 7,
            "url": "https://github.com/owner/repository/pull/7",
            "state": "draft",
            "additions": 120,
            "deletions": 30,
            "changedFiles": 4,
            "review": "required",
        })
    );

    host.install("gh", "exit 1");
    assert_eq!(read(&server).await, Value::Null);
}

async fn read(server: &TestServer) -> Value {
    let request = server.request(Method::GET, "build-box/github/pull-request?directory=.");
    let (status, body) = status_and_text(start_request(request)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    serde_json::from_str(&body).unwrap()
}
