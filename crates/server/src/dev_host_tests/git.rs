use std::fs;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use super::harness::DevHost;
use crate::test_server::{LONG_SILENCE, TestServer, start_request, status_and_text};

#[tokio::test(flavor = "multi_thread")]
async fn commits_a_file_in_the_checkout_of_a_real_dev_host() {
    let server = TestServer::start(LONG_SILENCE).await;
    let host = DevHost::start(&server);
    server
        .wait_for(&server.token, host.listed_as("online"))
        .await;
    let checkout = host.checkout().canonicalize().unwrap();
    let root = format!("{}/", checkout.display());
    let post = |action: &str, body: &Value| {
        let request = server.request(Method::POST, &format!("build-box/git/{action}"));
        start_request(request.json(body))
    };
    let paths = json!({"directory": ".", "paths": ["a.txt"]});
    let message = json!({"directory": ".", "message": "Add a file"});
    let done = (StatusCode::NO_CONTENT, String::new());

    fs::write(checkout.join("a.txt"), "a").unwrap();
    let added = json!([{"path": "a.txt", "change": "added"}]);
    assert_eq!(
        get(&server, "changes").await,
        json!({"root": root, "staged": [], "unstaged": added, "conflicted": []})
    );
    assert_eq!(
        get(&server, "branches").await,
        json!({"current": "main", "local": ["main"], "remote": []})
    );

    assert_eq!(status_and_text(post("stage", &paths)).await, done);
    assert_eq!(status_and_text(post("commit", &message)).await, done);
    assert_eq!(
        get(&server, "changes").await,
        json!({"root": root, "staged": [], "unstaged": [], "conflicted": []})
    );

    let (status, refusal) = status_and_text(post("commit", &message)).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{refusal}");
    assert!(refusal.contains("nothing to commit"), "{refusal}");
}

async fn get(server: &TestServer, list: &str) -> Value {
    let path = format!("build-box/git/{list}?directory=.");
    let request = server.request(Method::GET, &path);
    let (status, body) = status_and_text(start_request(request)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    serde_json::from_str(&body).unwrap()
}
