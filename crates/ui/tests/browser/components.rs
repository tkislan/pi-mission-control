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
        // Smaller than every screen, so that the page is still at its end in the pictures.
        driver
            .cdp()
            .emulation()
            .set_device_metrics_override(320, 480, 1.0, true)
            .await?;
        driver.goto(format!("{address}?session-page")).await?;

        let page = driver.query(By::Testid("session-page")).single().await?;
        page.wait_until()
            .error("the page isn't scrolled to its end")
            .condition(is_scrolled_to_its_end)
            .await?;
        assert_screenshots(&driver, "session-page", 0).await
    })
    .await
}

async fn is_scrolled_to_its_end(page: WebElement) -> WebDriverResult<bool> {
    let script = "const { top, bottom } = arguments[0].getBoundingClientRect();
        return top < 0 && Math.abs(bottom - document.documentElement.clientHeight) < 1;";
    let arguments = vec![page.to_json()?];
    page.handle().execute(script, arguments).await?.convert()
}

#[tokio::test]
async fn session_page_with_open_steps() -> Result<(), BrowserTestError> {
    let address = serve_gallery().await;

    run_browser_test(open_browser(), |driver| async move {
        driver.goto(format!("{address}?session-page")).await?;

        for line in ["session-steps", "session-step"] {
            let lines = driver.query(By::Testid(line));
            for line in lines.all_from_selector_required().await? {
                // The page's header can cover it.
                line.scroll_into_view().await?;
                line.click().await?;
            }
        }
        // Higher than the page, so that every step is in the pictures.
        assert_screenshots(&driver, "session-page-open", 2400).await
    })
    .await
}
