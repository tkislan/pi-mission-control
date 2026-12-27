use std::fs;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use super::harness::DevHost;
use crate::test_server::{LONG_SILENCE, TestServer, response, start_request, status_and_text};

#[tokio::test(flavor = "multi_thread")]
async fn works_with_the_files_of_a_real_dev_host() {
    let server = TestServer::start(LONG_SILENCE).await;
    let host = DevHost::start(&server);
    server
        .wait_for(&server.token, host.listed_as("online"))
        .await;
    let content = vec![0xff; 2 * 1024 * 1024];
    let file = "file?path=a/b/c.bin";
    let send = |method, endpoint: &str, body: &[u8]| {
        let request = server.request(method, &format!("build-box/{endpoint}"));
        start_request(request.body(body.to_vec()))
    };
    let done = (StatusCode::NO_CONTENT, String::new());

    let create = send(Method::POST, "directory?path=a/b&recursive=true", &[]);
    assert_eq!(status_and_text(create).await, done);
    let write = send(Method::PUT, file, &content);
    assert_eq!(status_and_text(write).await, done);
    let written = fs::read(host.checkout().join("a/b/c.bin")).unwrap();
    assert!(
        written == content,
        "the {} bytes on the disk differ",
        written.len()
    );

    let read = response(send(Method::GET, file, &[])).await;
    assert_eq!(read.status(), StatusCode::OK);
    let returned = read.bytes().await.unwrap();
    assert!(
        returned == content,
        "the {} returned bytes differ",
        returned.len()
    );
    let list = send(Method::GET, "directory?path=a/b", &[]);
    let (status, list) = status_and_text(list).await;
    assert_eq!(status, StatusCode::OK, "{list}");
    assert_eq!(
        serde_json::from_str::<Value>(&list).unwrap(),
        json!({"entries": [{"name": "c.bin", "type": "file"}]})
    );

    let delete = send(Method::DELETE, file, &[]);
    assert_eq!(status_and_text(delete).await, done);
    let read = response(send(Method::GET, file, &[])).await;
    assert_eq!(read.status(), StatusCode::NOT_FOUND);
    let delete = send(Method::DELETE, "directory?path=a&recursive=true", &[]);
    assert_eq!(status_and_text(delete).await, done);
    assert!(
        !host.checkout().join("a").exists(),
        "the directory is still there"
    );
}
