use std::fs;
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

#[tokio::test(flavor = "multi_thread")]
async fn sends_prompts_to_a_working_and_to_an_ended_session_of_a_real_dev_host() {
    let server = TestServer::start(LONG_SILENCE).await;
    let host = DevHost::start(&server);
    server
        .wait_for(&server.token, host.listed_as("online"))
        .await;
    let first = "run until [ -e go ] || [ $SECONDS -ge 10 ]; do sleep 0.01; done";

    let id = start(&server, first).await;
    send(&server, &id, "second").await;
    let transcript = get(&server, &format!("sessions/{id}")).await;
    assert_eq!(transcript["queued"], json!(["second"]));

    fs::write(host.checkout().join("go"), "").unwrap();
    let mut expected = vec![
        first,
        "assistant",
        "toolResult",
        "assistant",
        "second",
        "assistant",
    ];
    assert_eq!(outline(&read_to_end(&server, &id).await), expected);

    send(&server, &id, "third").await;
    expected.extend(["third", "assistant"]);
    assert_eq!(outline(&read_to_end(&server, &id).await), expected);
}

async fn run_to_end(server: &TestServer, prompt: &str) -> (String, Value) {
    let id = start(server, prompt).await;
    let entries = read_to_end(server, &id).await;
    (id, entries)
}

async fn start(server: &TestServer, prompt: &str) -> String {
    let request = server.request(Method::POST, "build-box/sessions");
    let request = request.json(&json!({"prompt": prompt}));
    let (status, started) = status_and_text(start_request(request)).await;
    assert_eq!(status, StatusCode::CREATED, "{started}");
    let started: Value = serde_json::from_str(&started).unwrap();
    started["id"].as_str().unwrap().to_owned()
}

async fn send(server: &TestServer, id: &str, prompt: &str) {
    let request = server.request(Method::POST, &format!("build-box/sessions/{id}/prompt"));
    let request = request.json(&json!({"prompt": prompt}));
    let (status, body) = status_and_text(start_request(request)).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
}

async fn read_to_end(server: &TestServer, id: &str) -> Value {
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
    transcript["entries"].take()
}

fn outline(entries: &Value) -> Vec<&str> {
    let entries = entries.as_array().unwrap().iter();
    entries
        .map(|entry| match entry["type"].as_str().unwrap() {
            "user" => entry["text"].as_str().unwrap(),
            other => entry["error"].as_str().unwrap_or(other),
        })
        .collect()
}

async fn get(server: &TestServer, endpoint: &str) -> Value {
    let request = server.request(Method::GET, &format!("build-box/{endpoint}"));
    let (status, body) = status_and_text(start_request(request)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    serde_json::from_str(&body).unwrap()
}
