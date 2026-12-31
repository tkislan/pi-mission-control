use futures_util::StreamExt;
use serde_json::json;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;

use super::harness::DevHost;
use crate::test_server::{HostSocket, LONG_SILENCE, TestServer, WAIT_LIMIT, receive, send_json};

#[tokio::test(flavor = "multi_thread")]
async fn shows_a_terminal_of_a_real_dev_host_again_until_its_shell_ends() {
    let server = TestServer::start(LONG_SILENCE).await;
    let host = DevHost::start(&server);
    server
        .wait_for(&server.token, host.listed_as("online"))
        .await;
    let size = json!({"columns": 80, "rows": 24});

    let mut first = server.open_terminal("build-box", "1").await;
    send_json(&mut first, &json!({"open": size})).await;
    send_json(&mut first, &json!({"write": "echo re''membered\n"})).await;
    read_until(&mut first, "remembered").await;
    drop(first);
    let mut second = server.open_terminal("build-box", "1").await;
    send_json(&mut second, &json!({"attach": size})).await;
    read_until(&mut second, "remembered").await;
    send_json(&mut second, &json!({"write": "exit\n"})).await;

    let end = loop {
        match receive(&mut second).await {
            Some(Ok(Message::Text(_))) => {}
            end => break end,
        }
    };
    assert!(
        matches!(&end, Some(Ok(Message::Close(Some(close)))) if close.code == CloseCode::Normal),
        "got {end:?}"
    );
}

async fn read_until(terminal: &mut HostSocket, expected: &str) {
    let mut output = String::new();
    while !output.contains(expected) {
        let message = timeout(WAIT_LIMIT, terminal.next()).await;
        let message = message.unwrap_or_else(|_| panic!("no {expected} in {output:?}"));
        output += message.unwrap().unwrap().to_text().unwrap();
    }
}
