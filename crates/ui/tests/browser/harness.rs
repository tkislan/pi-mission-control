use std::net::Ipv4Addr;
use std::path::Path;
use std::time::Duration;

use axum::Router;
use thirtyfour::prelude::*;
use tokio::net::TcpListener;
use tower_http::services::ServeDir;

pub async fn serve_gallery() -> String {
    let directory =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/dx/gallery/debug/web/public");
    assert!(
        directory.join("index.html").exists(),
        "the gallery isn't built, AGENTS.md has the command"
    );

    // The browser is in a container, so it can't reach a server on 127.0.0.1.
    let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0)).await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let app = Router::new().fallback_service(ServeDir::new(directory));
    tokio::spawn(async move { axum::serve(listener, app).await });

    format!("http://host.docker.internal:{port}/")
}

pub async fn open_browser() -> WebDriverResult<WebDriver> {
    let mut capabilities = DesiredCapabilities::chrome();
    capabilities.set_headless()?;
    WebDriver::new("http://127.0.0.1:4444", capabilities).await
}

pub async fn assert_screenshots(
    driver: &WebDriver,
    name: &str,
    min_height: u32,
) -> WebDriverResult<()> {
    for (screen, width, height, mobile) in [
        ("iphone-16", 393, 852, true),
        ("ipad-11", 820, 1180, true),
        ("ipad-11-landscape", 1180, 820, true),
        ("macbook-air-13", 1470, 956, false),
    ] {
        driver
            .cdp()
            .emulation()
            .set_device_metrics_override(width, min_height.max(height), 1.0, mobile)
            .await?;
        assert_screenshot(driver, &format!("{name}-{screen}")).await?;
    }
    Ok(())
}

async fn assert_screenshot(driver: &WebDriver, name: &str) -> WebDriverResult<()> {
    let screenshot = tokio::time::timeout(Duration::from_secs(10), take_settled_screenshot(driver))
        .await
        .expect("the page has no styles or keeps changing")?;

    let expected_path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/screenshots/{name}.png"));
    if std::env::var_os("UPDATE_SCREENSHOTS").is_some() {
        std::fs::write(expected_path, screenshot).unwrap();
        return Ok(());
    }

    let actual_path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.png"));
    std::fs::write(&actual_path, &screenshot).unwrap();
    let expected = std::fs::read(&expected_path)
        .unwrap_or_else(|error| panic!("can't read {}: {error}", expected_path.display()));
    assert!(
        screenshot == expected,
        "{} is no longer what the page looks like, which is in {}",
        expected_path.display(),
        actual_path.display()
    );
    Ok(())
}

async fn take_settled_screenshot(driver: &WebDriver) -> WebDriverResult<Vec<u8>> {
    let mut previous = Vec::new();
    // Dioxus adds the stylesheet after the page has loaded, and opening a step starts a transition.
    loop {
        let has_styles: bool = driver
            .execute(
                "document.getAnimations().forEach((animation) => animation.finish());
                return Boolean(document.querySelector('link[rel=stylesheet]')?.sheet);",
                vec![],
            )
            .await?
            .convert()?;
        let screenshot = driver.screenshot_as_png().await?;
        if has_styles && screenshot == previous {
            return Ok(screenshot);
        }
        previous = screenshot;
    }
}
