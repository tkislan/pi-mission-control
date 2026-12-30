use serde_json::{Value, json};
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

#[tokio::test]
async fn a_second_touch_does_not_disturb_a_resize() -> Result<(), BrowserTestError> {
    let address = serve_gallery().await;

    run_browser_test(open_browser(), |driver| async move {
        driver
            .cdp()
            .emulation()
            .set_device_metrics_override(1180, 820, 1.0, true)
            .await?;
        driver.goto(format!("{address}?session-page")).await?;
        let panel = driver.query(By::Testid("panel-left")).single().await?;
        let handle = driver.query(By::Testid("panel-left-resize"));
        let (x, y) = handle.single().await?.rect().await?.icenter();
        let finger = |x| json!({"id": 1, "x": x, "y": y});
        let palm = json!({"id": 2, "x": 900, "y": 600});

        touch(&driver, "touchStart", json!([finger(x)])).await?;
        touch(&driver, "touchMove", json!([finger(x + 50)])).await?;
        touch(&driver, "touchStart", json!([finger(x + 50), palm])).await?;
        touch(&driver, "touchEnd", json!([palm])).await?;
        touch(&driver, "touchMove", json!([finger(x + 100)])).await?;

        panel
            .wait_until()
            .error("the panel isn't 356 pixels wide")
            .condition(|panel: WebElement| async move {
                Ok((panel.rect().await?.width - 356.0).abs() < 1.0)
            })
            .await
    })
    .await
}

async fn touch(driver: &WebDriver, event: &str, points: Value) -> WebDriverResult<()> {
    let parameters = json!({"type": event, "touchPoints": points});
    let cdp = driver.cdp();
    cdp.send_raw("Input.dispatchTouchEvent", parameters).await?;
    Ok(())
}
