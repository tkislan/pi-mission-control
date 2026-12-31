use std::time::{Duration, Instant};

use futures_util::{SinkExt, StreamExt};
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::tungstenite::{self, Message};

use crate::test_server::{
    HostSocket, KEY, LONG_SILENCE, Pending, TestServer, assert_nothing_sent, receive, response,
    send_json, start_request, wait_until_registered,
};

fn build_box(hostname: &str, state: &str) -> Value {
    json!([{"name": "build-box", "hostname": hostname, "state": state, "gitStatus": null, "terminals": []}])
}

fn build_box_with(hostname: &str, state: &str, git_status: &Value) -> Value {
    let mut hosts = build_box(hostname, state);
    hosts[0]["gitStatus"] = git_status.clone();
    hosts
}

fn on_main() -> Value {
    json!({"head": "branch", "branch": "main", "commit": "1111"})
}

async fn report(socket: &mut HostSocket, git_status: &Value) {
    let message = json!({
        "jsonrpc": "2.0",
        "method": "gitStatus",
        "params": {"status": git_status},
    });
    send_json(socket, &message).await;
    assert_nothing_sent(socket).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn lists_a_host_as_offline_once_it_closes_its_connection() {
    let server = TestServer::start(LONG_SILENCE).await;
    let _laptop = server.connect_host(KEY, "laptop", "box-2").await;
    let mut build_box = server.connect_host(KEY, "build-box", "box-1").await;
    wait_until_registered(&mut build_box).await;
    report(&mut build_box, &on_main()).await;
    let expected = |build_box_state| {
        json!([
            {
                "name": "build-box",
                "hostname": "box-1",
                "state": build_box_state,
                "gitStatus": on_main(),
                "terminals": [],
            },
            {"name": "laptop", "hostname": "box-2", "state": "online", "gitStatus": null, "terminals": []},
        ])
    };
    server.wait_for(&server.token, expected("online")).await;

    build_box.close(None).await.unwrap();

    server.wait_for(&server.token, expected("offline")).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn lists_the_last_git_status_that_a_host_sent() {
    let server = TestServer::start(LONG_SILENCE).await;
    let detached = json!({"head": "detached", "commit": "2222"});
    let mut host = server.connect_host(KEY, "build-box", "box-1").await;
    wait_until_registered(&mut host).await;
    report(&mut host, &on_main()).await;
    let listed = build_box_with("box-1", "online", &on_main());
    assert_eq!(server.hosts(&server.token).await, listed);

    let register_again = json!({
        "jsonrpc": "2.0",
        "method": "register",
        "params": {"name": "build-box", "hostname": "box-9"},
    })
    .to_string();
    let unknown = r#"{"jsonrpc": "2.0", "method": "unknown"}"#;
    for ignored in ["not JSON", unknown, &register_again] {
        host.send(Message::text(ignored)).await.unwrap();
    }
    assert_nothing_sent(&mut host).await;
    assert_eq!(server.hosts(&server.token).await, listed);

    report(&mut host, &detached).await;
    let listed = build_box_with("box-1", "online", &detached);
    assert_eq!(server.hosts(&server.token).await, listed);

    host.close(None).await.unwrap();
    let listed = build_box_with("box-1", "offline", &detached);
    server.wait_for(&server.token, listed).await;

    let mut host = server.connect_host(KEY, "build-box", "box-1").await;
    wait_until_registered(&mut host).await;
    let listed = build_box_with("box-1", "online", &detached);
    assert_eq!(server.hosts(&server.token).await, listed);

    report(&mut host, &Value::Null).await;
    assert_eq!(
        server.hosts(&server.token).await,
        build_box("box-1", "online")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn does_not_confirm_a_registration_that_it_cannot_save() {
    let server = TestServer::start(LONG_SILENCE).await;

    // Postgres refuses a NUL byte in text.
    let mut host = server.connect_host(KEY, "build-box", "box\0").await;

    let reply = receive(&mut host).await;
    assert!(matches!(reply, None | Some(Err(_))), "got {reply:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn connects_a_host_only_with_an_api_key_and_lists_hosts_only_with_a_token() {
    let server = TestServer::start(LONG_SILENCE).await;

    let list = server.get_hosts(KEY).await;
    assert_eq!(list.status(), StatusCode::UNAUTHORIZED);
    for key in [None, Some("unknown-key")] {
        let Err(tungstenite::Error::Http(handshake)) = server.open_socket(key).await else {
            panic!("the handshake with key {key:?} wasn't refused");
        };
        assert_eq!(handshake.status().as_u16(), 401, "key {key:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn refuses_a_second_host_with_a_connected_name() {
    let server = TestServer::start(LONG_SILENCE).await;
    let mut first = server.connect_host(KEY, "build-box", "box-1").await;
    wait_until_registered(&mut first).await;
    report(&mut first, &on_main()).await;

    let mut second = server.connect_host(KEY, "build-box", "box-2").await;

    let Some(Ok(Message::Close(Some(close)))) = receive(&mut second).await else {
        panic!("the second host wasn't refused");
    };
    assert_eq!(close.code, CloseCode::Policy);
    assert_eq!(close.reason, "a host with this name is already connected");
    let listed = build_box_with("box-1", "online", &on_main());
    assert_eq!(server.hosts(&server.token).await, listed);

    first.close(None).await.unwrap();
    let listed = build_box_with("box-1", "offline", &on_main());
    server.wait_for(&server.token, listed).await;
    let _second = server.connect_host(KEY, "build-box", "box-2").await;
    let listed = build_box_with("box-2", "online", &on_main());
    server.wait_for(&server.token, listed).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn accepts_only_host_names_that_need_no_encoding_in_a_url() {
    let server = TestServer::start(LONG_SILENCE).await;

    let mut host = server.connect_host(KEY, "build_box-2", "box-1").await;
    wait_until_registered(&mut host).await;

    for name in [
        "",
        "Build-box",
        "build box",
        "build/box",
        "build.box",
        "böx",
        "build-box\n",
    ] {
        let mut host = server.connect_host(KEY, name, "box-1").await;
        let reply = receive(&mut host).await;
        let Some(Ok(Message::Close(Some(close)))) = reply else {
            panic!("the name {name:?} wasn't refused, got {reply:?}");
        };
        assert_eq!(close.code, CloseCode::Policy, "name {name:?}");
        assert_eq!(
            close.reason, "expected a valid register message with a name of only a-z, 0-9, - and _",
            "name {name:?}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn lists_a_host_as_offline_once_it_stops_answering_pings() {
    let silence_limit = Duration::from_secs(1);
    let server = TestServer::start(silence_limit).await;
    let mut host = server.connect_host(KEY, "build-box", "box-1").await;
    server
        .wait_for(&server.token, build_box("box-1", "online"))
        .await;

    // The client answers pings only while it is being read.
    tokio::select! {
        () = async { while host.next().await.is_some() {} } => {
            panic!("the server closed the connection of a host that answers pings");
        }
        () = async {
            tokio::time::sleep(2 * silence_limit).await;
            assert_eq!(server.hosts(&server.token).await, build_box("box-1", "online"));
        } => {}
    }

    let stopped = Instant::now();
    server
        .wait_for(&server.token, build_box("box-1", "offline"))
        .await;
    assert!(
        stopped.elapsed() < 2 * silence_limit,
        "took {:?}",
        stopped.elapsed()
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn keeps_the_hosts_of_two_users_apart() {
    let server = TestServer::start(LONG_SILENCE).await;
    let other_token = server.add_user("another", "another-key").await;

    let mut first = server.connect_host(KEY, "build-box", "box-1").await;
    let _second = server
        .connect_host("another-key", "build-box", "box-2")
        .await;
    server
        .wait_for(&server.token, build_box("box-1", "online"))
        .await;
    server
        .wait_for(&other_token, build_box("box-2", "online"))
        .await;
    wait_until_registered(&mut first).await;
    report(&mut first, &on_main()).await;

    first.close(None).await.unwrap();
    let listed = build_box_with("box-1", "offline", &on_main());
    server.wait_for(&server.token, listed).await;
    assert_eq!(
        server.hosts(&other_token).await,
        build_box("box-2", "online")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn lists_a_silent_host_as_offline_while_calls_to_it_keep_coming() {
    let silence_limit = Duration::from_secs(1);
    let server = TestServer::start(silence_limit).await;
    let _host = server.registered_host().await;

    let start = Instant::now();
    while server.hosts(&server.token).await != build_box("box-1", "offline") {
        assert!(
            start.elapsed() < 2 * silence_limit,
            "the host is still online after {:?}",
            start.elapsed()
        );
        start_request(server.request(Method::DELETE, "build-box/file?path=a"));
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn lists_a_host_as_offline_once_it_stops_reading_uploads() {
    let silence_limit = Duration::from_secs(1);
    let server = TestServer::start(silence_limit).await;
    let _host = server.registered_host().await;

    let start = Instant::now();
    // Over 20 MiB of calls together, which is more than the socket buffers take in.
    let writes: Vec<Pending> = (0..8)
        .map(|_| {
            let write = server.request(Method::PUT, "build-box/file?path=a");
            start_request(write.body(vec![0; 2 * 1024 * 1024]))
        })
        .collect();
    server
        .wait_for(&server.token, build_box("box-1", "offline"))
        .await;

    let elapsed = start.elapsed();
    assert!(elapsed < 2 * silence_limit, "took {elapsed:?}");
    for write in writes {
        response(write).await;
    }
}
