use std::net::Ipv4Addr;
use std::path::Path;

use thirtyfour::prelude::*;
use thirtyfour::testing::{BrowserTestError, run_browser_test};
use tower_http::services::ServeDir;

use crate::test_server::{LONG_SILENCE, PASSWORD, TestServer, USERNAME};

async fn serve_web_ui() -> (TestServer, String) {
    let directory =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/dx/ui/debug/web/public");
    assert!(
        directory.join("index.html").exists(),
        "the web UI isn't built, AGENTS.md has the command"
    );

    // The browser is in a container, so it can't reach a server on 127.0.0.1.
    let server = TestServer::start_with(Ipv4Addr::UNSPECIFIED, LONG_SILENCE, |router| {
        router.fallback_service(ServeDir::new(directory))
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

async fn sign_in(driver: &WebDriver, password: &str) -> WebDriverResult<()> {
    let username_field = find(driver, "login-username").await?;
    username_field.send_keys(USERNAME).await?;
    let password_field = find(driver, "login-password").await?;
    password_field.send_keys(password).await?;
    find(driver, "login-button").await?.click().await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_user_signs_in_and_stays_signed_in_after_a_reload() -> Result<(), BrowserTestError> {
    let (_server, origin) = &serve_web_ui().await;

    run_browser_test(open_browser(origin), |driver| async move {
        driver.goto(origin).await?;

        sign_in(&driver, PASSWORD).await?;
        let username = find(&driver, "home-username").await?;
        assert_eq!(username.text().await?, "someone");

        driver.refresh().await?;
        let username = find(&driver, "home-username").await?;
        assert_eq!(username.text().await?, "someone");
        Ok(())
    })
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_wrong_password_shows_a_message_and_clears_only_the_password()
-> Result<(), BrowserTestError> {
    let (_server, origin) = &serve_web_ui().await;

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
        assert_eq!(driver.current_url().await?.as_str(), format!("{origin}/"));
        Ok(())
    })
    .await
}
