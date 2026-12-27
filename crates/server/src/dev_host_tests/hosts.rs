use super::harness::DevHost;
use crate::test_server::{LONG_SILENCE, TestServer};

#[tokio::test(flavor = "multi_thread")]
async fn lists_a_real_dev_host_with_its_git_status() {
    let server = TestServer::start(LONG_SILENCE).await;
    let host = DevHost::start(&server);
    let offline = host.listed_as("offline");
    server
        .wait_for(&server.token, host.listed_as("online"))
        .await;

    drop(host);

    server.wait_for(&server.token, offline).await;
}
