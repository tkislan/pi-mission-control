use std::net::Ipv4Addr;
use std::path::Path;
use std::sync::Arc;

use axum::Router;
use axum::http::StatusCode;
use axum::routing::get;
use thirtyfour::prelude::*;
use thirtyfour::testing::{BrowserTestError, run_browser_test};
use tokio::sync::Barrier;
use tokio::time::timeout;
use tower_http::services::{ServeDir, ServeFile};

use crate::test_server::{LONG_SILENCE, PASSWORD, TestServer, USERNAME, WAIT_LIMIT};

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
