use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::error::Error;
use crate::test_server::{
    KEY, LONG_SILENCE, TestServer, assert_nothing_sent, id_of, receive_call, response, send_result,
    start_request, status_and_text,
};

#[tokio::test(flavor = "multi_thread")]
async fn turns_a_request_into_a_call_and_the_result_into_its_response() {
    let server = TestServer::start(LONG_SILENCE).await;
    let mut host = server.registered_host().await;
    let prompt = json!({"prompt": "/explain this:\n\"a\" 🦀"});
    let started = json!({"id": "0199-a"});
    let sessions = json!({"sessions": [
        {
            "id": "0199-b",
            "title": "List the files",
            "modifiedAt": "2026-12-26T10:00:00.000Z",
            "running": true,
        },
        {
            "id": "0199-a",
            "title": "/explain this:",
            "modifiedAt": "2026-12-25T09:30:00.000Z",
            "running": false,
        },
    ]});
    let transcript = json!({"running": true, "queued": ["Now run the tests"], "entries": [
        {
            "type": "user",
            "id": "e1",
            "timestamp": "2026-12-26T10:00:00.000Z",
            "text": "List the files",
        },
        {
            "type": "assistant",
            "id": "e2",
            "timestamp": "2026-12-26T10:00:01.000Z",
            "content": [
                {"type": "thinking", "text": "I need a listing."},
                {"type": "text", "text": "Listing them."},
                {
                    "type": "toolCall",
                    "id": "c1",
                    "name": "bash",
                    "arguments": {"command": "ls", "timeout": 1.5},
                },
            ],
        },
        {
            "type": "toolResult",
            "id": "e3",
            "timestamp": "2026-12-26T10:00:02.000Z",
            "toolCallId": "c1",
            "text": "main.rs\n",
            "isError": false,
        },
        {
            "type": "assistant",
            "id": "e4",
            "timestamp": "2026-12-26T10:00:03.000Z",
            "content": [],
            "error": "the model is overloaded",
        },
    ]});
    let requests = [
        (
            server
                .request(Method::POST, "build-box/sessions")
                .json(&prompt),
            json!({"type": "call", "jsonrpc": "2.0", "id": 1, "method": "startSession", "params": prompt}),
            StatusCode::CREATED,
            started,
        ),
        (
            server.request(Method::GET, "build-box/sessions"),
            json!({"type": "call", "jsonrpc": "2.0", "id": 2, "method": "listSessions"}),
            StatusCode::OK,
            sessions,
        ),
        (
            server.request(Method::GET, "build-box/sessions/0199-b"),
            json!({"type": "call", "jsonrpc": "2.0", "id": 3, "method": "readSession", "params": {"id": "0199-b"}}),
            StatusCode::OK,
            transcript,
        ),
    ];

    for (request, call, status, result) in requests {
        let pending = start_request(request);
        assert_eq!(receive_call(&mut host).await, call);
        send_result(&mut host, id_of(&call), &result).await;

        let response = response(pending).await;
        assert_eq!(response.status(), status, "{call}");
        assert_eq!(response.json::<Value>().await.unwrap(), result);
    }

    let request = server.request(Method::POST, "build-box/sessions/0199-b/prompt");
    let pending = start_request(request.json(&prompt));
    let params = json!({"id": "0199-b", "prompt": "/explain this:\n\"a\" 🦀"});
    assert_eq!(
        receive_call(&mut host).await,
        json!({"type": "call", "jsonrpc": "2.0", "id": 4, "method": "sendPrompt", "params": params})
    );
    send_result(&mut host, 4, &Value::Null).await;
    assert_eq!(
        status_and_text(pending).await,
        (StatusCode::NO_CONTENT, String::new())
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_400_to_broken_json_and_422_to_a_wrong_value_without_calling_the_host() {
    let server = TestServer::start(LONG_SILENCE).await;
    let mut host = server.registered_host().await;

    for (body, expected) in [
        ("[}", StatusCode::BAD_REQUEST),
        (r#"{"prompt": " "} x"#, StatusCode::BAD_REQUEST),
        (r#"["List the files"]"#, StatusCode::UNPROCESSABLE_ENTITY),
        (r#"{"prompt": " \n"}"#, StatusCode::UNPROCESSABLE_ENTITY),
        (
            r#"{"prompt": "a", "prompt": "b"}"#,
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
    ] {
        let request = server
            .request(Method::POST, "build-box/sessions")
            .header("Content-Type", "application/json")
            .body(body);

        let status = response(start_request(request)).await.status();

        assert_eq!(status, expected, "{body}");
    }
    assert_nothing_sent(&mut host).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn sends_a_prompt_of_1_mib_to_the_host_and_answers_413_to_a_larger_one() {
    let server = TestServer::start(LONG_SILENCE).await;
    let mut host = server.registered_host().await;
    let start = |prompt: &str| {
        let request = server.request(Method::POST, "build-box/sessions");
        start_request(request.json(&json!({"prompt": prompt})))
    };
    let mut prompt = "a".repeat(1_048_576);

    let accepted = start(&prompt);
    let call = receive_call(&mut host).await;
    assert!(
        call["params"]["prompt"] == prompt,
        "the host got another prompt"
    );
    send_result(&mut host, id_of(&call), &json!({"id": "0199-a"})).await;
    assert_eq!(response(accepted).await.status(), StatusCode::CREATED);

    prompt.push('a');
    let refused = status_and_text(start(&prompt)).await;
    let expected = (
        StatusCode::PAYLOAD_TOO_LARGE,
        Error::PromptTooLarge.to_string(),
    );
    assert_eq!(refused, expected);
    assert_nothing_sent(&mut host).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_401_to_a_session_request_with_an_api_key() {
    let server = TestServer::start(LONG_SILENCE).await;

    for (method, endpoint) in [
        (Method::POST, "sessions"),
        (Method::GET, "sessions"),
        (Method::GET, "sessions/0199-a"),
        (Method::POST, "sessions/0199-a/prompt"),
    ] {
        let url = format!("http://{}/api/hosts/build-box/{endpoint}", server.address);
        let request = reqwest::Client::new().request(method.clone(), url);
        let pending = start_request(request.bearer_auth(KEY));

        let status = response(pending).await.status();

        assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {endpoint}");
    }
}
