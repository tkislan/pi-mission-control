use std::net::Ipv4Addr;
use std::path::Path;
use std::sync::Arc;

use axum::Router;
use axum::http::StatusCode;
use axum::routing::get;
use futures_util::StreamExt;
use serde_json::{Value, json};
use thirtyfour::prelude::*;
use thirtyfour::testing::{BrowserTestError, run_browser_test};
use tokio::sync::Barrier;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message;
use tower_http::services::{ServeDir, ServeFile};

use crate::test_server::{
    HostSocket, KEY, LONG_SILENCE, PASSWORD, TestServer, USERNAME, WAIT_LIMIT, id_of, send_result,
    wait_until_registered,
};

async fn serve_web_ui(extend: impl FnOnce(Router) -> Router) -> (TestServer, String) {
    let directory =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/dx/ui/debug/web/public");
    let index = directory.join("index.html");
    assert!(
        index.exists(),
        "the web UI isn't built, AGENTS.md has the command"
    );
    let web_ui = ServeDir::new(directory).fallback(ServeFile::new(index));
    // Without a fallback of its own, a nested router uses the outer one.
    let unknown_api_paths = Router::new().fallback(async || StatusCode::NOT_FOUND);

    // The browser is in a container, so it can't reach a server on 127.0.0.1.
    let server = TestServer::start_with(Ipv4Addr::UNSPECIFIED, LONG_SILENCE, |router| {
        extend(router)
            .nest("/api", unknown_api_paths)
            .fallback_service(web_ui)
    })
    .await;
    let origin = format!("http://host.docker.internal:{}", server.address.port());
    (server, origin)
}

async fn open_browser(origin: &str) -> WebDriverResult<WebDriver> {
    let mut capabilities = DesiredCapabilities::chrome();
    capabilities.set_headless()?;
    // Without HTTPS, Chromium would drop the `Secure` cookie and send no `Sec-Fetch-Site`.
    capabilities.add_arg(&format!(
        "--unsafely-treat-insecure-origin-as-secure={origin}"
    ))?;
    WebDriver::new("http://127.0.0.1:4444", capabilities).await
}

async fn find(driver: &WebDriver, id: &str) -> WebDriverResult<WebElement> {
    driver.query(By::Testid(id)).single().await
}

async fn path(driver: &WebDriver) -> WebDriverResult<String> {
    Ok(driver.current_url().await?.path().to_owned())
}

async fn sign_in(driver: &WebDriver, password: &str) -> WebDriverResult<()> {
    let username_field = find(driver, "login-username").await?;
    username_field.send_keys(USERNAME).await?;
    let password_field = find(driver, "login-password").await?;
    password_field.send_keys(password).await?;
    find(driver, "login-button").await?.click().await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_user_signs_in_and_stays_signed_in_after_a_reload() -> Result<(), BrowserTestError> {
    let (_server, origin) = &serve_web_ui(|router| router).await;

    run_browser_test(open_browser(origin), |driver| async move {
        driver.goto(origin).await?;
        find(&driver, "login-form").await?;
        assert_eq!(path(&driver).await?, "/login");

        sign_in(&driver, PASSWORD).await?;
        let username = find(&driver, "home-username").await?;
        assert_eq!(username.text().await?, "someone");
        assert_eq!(path(&driver).await?, "/");
        let history = driver.execute("return history.length;", vec![]).await?;
        // The browser's start page and the web UI.
        assert_eq!(
            history.convert::<u32>()?,
            2,
            "a redirect added a history entry"
        );

        driver.refresh().await?;
        let username = find(&driver, "home-username").await?;
        assert_eq!(username.text().await?, "someone");
        assert_eq!(path(&driver).await?, "/");

        for opened in ["/login", "/not/a/page"] {
            driver.goto(format!("{origin}{opened}")).await?;
            find(&driver, "home-page").await?;
            assert_eq!(path(&driver).await?, "/", "after opening {opened}");
        }
        Ok(())
    })
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_wrong_password_shows_a_message_and_clears_only_the_password()
-> Result<(), BrowserTestError> {
    let (_server, origin) = &serve_web_ui(|router| router).await;

    run_browser_test(open_browser(origin), |driver| async move {
        driver.goto(origin).await?;
        let password_field = find(&driver, "login-password").await?;
        let input_type = password_field.attr("type").await?;
        assert_eq!(input_type.as_deref(), Some("password"));
        let error = driver.query(By::Testid("login-error")).nowait();
        assert!(!error.exists().await?, "an error before the sign-in");

        // The `ä` makes the server answer 422 instead of 401.
        sign_in(&driver, "a wrong pässword").await?;

        let message = find(&driver, "login-error").await?;
        assert_eq!(message.text().await?, "Wrong username or password.");
        let username_field = find(&driver, "login-username").await?;
        assert_eq!(username_field.value().await?.as_deref(), Some("someone"));
        assert_eq!(password_field.value().await?.as_deref(), Some(""));
        let url = driver.current_url().await?;
        assert_eq!(url.as_str(), format!("{origin}/login"));
        Ok(())
    })
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn the_web_ui_waits_for_the_session_check_and_shows_that_it_failed()
-> Result<(), BrowserTestError> {
    let barrier = Arc::new(Barrier::new(2));
    let in_handler = Arc::clone(&barrier);
    let me = get(async move || {
        in_handler.wait().await;
        in_handler.wait().await;
        StatusCode::SERVICE_UNAVAILABLE
    });
    let (_server, origin) = &serve_web_ui(|_| Router::new().route("/api/me", me)).await;

    run_browser_test(open_browser(origin), |driver| async move {
        driver.goto(format!("{origin}/not/a/page")).await?;
        let arrival = timeout(WAIT_LIMIT, barrier.wait()).await;
        arrival.expect("the web UI didn't ask who is signed in");
        assert_eq!(path(&driver).await?, "/not/a/page");

        let answer = timeout(WAIT_LIMIT, barrier.wait()).await;
        answer.expect("the web UI didn't wait for the answer");
        let message = find(&driver, "login-error").await?;
        assert_eq!(message.text().await?, "Something went wrong. Try again.");
        assert_eq!(path(&driver).await?, "/login");
        Ok(())
    })
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_user_opens_a_session_from_the_list() -> Result<(), BrowserTestError> {
    let (server, origin) = &serve_web_ui(|router| router).await;
    let mut silent_host = server.connect_host(KEY, "a-silent-box", "box-1").await;
    wait_until_registered(&mut silent_host).await;
    let mut host = server.connect_host(KEY, "box_2", "box-2").await;
    wait_until_registered(&mut host).await;
    let answers = tokio::spawn(answer_session_calls(host));

    let result = run_browser_test(open_browser(origin), |driver| async move {
        driver.goto(origin).await?;
        sign_in(&driver, PASSWORD).await?;
        let session = find(&driver, "home-session").await?;
        let mut hosts = Vec::new();
        for host in driver.find_all(By::Testid("home-host")).await? {
            hosts.push(host.text().await?);
        }
        assert_eq!(hosts, ["a-silent-box\nLoading…", "box_2\nSay hello"]);

        session.click().await?;
        assert_shows_the_session_at_its_end(&driver).await?;
        driver.refresh().await?;
        assert_shows_the_session_at_its_end(&driver).await?;

        find(&driver, "session-back").await?.click().await?;
        let session = find(&driver, "home-session").await?;
        assert_eq!(path(&driver).await?, "/");

        driver.delete_all_cookies().await?;
        session.click().await?;
        find(&driver, "login-form").await?;
        assert_eq!(path(&driver).await?, "/login");
        Ok(())
    })
    .await;
    answers.abort();
    result
}

#[tokio::test(flavor = "multi_thread")]
async fn an_offline_host_and_its_session_say_so() -> Result<(), BrowserTestError> {
    let (server, origin) = &serve_web_ui(|router| router).await;
    let mut host = server.registered_host().await;
    host.close(None).await.unwrap();
    let offline = json!([
        {"name": "build-box", "hostname": "box-1", "state": "offline", "gitStatus": null},
    ]);
    server.wait_for(&server.token, offline).await;

    run_browser_test(open_browser(origin), |driver| async move {
        driver.goto(origin).await?;
        sign_in(&driver, PASSWORD).await?;
        let host = find(&driver, "home-host").await?;
        assert_eq!(host.text().await?, "build-box\nOffline");

        let session = format!("{origin}/hosts/build-box/sessions/0199-a");
        driver.goto(session).await?;
        let message = find(&driver, "session-load-error").await?;
        assert_eq!(message.text().await?, "This host isn't connected.");
        Ok(())
    })
    .await
}

async fn answer_session_calls(mut host: HostSocket) {
    while let Some(Ok(message)) = host.next().await {
        let Message::Text(text) = message else {
            continue;
        };
        let call: Value = serde_json::from_str(&text).unwrap();
        let result = if call["method"] == "listSessions" {
            json!({"sessions": [{
                "id": "0199-a",
                "title": "Say hello",
                "modifiedAt": "2026-12-28T10:00:01.000Z",
                "running": false,
            }]})
        } else {
            assert_eq!(call["method"], "readSession");
            assert_eq!(call["params"], json!({"id": "0199-a"}));
            json!({"running": false, "entries": [
                {
                    "type": "user",
                    "id": "e1",
                    "timestamp": "2026-12-28T10:00:00.000Z",
                    "text": "Say hello",
                },
                {
                    "type": "assistant",
                    "id": "e2",
                    "timestamp": "2026-12-28T10:00:01.000Z",
                    "content": [{"type": "text", "text": "Hello.\n\n".repeat(200)}],
                },
            ]})
        };
        send_result(&mut host, id_of(&call), &result).await;
    }
}

async fn assert_shows_the_session_at_its_end(driver: &WebDriver) -> WebDriverResult<()> {
    let prompt = find(driver, "session-prompt").await?;
    assert_eq!(prompt.text().await?, "Say hello");
    assert_eq!(path(driver).await?, "/hosts/box_2/sessions/0199-a");

    let answer = find(driver, "session-text").await?;
    let waiter = answer
        .wait_until()
        .error("the end of the answer isn't visible");
    waiter.condition(is_only_the_end_visible).await
}

async fn is_only_the_end_visible(element: WebElement) -> WebDriverResult<bool> {
    let script = "const { top, bottom } = arguments[0].getBoundingClientRect();
        return top < 0 && bottom > 0 && bottom <= innerHeight;";
    let arguments = vec![element.to_json()?];
    element.handle().execute(script, arguments).await?.convert()
}
