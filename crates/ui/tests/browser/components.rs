use thirtyfour::prelude::*;
use thirtyfour::testing::{BrowserTestError, run_browser_test};

use crate::harness::{assert_screenshots, open_browser, serve_gallery};

async fn assert_story(story: &str, element: &str) -> Result<(), BrowserTestError> {
    let address = serve_gallery().await;

    run_browser_test(open_browser(), |driver| async move {
        driver.goto(format!("{address}?{story}")).await?;

        driver.query(By::Testid(element)).single().await?;
        assert_screenshots(&driver, story).await
    })
    .await
}

#[tokio::test]
async fn login_page() -> Result<(), BrowserTestError> {
    assert_story("login-page", "login-form").await
}

#[tokio::test]
async fn login_page_error() -> Result<(), BrowserTestError> {
    assert_story("login-page-error", "login-error").await
}

#[tokio::test]
async fn home_page() -> Result<(), BrowserTestError> {
    assert_story("home-page", "home-page").await
}
