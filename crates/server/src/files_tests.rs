use std::fs;
use std::io::{BufRead, BufReader, Write};

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::error::Error;
use crate::test_dev_host::DevHost;
use crate::test_server::{
    KEY, LONG_SILENCE, TestServer, WAIT_LIMIT, assert_nothing_sent, id_of, receive_call, response,
    send_result, start_request, status_and_text, wait_until_registered,
};

/// Sends a request as written, and returns the status line of its response.
fn status_line_of(server: &TestServer, request: &str) -> String {
    let mut stream = std::net::TcpStream::connect(server.address).unwrap();
    stream.set_read_timeout(Some(WAIT_LIMIT)).unwrap();
    stream.set_write_timeout(Some(WAIT_LIMIT)).unwrap();
    stream.write_all(request.as_bytes()).unwrap();
    let mut status_line = String::new();
    BufReader::new(stream).read_line(&mut status_line).unwrap();
    status_line
}

#[tokio::test(flavor = "multi_thread")]
async fn turns_a_request_into_a_call_and_the_result_into_its_response() {
    let server = TestServer::start(LONG_SILENCE).await;
    let mut host = server.registered_host().await;
    let listing = json!({"entries": [
        {"name": "src", "type": "directory"},
        {"name": "main.rs", "type": "file"},
        {"name": "latest", "type": "symlink"},
        {"name": "pipe", "type": "other"},
    ]});
    let list = start_request(server.request(Method::GET, "build-box/directory?path=src"));
    assert_eq!(
        receive_call(&mut host).await,
        json!({"jsonrpc": "2.0", "id": 1, "method": "listDirectory", "params": {"path": "src"}})
    );
    send_result(&mut host, 1, &listing).await;
    let list = response(list).await;
    assert_eq!(list.status(), StatusCode::OK);
    assert_eq!(list.json::<Value>().await.unwrap(), listing);

    let operations = [
        (
            Method::POST,
            "directory?path=a/b&recursive=true",
            "createDirectory",
            json!({"path": "a/b", "recursive": true}),
        ),
        (
            Method::POST,
            "directory?path=a",
            "createDirectory",
            json!({"path": "a", "recursive": false}),
        ),
        (
            Method::DELETE,
            "directory?path=a%20b&recursive=true",
            "deleteDirectory",
            json!({"path": "a b", "recursive": true}),
        ),
        (
            Method::DELETE,
            "directory?path=a",
            "deleteDirectory",
            json!({"path": "a", "recursive": false}),
        ),
        (
            Method::DELETE,
            "file?path=/tmp/a",
            "deleteFile",
            json!({"path": "/tmp/a"}),
        ),
    ];

    for (id, (method, endpoint, call, params)) in (2..).zip(operations) {
        let path = format!("build-box/{endpoint}");
        let pending = start_request(server.request(method, &path));
        assert_eq!(
            receive_call(&mut host).await,
            json!({"jsonrpc": "2.0", "id": id, "method": call, "params": params})
        );
        send_result(&mut host, id, &Value::Null).await;

        assert_eq!(
            status_and_text(pending).await,
            (StatusCode::NO_CONTENT, String::new()),
            "{path}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn carries_a_files_bytes_to_and_from_the_host_as_base64() {
    let server = TestServer::start(LONG_SILENCE).await;
    let mut host = server.registered_host().await;
    let path = "build-box/file?path=a.bin";
    // 699,050 times these three bytes, and then the first two of them.
    let largest = [0xff, 0xfe, 0xfd].into_iter().cycle().take(2 * 1024 * 1024);
    let files = [
        (vec![0xfb, 0xf0, 0x00, 0xff], "+/AA/w==".to_owned()),
        (Vec::new(), String::new()),
        (largest.collect(), "//79".repeat(699_050) + "//4="),
    ];

    for (content, base64) in files {
        let size = content.len();

        let write = start_request(server.request(Method::PUT, path).body(content.clone()));
        let call = receive_call(&mut host).await;
        let id = id_of(&call);
        let params = json!({"path": "a.bin", "content": base64});
        let expected = json!({"jsonrpc": "2.0", "id": id, "method": "writeFile", "params": params});
        assert!(call == expected, "the call with {size} bytes differs");
        send_result(&mut host, id, &Value::Null).await;
        assert_eq!(response(write).await.status(), StatusCode::NO_CONTENT);

        let read = start_request(server.request(Method::GET, path));
        let call = receive_call(&mut host).await;
        let id = id_of(&call);
        let params = json!({"path": "a.bin"});
        assert_eq!(
            call,
            json!({"jsonrpc": "2.0", "id": id, "method": "readFile", "params": params})
        );
        send_result(&mut host, id, &json!({"content": base64})).await;
        let response = response(read).await;
        assert_eq!(response.status(), StatusCode::OK, "{size} bytes");
        assert_eq!(
            response.headers()["content-type"],
            "application/octet-stream"
        );
        assert!(
            response.bytes().await.unwrap() == content,
            "the {size} bytes differ"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn works_with_the_files_of_a_real_dev_host() {
    let server = TestServer::start(LONG_SILENCE).await;
    let host = DevHost::start(&server);
    server.wait_for(KEY, host.listed_as("online")).await;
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

#[tokio::test(flavor = "multi_thread")]
async fn reaches_only_the_hosts_of_the_keys_user() {
    let server = TestServer::start(LONG_SILENCE).await;
    server.add_user("someone else", "another-key").await;
    let mut host = server
        .connect_host("another-key", "build-box", "box-2")
        .await;
    wait_until_registered(&mut host).await;

    let path = "build-box/directory?path=a";
    let list = start_request(server.request(Method::GET, path));

    let (status, body) = status_and_text(list).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body, Error::HostNotConnected.to_string());
    assert!(!body.contains("may still have happened"), "{body}");
    assert_nothing_sent(&mut host).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_413_to_a_file_above_2_mib_without_calling_the_host() {
    let server = TestServer::start(LONG_SILENCE).await;
    let mut host = server.registered_host().await;

    let write = server.request(Method::PUT, "build-box/file?path=a");

    let response = status_and_text(start_request(write.body(vec![0; 2_097_153]))).await;

    let expected = (
        StatusCode::PAYLOAD_TOO_LARGE,
        Error::BodyTooLarge.to_string(),
    );
    assert_eq!(response, expected);

    // More than the socket buffers take in, so this client gets an answer only if the server
    // reads the whole body.
    let size = 50 * 1024 * 1024;
    let request = format!(
        "PUT /api/hosts/build-box/file?path=a HTTP/1.1\r\n\
         Host: localhost\r\n\
         Authorization: Bearer {KEY}\r\n\
         Content-Length: {size}\r\n\r\n\
         {}",
        "0".repeat(size)
    );

    let status_line = status_line_of(&server, &request);

    assert_eq!(status_line, "HTTP/1.1 413 Payload Too Large\r\n");
    assert_nothing_sent(&mut host).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_401_to_a_file_operation_without_a_key() {
    let server = TestServer::start(LONG_SILENCE).await;

    for (method, endpoint) in [
        (Method::GET, "directory"),
        (Method::POST, "directory"),
        (Method::DELETE, "directory"),
        (Method::GET, "file"),
        (Method::PUT, "file"),
        (Method::DELETE, "file"),
    ] {
        let address = server.address;
        let url = format!("http://{address}/api/hosts/build-box/{endpoint}?path=a");
        let request = reqwest::Client::new().request(method.clone(), url);

        let status = response(start_request(request)).await.status();

        assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {endpoint}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_401_before_it_reads_a_body_that_is_too_large() {
    let server = TestServer::start(LONG_SILENCE).await;
    // Announces a body and never sends it, so that only the key can decide the response.
    let request = "PUT /api/hosts/build-box/file?path=a HTTP/1.1\r\n\
                   Host: localhost\r\n\
                   Content-Length: 2097153\r\n\r\n";

    let status_line = status_line_of(&server, request);

    assert_eq!(status_line, "HTTP/1.1 401 Unauthorized\r\n");
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_400_to_an_upload_that_breaks_off_without_calling_the_host() {
    let server = TestServer::start(LONG_SILENCE).await;
    let mut host = server.registered_host().await;
    // `zz` isn't a chunk's size, so the body breaks off while the client is still connected.
    let request = format!(
        "PUT /api/hosts/build-box/file?path=a HTTP/1.1\r\n\
         Host: localhost\r\n\
         Authorization: Bearer {KEY}\r\n\
         Transfer-Encoding: chunked\r\n\r\n\
         4\r\nhalf\r\nzz\r\n"
    );

    let status_line = status_line_of(&server, &request);

    assert_eq!(status_line, "HTTP/1.1 400 Bad Request\r\n");
    assert_nothing_sent(&mut host).await;
}
