use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::error::Error;
use crate::test_server::{
    KEY, LONG_SILENCE, TestServer, id_of, receive_call, response, send_result, start_request,
    status_and_text,
};

fn pull_request() -> Value {
    json!({
        "number": 7,
        "url": "https://github.com/owner/repository/pull/7",
        "state": "open",
        "additions": 120,
        "deletions": 30,
        "changedFiles": 4,
        "review": null,
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn turns_a_request_into_a_call_and_the_result_into_its_response() {
    let server = TestServer::start(LONG_SILENCE).await;
    let mut host = server.registered_host().await;

    for (id, result) in [(1, pull_request()), (2, Value::Null)] {
        let request = server.request(Method::GET, "build-box/github/pull-request?directory=a%20b");
        let pending = start_request(request);
        assert_eq!(
            receive_call(&mut host).await,
            json!({
                "type": "call",
                "jsonrpc": "2.0",
                "id": id,
                "method": "readPullRequest",
                "params": {"directory": "a b"},
            })
        );
        send_result(&mut host, id, &result).await;

        let response = response(pending).await;
        assert_eq!(response.status(), StatusCode::OK, "{result}");
        assert_eq!(response.json::<Value>().await.unwrap(), result);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_502_to_a_pull_request_without_a_review() {
    let server = TestServer::start(LONG_SILENCE).await;
    let mut host = server.registered_host().await;
    let mut result = pull_request();
    result.as_object_mut().unwrap().remove("review");

    let request = server.request(Method::GET, "build-box/github/pull-request?directory=.");
    let pending = start_request(request);
    let call = receive_call(&mut host).await;
    send_result(&mut host, id_of(&call), &result).await;

    assert_eq!(
        status_and_text(pending).await,
        (StatusCode::BAD_GATEWAY, Error::WrongResult.to_string())
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_401_to_a_request_with_an_api_key() {
    let server = TestServer::start(LONG_SILENCE).await;
    let address = server.address;
    let url = format!("http://{address}/api/hosts/build-box/github/pull-request?directory=.");
    let request = reqwest::Client::new().get(url).bearer_auth(KEY);

    let status = response(start_request(request)).await.status();

    assert_eq!(status, StatusCode::UNAUTHORIZED);
}
