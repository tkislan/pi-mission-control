use std::fmt::Debug;
use std::net::Ipv4Addr;
use std::panic::Location;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::Router;
use axum::http::StatusCode;
use axum::routing::get;
use base64::prelude::{BASE64_STANDARD, Engine};
use futures_util::StreamExt;
use serde_json::{Value, json};
use thirtyfour::prelude::*;
use thirtyfour::stringmatch::StringMatch;
use thirtyfour::testing::{BrowserTestError, run_browser_test};
use tokio::sync::Barrier;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message;
use tower_http::services::{ServeDir, ServeFile};

use crate::test_server::{
    HostSocket, KEY, LONG_SILENCE, PASSWORD, TestServer, USERNAME, WAIT_LIMIT, assert_nothing_sent,
    id_of, receive_call, send_json, send_result, wait_until_registered,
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
    let web_sockets = origin.replacen("http", "ws", 1);
    capabilities.add_arg(&format!(
        "--unsafely-treat-insecure-origin-as-secure={origin},{web_sockets}"
    ))?;
    WebDriver::new("http://127.0.0.1:4444", capabilities).await
}

async fn set_window_width(driver: &WebDriver, width: u32) -> WebDriverResult<()> {
    driver.set_window_rect(0, 0, width, 900).await?;
    let page_width = async || {
        let result = driver.execute("return innerWidth;", vec![]).await?;
        result.convert::<u32>()
    };
    wait_for(page_width, width).await
}

async fn find(driver: &WebDriver, id: &str) -> WebDriverResult<WebElement> {
    driver.query(By::Testid(id)).single().await
}

async fn path(driver: &WebDriver) -> WebDriverResult<String> {
    Ok(driver.current_url().await?.path().to_owned())
}

async fn query(driver: &WebDriver) -> WebDriverResult<String> {
    let url = driver.current_url().await?;
    Ok(url.query().unwrap_or_default().to_owned())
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
    let git_status = json!({
        "jsonrpc": "2.0",
        "method": "gitStatus",
        "params": {"status": {
            "head": "branch",
            "branch": "say-hello",
            "commit": "0123456789abcdef0123456789abcdef01234567",
        }},
    });
    send_json(&mut host, &git_status).await;
    assert_nothing_sent(&mut host).await;
    let answers = tokio::spawn(answer_calls(host));

    let result = run_browser_test(open_browser(origin), |driver| async move {
        set_window_width(&driver, 1470).await?;
        driver.goto(origin).await?;
        sign_in(&driver, PASSWORD).await?;
        find(&driver, "home-page").await?;
        let both_open = format!("{origin}/?left=open&right=details");
        driver.goto(both_open).await?;
        let details = find(&driver, "details-git-status").await?;
        assert_eq!(details.text().await?, "Open a session to see its details");
        let session_links = driver
            .query(By::Testid("home-session"))
            .all_from_selector_required()
            .await?;
        let mut hosts = Vec::new();
        for host in driver.find_all(By::Testid("home-host")).await? {
            hosts.push(host.text().await?);
        }
        assert_eq!(
            hosts,
            ["a-silent-box\nLoading…", "box_2\nSay hello\nSay goodbye"]
        );

        session_links[0].click().await?;
        assert_shows_a_session_at_its_end(&driver, "0199-a", "Say hello").await?;
        assert_eq!(query(&driver).await?, "right=details");
        let git_status = find(&driver, "details-git-status").await?;
        assert_eq!(git_status.text().await?, "say-hello 0123456");
        assert!(
            session_links[0].is_present().await?,
            "the list was built again"
        );
        session_links[1].click().await?;
        assert_shows_a_session_at_its_end(&driver, "0199-b", "Say goodbye").await?;
        driver.back().await?;
        assert_shows_a_session_at_its_end(&driver, "0199-a", "Say hello").await?;
        driver.refresh().await?;
        assert_shows_a_session_at_its_end(&driver, "0199-a", "Say hello").await?;

        driver.back().await?;
        find(&driver, "home-page").await?;
        assert_eq!(path(&driver).await?, "/");
        assert_eq!(query(&driver).await?, "left=open&right=details");
        let session = driver.query(By::Testid("home-session")).first().await?;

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
async fn a_user_resizes_the_panels_and_hides_one() -> Result<(), BrowserTestError> {
    let (_server, origin) = &serve_web_ui(|router| router).await;

    run_browser_test(open_browser(origin), |driver| async move {
        set_window_width(&driver, 1470).await?;
        driver.goto(origin).await?;
        sign_in(&driver, PASSWORD).await?;
        wait_for(|| width(&driver, "panel-left"), 256.0).await?;
        find(&driver, "panel-right-show").await?.click().await?;

        drag(&driver, "panel-left-resize", |x| x + 100).await?;
        wait_for(|| width(&driver, "panel-left"), 356.0).await?;
        find(&driver, "panel-right-hide").await?.click().await?;
        wait_for(|| visible_panels(&driver), ["panel-left", "panel-middle"]).await?;
        wait_for(|| width(&driver, "panel-left"), 356.0).await?;
        let show_button = find(&driver, "panel-right-show").await?;
        assert!(show_button.is_displayed().await?, "no way to show it again");

        driver.refresh().await?;
        wait_for(|| visible_panels(&driver), ["panel-left", "panel-middle"]).await?;
        driver.back().await?;
        let all = ["panel-left", "panel-middle", "panel-right"];
        wait_for(|| visible_panels(&driver), all).await?;

        drag(&driver, "panel-left-resize", |_| 0).await?;
        wait_for(|| width(&driver, "panel-left"), 224.0).await?;
        drag(&driver, "panel-left-resize", |_| 1469).await?;
        wait_for(|| width(&driver, "panel-right"), 224.0).await?;
        find(&driver, "panel-right-hide").await?.click().await?;
        wait_for(|| visible_panels(&driver), ["panel-left", "panel-middle"]).await?;
        wait_for(|| width(&driver, "panel-left"), 926.0).await?;
        driver.back().await?;
        wait_for(|| visible_panels(&driver), all).await?;
        drag(&driver, "panel-right-resize", |x| x - 100).await?;
        wait_for(|| width(&driver, "panel-right"), 324.0).await?;
        drag(&driver, "panel-right-resize", |x| x + 50).await?;
        wait_for(|| width(&driver, "panel-right"), 274.0).await?;
        wait_for(|| width(&driver, "panel-left"), 826.0).await?;

        let add_fragment = "location.hash = 'typed-by-hand';";
        driver.execute(add_fragment, vec![]).await?;
        find(&driver, "panel-left-hide").await?.click().await?;
        wait_for(|| visible_panels(&driver), ["panel-middle", "panel-right"]).await
    })
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_narrow_window_shows_one_panel_at_a_time() -> Result<(), BrowserTestError> {
    let (server, origin) = &serve_web_ui(|router| router).await;
    let mut host = server.connect_host(KEY, "box_2", "box-2").await;
    wait_until_registered(&mut host).await;
    let answers = tokio::spawn(answer_calls(host));

    let result = run_browser_test(open_browser(origin), |driver| async move {
        set_window_width(&driver, 500).await?;
        driver.goto(origin).await?;
        sign_in(&driver, PASSWORD).await?;
        wait_for(|| visible_panels(&driver), ["panel-left"]).await?;
        wait_for(|| gaps_around(&driver, "panel-left"), [0.0; 4]).await?;

        let session = driver.query(By::Testid("home-session")).first().await?;
        session.click().await?;
        wait_for(|| visible_panels(&driver), ["panel-middle"]).await?;
        find(&driver, "panel-left-show").await?.click().await?;
        wait_for(|| visible_panels(&driver), ["panel-left"]).await?;
        wait_for(|| gaps_around(&driver, "panel-left"), [0.0; 4]).await?;
        driver.back().await?;
        wait_for(|| visible_panels(&driver), ["panel-middle"]).await?;
        assert_shows_a_session_at_its_end(&driver, "0199-a", "Say hello").await?;

        let both_open = format!(
            "{origin}/hosts/box_2/sessions/0199-a?left=open&right=files&files_file=dump.sql"
        );
        driver.goto(both_open).await?;
        wait_for(|| query(&driver), "left=open").await?;
        wait_for(|| visible_panels(&driver), ["panel-left"]).await?;
        driver.back().await?;
        wait_for(|| visible_panels(&driver), ["panel-middle"]).await
    })
    .await;
    answers.abort();
    result
}

#[tokio::test(flavor = "multi_thread")]
async fn a_user_reads_a_file_beside_the_session() -> Result<(), BrowserTestError> {
    let (server, origin) = &serve_web_ui(|router| router).await;
    let mut host = server.connect_host(KEY, "box_2", "box-2").await;
    wait_until_registered(&mut host).await;
    let answers = tokio::spawn(answer_calls(host));

    let result = run_browser_test(open_browser(origin), |driver| async move {
        let all = ["panel-left", "panel-middle", "panel-right"];
        let closed_tree = "›\nnotes\n›\nsrc\ndump.sql\nLogo.png";
        let open_tree = "›\nnotes\n100% R&D.md\n›\nsrc\ndump.sql\nLogo.png";
        set_window_width(&driver, 1470).await?;
        driver.goto(origin).await?;
        sign_in(&driver, PASSWORD).await?;
        let session = driver.query(By::Testid("home-session")).first().await?;
        session.click().await?;

        find(&driver, "panel-right-show").await?.click().await?;
        find(&driver, "panel-right-files").await?.click().await?;
        wait_for(|| text_of(&driver, "files-tree"), closed_tree).await?;
        let folder = driver.query(By::Testid("files-folder")).first().await?;
        folder.click().await?;
        wait_for(|| text_of(&driver, "files-tree"), open_tree).await?;
        open_file(&driver, "100% R&D.md").await?;
        let text = "# Ideas\nA quieter fan";
        wait_for(|| text_of(&driver, "file-text-content"), text).await?;
        let content = find(&driver, "file-text-content").await?;
        content.send_keys(Key::Control + "a").await?;
        let selection = driver.execute("return getSelection().toString();", vec![]);
        assert_eq!(selection.await?.convert::<String>()?, text);
        wait_for(|| width(&driver, "panel-right"), 640.0).await?;
        assert_eq!(visible_panels(&driver).await?, all);
        assert_shows_a_session_at_its_end(&driver, "0199-a", "Say hello").await?;

        set_window_width(&driver, 500).await?;
        wait_for(|| text_of(&driver, "files-tree"), "").await?;
        find(&driver, "files-tree-toggle").await?.click().await?;
        wait_for(|| text_of(&driver, "files-tree"), open_tree).await?;
        find(&driver, "files-tree-toggle").await?.click().await?;
        wait_for(|| text_of(&driver, "files-tree"), "").await?;

        set_window_width(&driver, 1200).await?;
        driver.refresh().await?;
        wait_for(|| text_of(&driver, "file-text-content"), text).await?;
        assert_eq!(text_of(&driver, "files-path").await?, "notes/100% R&D.md");
        wait_for(|| text_of(&driver, "files-tree"), open_tree).await?;
        driver.back().await?;
        wait_for(|| query(&driver), "right=files").await?;
        let content = driver.query(By::Testid("file-text-content"));
        assert!(content.not_exists().await?, "the file is still open");
        assert_eq!(text_of(&driver, "files-tree").await?, open_tree);

        set_window_width(&driver, 1470).await?;
        find(&driver, "panel-right-hide").await?.click().await?;
        drag(&driver, "panel-left-resize", |x| x + 300).await?;
        driver.back().await?;
        open_file(&driver, "Logo.png").await?;
        wait_for(|| width(&driver, "panel-right"), 640.0).await?;
        let not_text = "This file isn't text.";
        wait_for(|| text_of(&driver, "files-message"), not_text).await?;
        drag(&driver, "panel-right-resize", |x| x + 60).await?;
        wait_for(|| width(&driver, "panel-right"), 580.0).await?;
        open_file(&driver, "dump.sql").await?;
        let too_large = "This file is larger than 2 MiB.";
        wait_for(|| text_of(&driver, "files-message"), too_large).await?;
        assert_eq!(width(&driver, "panel-right").await?, 580.0);

        find(&driver, "panel-right-details").await?.click().await?;
        find(&driver, "details-git-status").await?;
        find(&driver, "panel-right-files").await?.click().await?;
        wait_for(|| text_of(&driver, "files-path"), "dump.sql").await?;

        find(&driver, "panel-right-hide").await?.click().await?;
        wait_for(|| visible_panels(&driver), ["panel-left", "panel-middle"]).await?;
        assert_eq!(query(&driver).await?, "");
        find(&driver, "panel-right-show").await?.click().await?;
        wait_for(|| visible_panels(&driver), all).await?;
        assert_eq!(query(&driver).await?, "right=details");
        driver.back().await?;
        driver.back().await?;
        wait_for(|| text_of(&driver, "files-path"), "dump.sql").await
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
        {"name": "build-box", "hostname": "box-1", "state": "offline", "gitStatus": null, "terminals": []},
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
        find(&driver, "home-host").await?;
        assert_eq!(count(&driver, "panel-right-new-terminal").await?, 0);
        Ok(())
    })
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_terminal_goes_on_after_a_reload_and_after_a_lost_connection()
-> Result<(), BrowserTestError> {
    let (server, origin) = &serve_web_ui(|router| router).await;
    let mut host = server.registered_host().await;

    run_browser_test(open_browser(origin), |driver| async move {
        driver.goto(origin).await?;
        sign_in(&driver, PASSWORD).await?;
        open_session(&driver, origin, "right=details").await?;
        open_new_terminal(&driver).await?;
        let opened = receive_params(&mut host, "openTerminal").await;
        let id = opened["id"].as_str().unwrap();
        send_output(&mut host, id, "opened").await;
        assert_screen_shows(&driver, "opened").await?;
        driver.active_element().await?.send_keys("x").await?;
        // Another browser could have changed the size.
        receive_params(&mut host, "resizeTerminal").await;
        let typed = receive_params(&mut host, "writeTerminal").await;
        assert_eq!(typed, json!({"id": id, "data": "x"}));
        driver.set_window_rect(0, 0, 1180, 820).await?;
        // xterm.js can also correct its columns right after it has opened.
        while receive_params(&mut host, "resizeTerminal").await["columns"].as_u64() <= Some(60) {}

        driver.refresh().await?;
        let reopened = receive_params(&mut host, "openTerminal").await;
        assert_eq!(reopened["id"], id);
        send_output(&mut host, id, "reloaded").await;
        assert_screen_shows(&driver, "reloaded").await?;

        disconnect(host).await;
        assert_screen_shows(&driver, "Not connected").await?;
        driver.active_element().await?.send_keys("lost").await?;
        let mut host = server.registered_host().await;
        let attached = receive_params(&mut host, "attachTerminal").await;
        assert_eq!(attached["id"], id);
        // The output asks for the terminal's type, which only the host may answer.
        send_output(&mut host, id, "\x1b[creconnected").await;
        assert_screen_shows(&driver, "reconnected").await?;
        driver.active_element().await?.send_keys("y").await?;
        let typed = receive_params(&mut host, "writeTerminal").await;
        assert_eq!(typed, json!({"id": id, "data": "y"}));

        driver.delete_all_cookies().await?;
        disconnect(host).await;
        find(&driver, "login-form").await?;
        Ok(())
    })
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_terminal_draws_a_long_screen_and_asks_for_it_again_only_after_falling_behind()
-> Result<(), BrowserTestError> {
    let (server, origin) = &serve_web_ui(|router| router).await;
    let mut host = server.registered_host().await;

    run_browser_test(open_browser(origin), |driver| async move {
        // In a narrower terminal, the page would draw the output as fast as it arrives.
        set_window_width(&driver, 1470).await?;
        driver.goto(origin).await?;
        sign_in(&driver, PASSWORD).await?;
        open_session(&driver, origin, "right=details").await?;
        open_new_terminal(&driver).await?;
        let opened = receive_params(&mut host, "openTerminal").await;
        let id = opened["id"].as_str().unwrap();

        let long_screen = format!("{}\r\ncomplete", "x".repeat(1_000_000));
        send_output(&mut host, id, &long_screen).await;
        assert_screen_shows(&driver, "complete").await?;
        driver.active_element().await?.send_keys("x").await?;
        let mut method = Value::Null;
        while method != "writeTerminal" {
            method = receive_call(&mut host).await["method"].take();
            assert_ne!(method, "attachTerminal", "after a complete screen");
        }

        // Erasing the screen this often takes the page longer than the next output needs to arrive.
        let slow_output = format!("{}{}", "\x1b[2J".repeat(1_000), "x".repeat(20_000));
        for _ in 0..100 {
            send_output(&mut host, id, &slow_output).await;
        }
        receive_params(&mut host, "attachTerminal").await;
        send_output(&mut host, id, "\x1bcredrawn").await;
        assert_screen_shows(&driver, "redrawn").await?;

        for _ in 0..100 {
            send_output(&mut host, id, &slow_output).await;
        }
        receive_params(&mut host, "attachTerminal").await;
        notify(&mut host, "terminalEnded", json!({"id": id})).await;
        assert_screen_shows(&driver, "Some of its last output was skipped").await
    })
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_terminal_goes_on_after_output_that_breaks_xterm_js() -> Result<(), BrowserTestError> {
    let (server, origin) = &serve_web_ui(|router| router).await;
    let mut host = server.registered_host().await;

    run_browser_test(open_browser(origin), |driver| async move {
        driver.goto(origin).await?;
        sign_in(&driver, PASSWORD).await?;
        open_session(&driver, origin, "right=details").await?;
        open_new_terminal(&driver).await?;
        let opened = receive_params(&mut host, "openTerminal").await;
        let id = opened["id"].as_str().unwrap();

        send_output(&mut host, id, "\x1b[999;999H\x1b[1J").await;
        for command in ["L", "M", "S", "T", "I", "Z", "b"] {
            send_output(&mut host, id, &format!("\x1b[Hx\x1b[2147483647{command}")).await;
        }
        let colors = format!("\x1b]4{}\x07", ";1;a".repeat(200_000));
        send_output(&mut host, id, &colors).await;
        send_output(&mut host, id, "\x1bcgoes on").await;
        // The browser answers only after the page is no longer blocked, however long that takes.
        let shown = timeout(WAIT_LIMIT, assert_screen_shows(&driver, "goes on")).await;
        shown.expect("the page should not be blocked")
    })
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_terminal_goes_on_when_the_window_grows_after_a_program_has_started_in_a_smaller_one()
-> Result<(), BrowserTestError> {
    let (server, origin) = &serve_web_ui(|router| router).await;
    let mut host = server.registered_host().await;

    run_browser_test(open_browser(origin), |driver| async move {
        set_window_width(&driver, 900).await?;
        driver.goto(origin).await?;
        sign_in(&driver, PASSWORD).await?;
        open_session(&driver, origin, "right=details").await?;
        open_new_terminal(&driver).await?;
        let opened = receive_params(&mut host, "openTerminal").await;
        let id = opened["id"].as_str().unwrap();
        driver.set_window_rect(0, 0, 900, 400).await?;
        let smaller = receive_params(&mut host, "resizeTerminal").await["rows"].as_u64();
        let full_screen = format!("\x1b[?1049h{}\x1b[Hstarted", "\n".repeat(60));
        send_output(&mut host, id, &full_screen).await;
        assert_screen_shows(&driver, "started").await?;

        set_window_width(&driver, 900).await?;
        let mut larger = smaller;
        while larger == smaller {
            larger = receive_params(&mut host, "resizeTerminal").await["rows"].as_u64();
        }
        let rows = larger.unwrap();
        assert_ne!(rows, smaller.unwrap() + 1, "a size of the page's own");
        let scroll_at_the_end = format!("\x1b[{};{rows}r\x1b[{rows};1H\n\n\n", rows - 4);
        send_output(&mut host, id, &scroll_at_the_end).await;
        send_output(&mut host, id, "\x1b[Hgoes on").await;
        assert_screen_shows(&driver, "goes on").await
    })
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_user_goes_back_to_a_listed_terminal_and_sees_it_end() -> Result<(), BrowserTestError> {
    let (server, origin) = &serve_web_ui(|router| router).await;
    let mut first_host = server.connect_host(KEY, "a-box", "box-0").await;
    wait_until_registered(&mut first_host).await;
    let mut host = server.registered_host().await;
    let id = "a1";
    notify(&mut host, "terminals", json!({"ids": [id]})).await;

    run_browser_test(open_browser(origin), |driver| async move {
        set_window_width(&driver, 1470).await?;
        driver.goto(origin).await?;
        sign_in(&driver, PASSWORD).await?;
        open_session(&driver, origin, "right=details").await?;
        find(&driver, "panel-right-terminal").await?.click().await?;
        let listed = receive_params(&mut host, "openTerminal").await;
        assert_eq!(listed["id"], id);
        open_new_terminal(&driver).await?;
        let new = receive_params(&mut host, "openTerminal").await;
        wait_for(|| count(&driver, "panel-right-terminal"), 2).await?;
        notify(&mut host, "terminals", json!({"ids": [id, new["id"]]})).await;
        assert_nothing_sent(&mut host).await;
        find(&driver, "panel-right-details").await?.click().await?;
        find(&driver, "details-git-status").await?;
        wait_for(|| count(&driver, "panel-right-terminal"), 2).await?;

        driver.execute("history.go(-2);", vec![]).await?;

        let reopened = receive_params(&mut host, "openTerminal").await;
        assert_eq!(reopened["id"], id);
        notify(&mut host, "terminalEnded", json!({"id": id})).await;
        assert_screen_shows(&driver, "[This terminal has ended]").await
    })
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_terminal_stays_open_only_for_the_sessions_of_its_host() -> Result<(), BrowserTestError> {
    let (server, origin) = &serve_web_ui(|router| router).await;
    let mut answers = Vec::new();
    for (name, hostname) in [("box_1", "box-1"), ("box_2", "box-2")] {
        let mut host = server.connect_host(KEY, name, hostname).await;
        wait_until_registered(&mut host).await;
        answers.push(tokio::spawn(answer_calls(host)));
    }

    let result = run_browser_test(open_browser(origin), |driver| async move {
        set_window_width(&driver, 1470).await?;
        driver.goto(origin).await?;
        sign_in(&driver, PASSWORD).await?;
        wait_for(|| count(&driver, "home-session"), 4).await?;
        let sessions = driver.find_all(By::Testid("home-session")).await?;
        sessions[0].click().await?;
        find(&driver, "panel-right-show").await?.click().await?;
        open_new_terminal(&driver).await?;
        find(&driver, "panel-right-terminal").await?;
        let terminal = query(&driver).await?;

        sessions[1].click().await?;
        wait_for(|| path(&driver), "/hosts/box_1/sessions/0199-b").await?;
        assert_eq!(query(&driver).await?, terminal);
        sessions[2].click().await?;
        find(&driver, "details-git-status").await?;
        assert_eq!(query(&driver).await?, "right=details");
        Ok(())
    })
    .await;
    for answers in answers {
        answers.abort();
    }
    result
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failed_update_of_the_hosts_keeps_the_sessions_in_the_list()
-> Result<(), BrowserTestError> {
    let (server, origin) = &serve_web_ui(|router| router).await;
    let mut host = server.registered_host().await;

    run_browser_test(open_browser(origin), |driver| async move {
        driver.goto(origin).await?;
        sign_in(&driver, PASSWORD).await?;
        open_session(&driver, origin, "right=details").await?;
        find(&driver, "home-host").await?;
        let fail_updates = "const { fetch } = window;
            window.fetch = (request) =>
                request.url.endsWith('/api/hosts') ? Promise.reject(new Error('offline')) : fetch(request);";
        driver.execute(fail_updates, vec![]).await?;

        open_new_terminal(&driver).await?;
        // The page opens the terminal over the network, so the update has failed before.
        receive_params(&mut host, "openTerminal").await;

        assert_eq!(count(&driver, "home-host").await?, 1);
        assert_eq!(count(&driver, "panel-right-new-terminal").await?, 1);
        Ok(())
    })
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_user_can_leave_a_terminal_whose_id_no_websocket_accepts() -> Result<(), BrowserTestError>
{
    let (_server, origin) = &serve_web_ui(|router| router).await;

    run_browser_test(open_browser(origin), |driver| async move {
        driver.goto(origin).await?;
        sign_in(&driver, PASSWORD).await?;
        open_session(&driver, origin, "right=terminal/a%23b").await?;
        driver.query(By::Css(".xterm-rows")).first().await?;

        find(&driver, "panel-right-details").await?.click().await?;

        find(&driver, "details-git-status").await?;
        Ok(())
    })
    .await
}

async fn count(driver: &WebDriver, test_id: &str) -> WebDriverResult<usize> {
    Ok(driver.find_all(By::Testid(test_id)).await?.len())
}

async fn open_session(driver: &WebDriver, origin: &str, query: &str) -> WebDriverResult<()> {
    find(driver, "home-page").await?;
    driver
        .goto(format!("{origin}/hosts/build-box/sessions/0199-a?{query}"))
        .await
}

async fn open_new_terminal(driver: &WebDriver) -> WebDriverResult<()> {
    let button = find(driver, "panel-right-new-terminal").await?;
    button.click().await
}

async fn receive_params(host: &mut HostSocket, method: &str) -> Value {
    loop {
        let mut message = receive_call(host).await;
        if message["method"] == method {
            return message["params"].take();
        }
    }
}

async fn disconnect(mut host: HostSocket) {
    host.close(None).await.unwrap();
    while host.next().await.is_some() {}
}

async fn send_output(host: &mut HostSocket, id: &str, output: &str) {
    notify(host, "terminalOutput", json!({"id": id, "data": output})).await;
}

async fn notify(host: &mut HostSocket, method: &str, params: Value) {
    let notification = json!({"jsonrpc": "2.0", "method": method, "params": params});
    send_json(host, &notification).await;
}

async fn assert_screen_shows(driver: &WebDriver, text: &str) -> WebDriverResult<()> {
    let screen = driver.query(By::Css(".xterm-rows"));
    let shown = screen.with_text(StringMatch::new(text).partial());
    shown.single().await.map(|_| ())
}

async fn answer_calls(mut host: HostSocket) {
    while let Some(Ok(message)) = host.next().await {
        let Message::Text(text) = message else {
            continue;
        };
        let call: Value = serde_json::from_str(&text).unwrap();
        if call["id"].is_null() {
            continue;
        }
        if let Some(path) = call["params"]["path"].as_str() {
            let answer = answer_to_file_call(&call, path);
            send_json(&mut host, &answer).await;
            continue;
        }
        let result = if call["method"] == "listSessions" {
            json!({"sessions": [
                {
                    "id": "0199-a",
                    "title": "Say hello",
                    "modifiedAt": "2026-12-28T10:00:01.000Z",
                    "running": false,
                },
                {
                    "id": "0199-b",
                    "title": "Say goodbye",
                    "modifiedAt": "2026-12-28T09:00:01.000Z",
                    "running": false,
                },
            ]})
        } else {
            assert_eq!(call["method"], "readSession");
            let (prompt, answer) = match call["params"]["id"].as_str() {
                Some("0199-a") => ("Say hello", "Hello.\n\n".repeat(200)),
                Some("0199-b") => ("Say goodbye", "Goodbye.\n\n".repeat(400)),
                _ => panic!("an unknown session in {call}"),
            };
            json!({"running": false, "entries": [
                {
                    "type": "user",
                    "id": "e1",
                    "timestamp": "2026-12-28T10:00:00.000Z",
                    "text": prompt,
                },
                {
                    "type": "assistant",
                    "id": "e2",
                    "timestamp": "2026-12-28T10:00:01.000Z",
                    "content": [{"type": "text", "text": answer}],
                },
            ]})
        };
        send_result(&mut host, id_of(&call), &result).await;
    }
}

fn answer_to_file_call(call: &Value, path: &str) -> Value {
    let result = match (call["method"].as_str(), path) {
        (Some("listDirectory"), ".") => json!({"entries": [
            {"name": "Logo.png", "type": "file"},
            {"name": "src", "type": "directory"},
            {"name": "dump.sql", "type": "file"},
            {"name": "notes", "type": "directory"},
        ]}),
        (Some("listDirectory"), "notes") => json!({"entries": [
            {"name": "100% R&D.md", "type": "file"},
        ]}),
        (Some("readFile"), "notes/100% R&D.md") => {
            json!({"content": BASE64_STANDARD.encode("# Ideas\nA quieter fan")})
        }
        (Some("readFile"), "Logo.png") => json!({"content": BASE64_STANDARD.encode(b"\x89PNG")}),
        (Some("readFile"), "dump.sql") => {
            let error = json!({"code": 1, "message": "too large", "data": "tooLarge"});
            return json!({"jsonrpc": "2.0", "id": call["id"], "error": error});
        }
        _ => panic!("an unexpected file in {call}"),
    };
    json!({"jsonrpc": "2.0", "id": call["id"], "result": result})
}

async fn assert_shows_a_session_at_its_end(
    driver: &WebDriver,
    id: &str,
    prompt: &'static str,
) -> WebDriverResult<()> {
    let prompts = driver.query(By::Testid("session-prompt"));
    prompts.with_text(prompt).single().await?;
    assert_eq!(path(driver).await?, format!("/hosts/box_2/sessions/{id}"));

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

#[track_caller]
fn wait_for<T: Debug + PartialEq<E>, E: Debug>(
    read: impl AsyncFn() -> WebDriverResult<T>,
    expected: E,
) -> impl Future<Output = WebDriverResult<()>> {
    let caller = Location::caller();
    async move {
        let start = Instant::now();
        loop {
            let value = read().await?;
            if value == expected {
                return Ok(());
            }
            assert!(
                start.elapsed() < WAIT_LIMIT,
                "{caller}: expected {expected:?}, got {value:?}"
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }
}

async fn visible_panels(driver: &WebDriver) -> WebDriverResult<Vec<&'static str>> {
    let mut visible = Vec::new();
    for id in ["panel-left", "panel-middle", "panel-right"] {
        if find(driver, id).await?.is_displayed().await? {
            visible.push(id);
        }
    }
    Ok(visible)
}

async fn width(driver: &WebDriver, id: &str) -> WebDriverResult<f64> {
    Ok(find(driver, id).await?.rect().await?.width)
}

async fn text_of(driver: &WebDriver, id: &str) -> WebDriverResult<String> {
    find(driver, id).await?.text().await
}

async fn open_file(driver: &WebDriver, name: &str) -> WebDriverResult<()> {
    let link = driver.query(By::LinkText(name)).single().await?;
    link.click().await
}

async fn gaps_around(driver: &WebDriver, id: &str) -> WebDriverResult<[f64; 4]> {
    let script = "const { left, top, right, bottom } = arguments[0].getBoundingClientRect();
        return [left, top, innerWidth - right, innerHeight - bottom];";
    let arguments = vec![find(driver, id).await?.to_json()?];
    driver.execute(script, arguments).await?.convert()
}

async fn drag(
    driver: &WebDriver,
    id: &str,
    to_end_x: impl FnOnce(i64) -> i64,
) -> WebDriverResult<()> {
    let handle = find(driver, id).await?;
    let (start_x, y) = handle.rect().await?.icenter();
    let end_x = to_end_x(start_x);
    let drag = driver.action_chain().click_and_hold_element(&handle);
    let drag = drag.move_to(i64::midpoint(start_x, end_x), y);
    drag.move_to(end_x, y).release().perform().await
}
