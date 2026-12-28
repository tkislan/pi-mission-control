use std::time::{Duration, Instant};

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use super::harness::DevHost;
use crate::test_server::{LONG_SILENCE, TestServer, WAIT_LIMIT, start_request, status_and_text};

#[tokio::test(flavor = "multi_thread")]
async fn starts_reads_and_lists_sessions_of_a_real_dev_host() {
    let server = TestServer::start(LONG_SILENCE).await;
    let host = DevHost::start(&server);
    server
        .wait_for(&server.token, host.listed_as("online"))
        .await;

    let (id, entries) = run_to_end(&server, "run pwd").await;
    let output = format!("{}\n", host.checkout().display());
    assert_eq!(
        entries,
        json!([
            {"type": "user", "text": "run pwd"},
            {"type": "assistant", "content": [
                {"type": "thinking", "text": "Thinking"},
                {"type": "text", "text": "Running"},
                {
                    "type": "toolCall",
                    "id": "call-1",
                    "name": "bash",
                    "arguments": {"command": "pwd"},
                },
            ]},
            {"type": "toolResult", "toolCallId": "call-1", "text": output, "isError": false},
            {"type": "assistant", "content": [{"type": "text", "text": "Done"}]},
        ])
    );

    let mut list = get(&server, "sessions").await;
    let session = list["sessions"][0].as_object_mut().unwrap();
    session.remove("modifiedAt").unwrap();
    assert_eq!(
        list,
        json!({"sessions": [{"id": id, "title": "run pwd", "running": false}]})
    );

    let (_, entries) = run_to_end(&server, "fail").await;
    assert_eq!(entries[1]["error"], "The model is broken");
}

async fn run_to_end(server: &TestServer, prompt: &str) -> (String, Value) {
    let request = server.request(Method::POST, "build-box/sessions");
    let request = request.json(&json!({"prompt": prompt}));
    let (status, started) = status_and_text(start_request(request)).await;
    assert_eq!(status, StatusCode::CREATED, "{started}");
    let started: Value = serde_json::from_str(&started).unwrap();
    let id = started["id"].as_str().unwrap();

    let endpoint = format!("sessions/{id}");
    let start = Instant::now();
    let mut transcript = get(server, &endpoint).await;
    while transcript["running"] == true {
        assert!(start.elapsed() < WAIT_LIMIT, "still running: {transcript}");
        tokio::time::sleep(Duration::from_millis(20)).await;
        transcript = get(server, &endpoint).await;
    }
    for entry in transcript["entries"].as_array_mut().unwrap() {
        let entry = entry.as_object_mut().unwrap();
        entry.remove("id").unwrap();
        entry.remove("timestamp").unwrap();
    }
    (id.to_owned(), transcript["entries"].take())
}

async fn get(server: &TestServer, endpoint: &str) -> Value {
    let request = server.request(Method::GET, &format!("build-box/{endpoint}"));
    let (status, body) = status_and_text(start_request(request)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    serde_json::from_str(&body).unwrap()
}
