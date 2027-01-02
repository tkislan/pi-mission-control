use std::time::{Duration, Instant};

use futures_util::{SinkExt, StreamExt};
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};
use tokio_tungstenite::tungstenite::Message;

use crate::error::Error;
use crate::test_server::{
    HostSocket, LONG_SILENCE, TestServer, id_of, receive, receive_call, send_json, send_result,
    start_request, status_and_text,
};

async fn answer_call(
    server: &TestServer,
    host: &mut HostSocket,
    method: Method,
    path: &str,
    mut answer: Value,
) -> (StatusCode, String) {
    let pending = start_request(server.request(method, path));
    answer["jsonrpc"] = "2.0".into();
    answer["id"] = id_of(&receive_call(host).await).into();
    send_json(host, &answer).await;
    status_and_text(pending).await
}

#[tokio::test(flavor = "multi_thread")]
async fn gives_each_of_two_waiting_reads_the_content_of_its_own_answer() {
    let server = TestServer::start(LONG_SILENCE).await;
    let mut host = server.registered_host().await;
    let first = start_request(server.request(Method::GET, "build-box/file?path=first"));
    let first_id = id_of(&receive_call(&mut host).await);
    let second = start_request(server.request(Method::GET, "build-box/file?path=second"));
    let second_id = id_of(&receive_call(&mut host).await);

    send_result(&mut host, second_id, &json!({"content": "c2Vjb25k"})).await;
    send_result(&mut host, first_id, &json!({"content": "Zmlyc3Q="})).await;

    assert_eq!(
        status_and_text(first).await,
        (StatusCode::OK, "first".to_owned())
    );
    assert_eq!(
        status_and_text(second).await,
        (StatusCode::OK, "second".to_owned())
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_a_failed_operation_with_the_status_of_its_reason() {
    let server = TestServer::start(LONG_SILENCE).await;
    let mut host = server.registered_host().await;
    let cases = [
        (
            json!({"code": 1, "data": "notFound"}),
            StatusCode::NOT_FOUND,
        ),
        (
            json!({"code": 1, "data": "alreadyExists"}),
            StatusCode::CONFLICT,
        ),
        (json!({"code": 1, "data": "notEmpty"}), StatusCode::CONFLICT),
        (
            json!({"code": 1, "data": "wrongType"}),
            StatusCode::CONFLICT,
        ),
        (
            json!({"code": 1, "data": "permissionDenied"}),
            StatusCode::FORBIDDEN,
        ),
        (
            json!({"code": 1, "data": "tooLarge"}),
            StatusCode::PAYLOAD_TOO_LARGE,
        ),
        (
            json!({"code": 1, "data": "changed"}),
            StatusCode::PRECONDITION_FAILED,
        ),
        (
            json!({"code": 1, "data": "hostStopping"}),
            StatusCode::SERVICE_UNAVAILABLE,
        ),
        (
            json!({"code": 1, "data": "timedOut"}),
            StatusCode::GATEWAY_TIMEOUT,
        ),
        (json!({"code": 1, "data": "other"}), StatusCode::BAD_GATEWAY),
        (json!({"code": 1, "data": null}), StatusCode::BAD_GATEWAY),
        (
            json!({"code": 2, "data": "notFound"}),
            StatusCode::BAD_GATEWAY,
        ),
        (json!({"code": -32601}), StatusCode::BAD_GATEWAY),
    ];

    for (mut error, status) in cases {
        error["message"] = "the host's words".into();
        let answer = json!({"error": error});

        let path = "build-box/file?path=a";
        let response = answer_call(&server, &mut host, Method::PUT, path, answer).await;

        assert_eq!(response, (status, "the host's words".to_owned()), "{error}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_502_to_an_answer_that_breaks_the_protocol() {
    let server = TestServer::start(LONG_SILENCE).await;
    let mut host = server.registered_host().await;
    // 2 MiB and 1 byte, in as many characters as 2 MiB take.
    let too_large = "AAAA".repeat(699_051);
    let cases = [
        (
            Method::DELETE,
            "file",
            json!({"error": {"code": 1}}),
            Error::InvalidAnswer,
        ),
        (
            Method::DELETE,
            "file",
            json!({"error": {"code": 1, "message": "", "data": "busy"}}),
            Error::InvalidAnswer,
        ),
        (Method::DELETE, "file", json!({}), Error::InvalidAnswer),
        (
            Method::DELETE,
            "file",
            json!({"result": {"entries": []}}),
            Error::WrongResult,
        ),
        (
            Method::GET,
            "directory",
            json!({"result": null}),
            Error::WrongResult,
        ),
        (
            Method::GET,
            "file",
            json!({"result": null}),
            Error::WrongResult,
        ),
        (
            Method::GET,
            "file",
            json!({"result": {"content": "not base64"}}),
            Error::InvalidAnswer,
        ),
        (
            Method::GET,
            "file",
            json!({"result": {"content": too_large}}),
            Error::InvalidAnswer,
        ),
    ];

    for (number, (method, endpoint, answer, error)) in cases.into_iter().enumerate() {
        let path = format!("build-box/{endpoint}?path=a");

        let response = answer_call(&server, &mut host, method, &path, answer).await;

        let expected = (StatusCode::BAD_GATEWAY, error.to_string());
        assert_eq!(response, expected, "case {number}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn ignores_messages_that_answer_no_waiting_call() {
    let server = TestServer::start(LONG_SILENCE).await;
    let mut host = server.registered_host().await;
    let delete = start_request(server.request(Method::DELETE, "build-box/file?path=a"));
    assert_eq!(receive_call(&mut host).await["id"], 1);

    for ignored in [
        "not JSON",
        r#"{"id": "1"}"#,
        r#"{"id": 99}"#,
        r#"{"jsonrpc": "2.0", "id": 99, "result": null}"#,
    ] {
        host.send(Message::text(ignored)).await.unwrap();
    }
    // Would answer the call with 404 if it were read as text.
    let binary =
        r#"{"jsonrpc": "2.0", "id": 1, "error": {"code": 1, "message": "", "data": "notFound"}}"#;
    host.send(Message::binary(binary)).await.unwrap();
    send_result(&mut host, 1, &Value::Null).await;

    assert_eq!(
        status_and_text(delete).await,
        (StatusCode::NO_CONTENT, String::new())
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn fails_a_call_at_once_when_its_host_disconnects() {
    let server = TestServer::start(LONG_SILENCE).await;
    let mut host = server.registered_host().await;
    let read = start_request(server.request(Method::GET, "build-box/file?path=a"));
    receive_call(&mut host).await;

    host.close(None).await.unwrap();

    let reply = receive(&mut host).await;
    assert!(
        matches!(reply, Some(Ok(Message::Close(_)))),
        "got {reply:?}"
    );
    let (status, body) = status_and_text(read).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body, Error::HostDisconnected.to_string());
    assert!(body.contains("may still have happened"), "{body}");
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_504_to_a_call_that_a_responsive_host_answers_too_late() {
    let silence_limit = Duration::from_secs(1);
    let server = TestServer::start(silence_limit).await;
    let mut host = server.registered_host().await;
    let start = Instant::now();
    let path = "build-box/file?path=a";
    let delete = start_request(server.request(Method::DELETE, path));
    let id = id_of(&receive_call(&mut host).await);

    // The client answers pings only while it is being read.
    let (status, body) = tokio::select! {
        () = async { while host.next().await.is_some() {} } => {
            panic!("the server closed the connection of a host that answers pings");
        }
        response = status_and_text(delete) => response,
    };

    let elapsed = start.elapsed();
    assert!(
        (silence_limit..2 * silence_limit).contains(&elapsed),
        "took {elapsed:?}"
    );
    assert_eq!(status, StatusCode::GATEWAY_TIMEOUT);
    assert_eq!(body, Error::CallTimedOut.to_string());
    assert!(body.contains("may still have happened"), "{body}");

    send_result(&mut host, id, &Value::Null).await;
    let answer = json!({"result": null});
    let next = answer_call(&server, &mut host, Method::DELETE, path, answer).await;
    assert_eq!(next, (StatusCode::NO_CONTENT, String::new()));
}
