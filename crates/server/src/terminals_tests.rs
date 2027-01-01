use serde_json::{Value, json};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;

use crate::test_server::{
    HostSocket, LONG_SILENCE, TestServer, assert_nothing_sent, receive, receive_call, send_json,
};

async fn notify(host: &mut HostSocket, method: &str, params: Value) {
    let notification = json!({"jsonrpc": "2.0", "method": method, "params": params});
    send_json(host, &notification).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn relays_between_a_browser_and_its_terminal_until_that_ends() {
    let server = TestServer::start(LONG_SILENCE).await;
    let mut host = server.registered_host().await;
    let mut browser = server.open_terminal("build-box", "a").await;

    let size = json!({"columns": 80, "rows": 24});
    let size_of_a = json!({"id": "a", "columns": 80, "rows": 24});
    for (input, method, params) in [
        (json!({"open": size}), "openTerminal", &size_of_a),
        (json!({"attach": size}), "attachTerminal", &size_of_a),
        (json!({"resize": size}), "resizeTerminal", &size_of_a),
        (
            json!({"write": "ls\r"}),
            "writeTerminal",
            &json!({"id": "a", "data": "ls\r"}),
        ),
    ] {
        send_json(&mut browser, &input).await;

        let expected =
            json!({"type": "notification", "jsonrpc": "2.0", "method": method, "params": params});
        assert_eq!(receive_call(&mut host).await, expected);
    }

    for id in ["b", "a"] {
        let output = json!({"id": id, "data": format!("output of {id}")});
        notify(&mut host, "terminalOutput", output).await;
        notify(&mut host, "terminalEnded", json!({"id": id})).await;
    }

    let output = receive(&mut browser).await;
    assert!(
        matches!(&output, Some(Ok(Message::Text(text))) if *text == "output of a"),
        "got {output:?}"
    );
    let end = receive(&mut browser).await;
    assert!(
        matches!(&end, Some(Ok(Message::Close(Some(close)))) if close.code == CloseCode::Normal),
        "got {end:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_lost_host_has_no_terminals_and_its_browsers_dont_see_them_end() {
    let server = TestServer::start(LONG_SILENCE).await;
    let mut host = server.registered_host().await;
    let listed = |state: &str, terminals: Value| {
        json!([{
            "name": "build-box",
            "hostname": "box-1",
            "state": state,
            "gitStatus": null,
            "terminals": terminals,
        }])
    };
    for ids in [json!(["a", "b"]), json!(["b"])] {
        notify(&mut host, "terminals", json!({"ids": ids})).await;
        assert_nothing_sent(&mut host).await;
        assert_eq!(server.hosts(&server.token).await, listed("online", ids));
    }
    let mut browser = server.open_terminal("build-box", "b").await;

    host.close(None).await.unwrap();

    let end = receive(&mut browser).await;
    assert!(matches!(end, None | Some(Err(_))), "got {end:?}");
    server
        .wait_for(&server.token, listed("offline", json!([])))
        .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn disconnects_a_browser_that_falls_behind_instead_of_skipping_output() {
    let server = TestServer::start(LONG_SILENCE).await;
    let mut host = server.registered_host().await;
    let mut browser = server.open_terminal("build-box", "a").await;

    // 32 MiB. The server keeps half of it, and the rest is more than the socket buffers take in.
    let output = json!({"id": "a", "data": "x".repeat(64 * 1024)});
    for _ in 0..512 {
        notify(&mut host, "terminalOutput", output.clone()).await;
    }
    assert_nothing_sent(&mut host).await;

    while let Some(Ok(message)) = receive(&mut browser).await {
        assert!(matches!(message, Message::Text(_)), "got {message:?}");
    }
}
