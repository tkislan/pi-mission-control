use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::test_server::{
    HostSocket, KEY, LONG_SILENCE, TestServer, assert_nothing_sent, id_of, receive_call, response,
    send_result, start_request, status_and_text,
};

async fn answer_expected_call(host: &mut HostSocket, method: &str, params: &Value, result: &Value) {
    println!("{method}");
    let call = receive_call(host).await;
    let id = id_of(&call);
    assert_eq!(
        call,
        json!({"type": "call", "jsonrpc": "2.0", "id": id, "method": method, "params": params})
    );
    send_result(host, id, result).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn turns_a_request_into_a_call_and_the_result_into_its_response() {
    let server = TestServer::start(LONG_SILENCE).await;
    let mut host = server.registered_host().await;
    let get = |endpoint: &str| server.request(Method::GET, &format!("build-box/git/{endpoint}"));
    let post = |endpoint: &str, body: &Value| {
        let path = format!("build-box/git/{endpoint}");
        server.request(Method::POST, &path).json(body)
    };
    let directory = json!({"directory": "."});
    let paths = json!({"directory": ".", "paths": ["a b.rs", "src/main.rs"]});
    let commit = json!({"directory": ".", "message": "Fix the \"parser\"\n\nIt was slow 🦀"});
    let checkout = json!({"directory": ".", "branch": "topic"});
    let merge = json!({"directory": ".", "branch": "topic", "filesInTheWay": "merge"});
    let entry = json!({"directory": "a b", "id": "3f2a"});

    let answered_with_json = [
        (
            get("changes?directory=a%20b"),
            "gitListChanges",
            json!({"directory": "a b"}),
            json!({
                "root": "/code/a b/",
                "staged": [{"path": "new.rs", "change": "added"}],
                "unstaged": [
                    {"path": "new.rs", "change": "modified"},
                    {"path": "old.rs", "change": "deleted"},
                ],
                "conflicted": ["main.rs"],
            }),
        ),
        (
            get("branches?directory=."),
            "gitListBranches",
            directory.clone(),
            json!({"current": "main", "local": ["topic", "main"], "remote": ["feature/a"]}),
        ),
        (
            post("checkout", &checkout),
            "gitCheckout",
            checkout,
            json!({"outcome": "blocked", "inTheWay": ["main.rs", "build/"]}),
        ),
        (
            post("checkout", &merge),
            "gitCheckout",
            merge,
            json!({"outcome": "switched", "mergeError": "CONFLICT in main.rs"}),
        ),
        (
            get("stash?directory=."),
            "gitListStash",
            directory.clone(),
            json!({"entries": [{"id": "3f2a", "description": "On main: In the way of topic"}]}),
        ),
    ];
    for (request, method, params, result) in answered_with_json {
        let pending = start_request(request);
        answer_expected_call(&mut host, method, &params, &result).await;

        let response = response(pending).await;
        assert_eq!(response.status(), StatusCode::OK, "{method}");
        assert_eq!(response.json::<Value>().await.unwrap(), result);
    }

    let answered_without_content = [
        (post("stage", &paths), "gitStage", &paths),
        (post("unstage", &paths), "gitUnstage", &paths),
        (post("reject", &paths), "gitReject", &paths),
        (post("commit", &commit), "gitCommit", &commit),
        (post("pull", &directory), "gitPull", &directory),
        (post("push", &directory), "gitPush", &directory),
        (post("sync", &directory), "gitSync", &directory),
        (
            server.request(
                Method::DELETE,
                "build-box/git/stash?directory=a%20b&id=3f2a",
            ),
            "gitDropStash",
            &entry,
        ),
        (post("stash/restore", &entry), "gitRestoreStash", &entry),
    ];
    for (request, method, params) in answered_without_content {
        let pending = start_request(request);
        answer_expected_call(&mut host, method, params, &Value::Null).await;

        assert_eq!(
            status_and_text(pending).await,
            (StatusCode::NO_CONTENT, String::new()),
            "{method}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_422_to_empty_paths_without_calling_the_host() {
    let server = TestServer::start(LONG_SILENCE).await;
    let mut host = server.registered_host().await;

    for endpoint in ["stage", "unstage", "reject"] {
        println!("{endpoint}");
        let request = server
            .request(Method::POST, &format!("build-box/git/{endpoint}"))
            .json(&json!({"directory": ".", "paths": []}));

        let status = response(start_request(request)).await.status();

        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{endpoint}");
    }
    assert_nothing_sent(&mut host).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_422_to_an_object_as_files_in_the_way_without_calling_the_host() {
    let server = TestServer::start(LONG_SILENCE).await;
    let mut host = server.registered_host().await;
    let request = server
        .request(Method::POST, "build-box/git/checkout")
        .json(&json!({"directory": ".", "branch": "topic", "filesInTheWay": {"discard": null}}));

    let status = response(start_request(request)).await.status();

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_nothing_sent(&mut host).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn answers_401_to_a_git_request_with_an_api_key() {
    let server = TestServer::start(LONG_SILENCE).await;

    for (method, endpoint) in [
        (Method::GET, "changes"),
        (Method::GET, "branches"),
        (Method::POST, "stage"),
        (Method::POST, "unstage"),
        (Method::POST, "reject"),
        (Method::POST, "commit"),
        (Method::POST, "pull"),
        (Method::POST, "push"),
        (Method::POST, "sync"),
        (Method::POST, "checkout"),
        (Method::GET, "stash"),
        (Method::DELETE, "stash"),
        (Method::POST, "stash/restore"),
    ] {
        let address = server.address;
        let url = format!("http://{address}/api/hosts/build-box/git/{endpoint}");
        let request = reqwest::Client::new().request(method.clone(), url);
        let pending = start_request(request.bearer_auth(KEY));

        let status = response(pending).await.status();

        assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {endpoint}");
    }
}
