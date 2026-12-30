use thirtyfour::prelude::*;
use thirtyfour::testing::{BrowserTestError, run_browser_test};

use crate::harness::{assert_screenshots, open_browser, serve_gallery};

async fn assert_story(story: &str, element: &str) -> Result<(), BrowserTestError> {
    let address = serve_gallery().await;

    run_browser_test(open_browser(), |driver| async move {
        driver.goto(format!("{address}?{story}")).await?;

        driver.query(By::Testid(element)).single().await?;
        assert_screenshots(&driver, story, 0).await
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

#[tokio::test]
async fn session_page_opens_at_its_end() -> Result<(), BrowserTestError> {
    let address = serve_gallery().await;

    run_browser_test(open_browser(), |driver| async move {
        driver.goto(format!("{address}?session-page")).await?;

        let history = driver.query(By::Testid("session-history")).single().await?;
        history
            .wait_until()
            .error("the session isn't scrolled to its end")
            .condition(is_scrolled_to_its_end)
            .await?;
        assert_screenshots(&driver, "session-page", 0).await
    })
    .await
}

async fn is_scrolled_to_its_end(history: WebElement) -> WebDriverResult<bool> {
    let script = "const { scrollTop, scrollHeight, clientHeight } = arguments[0];
        return scrollTop > 0 && Math.abs(scrollHeight - clientHeight - scrollTop) <= 1;";
    let arguments = vec![history.to_json()?];
    history.handle().execute(script, arguments).await?.convert()
}

#[tokio::test]
async fn session_page_with_details() -> Result<(), BrowserTestError> {
    assert_story("session-page-details", "details-git-status").await
}

#[tokio::test]
async fn session_page_with_open_steps() -> Result<(), BrowserTestError> {
    let address = serve_gallery().await;

    run_browser_test(open_browser(), |driver| async move {
        driver.goto(format!("{address}?session-page")).await?;

        for line in ["session-steps", "session-step"] {
            let lines = driver.query(By::Testid(line));
            for line in lines.all_from_selector_required().await? {
                line.click().await?;
            }
        }
        // Higher than the page, so that every step is in the pictures.
        assert_screenshots(&driver, "session-page-open", 3000).await
    })
    .await
}
