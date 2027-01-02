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
async fn session_page_with_an_open_file() -> Result<(), BrowserTestError> {
    let address = serve_gallery().await;

    run_browser_test(open_browser(), |driver| async move {
        driver.goto(format!("{address}?session-page-files")).await?;

        // On a slow machine, the editor shows a text before it has all of its colors.
        let last_color = "//*[@data-testid='file-text-content']//span[contains(., 'too long')]";
        driver.query(By::XPath(last_color)).single().await?;
        assert_screenshots(&driver, "session-page-files", 0).await
    })
    .await
}

#[tokio::test]
async fn session_page_with_open_steps() -> Result<(), BrowserTestError> {
    let address = serve_gallery().await;

    run_browser_test(open_browser(), |driver| async move {
        driver.goto(format!("{address}?session-page")).await?;

        for line in ["session-steps", "session-step"] {
            let lines = driver.query(By::Testid(line));
            for line in lines.all_from_selector_required().await? {
                // The pinned prompt can cover it.
                line.scroll_into_view().await?;
                line.click().await?;
            }
        }
        // Higher than the page, so that every step is in the pictures.
        assert_screenshots(&driver, "session-page-open", 3000).await
    })
    .await
}

#[tokio::test]
async fn session_page_keeps_the_prompt_of_the_visible_answer_under_its_header()
-> Result<(), BrowserTestError> {
    let address = serve_gallery().await;

    run_browser_test(open_browser(), |driver| async move {
        // So low that the short answer to the last prompt fills the screen.
        driver
            .cdp()
            .emulation()
            .set_device_metrics_override(320, 160, 1.0, true)
            .await?;
        driver.goto(format!("{address}?session-page")).await?;

        let history = driver.query(By::Testid("session-history")).single().await?;
        let prompts = driver.query(By::Testid("session-prompt"));
        let prompts = prompts.all_from_selector_required().await?;
        let texts = driver.find_all(By::Testid("session-text")).await?;
        let last_error = driver.query(By::Testid("session-error")).single().await?;

        for (part, pinned_index) in [(&last_error, 2), (&texts[1], 0)] {
            part.scroll_into_view().await?;
            let mut rects = Vec::new();
            for prompt in &prompts {
                rects.push(prompt.rect().await?);
            }
            assert_eq!(rects[pinned_index].y, history.rect().await?.y);
            assert!(
                rects.is_sorted_by(|upper, lower| upper.y + upper.height <= lower.y),
                "prompts overlap: {rects:?}"
            );
        }
        Ok(())
    })
    .await
}

#[tokio::test]
async fn session_page_shows_an_answer_from_before_the_first_prompt() -> Result<(), BrowserTestError>
{
    let address = serve_gallery().await;

    run_browser_test(open_browser(), |driver| async move {
        driver.goto(format!("{address}?session-page")).await?;

        let texts = driver.query(By::Testid("session-text"));
        let text = &texts.all_from_selector_required().await?[0];
        let prompt = &driver.find_all(By::Testid("session-prompt")).await?[0];
        text.scroll_into_view().await?;

        let text = text.rect().await?;
        let prompt = prompt.rect().await?;
        assert!(
            text.y + text.height <= prompt.y,
            "{text:?} isn't above {prompt:?}"
        );
        Ok(())
    })
    .await
}

#[tokio::test]
async fn session_page_shows_a_focused_step_below_the_pinned_prompt() -> Result<(), BrowserTestError>
{
    let address = serve_gallery().await;

    run_browser_test(open_browser(), |driver| async move {
        driver
            .cdp()
            .emulation()
            .set_device_metrics_override(320, 256, 1.0, true)
            .await?;
        driver.goto(format!("{address}?session-page")).await?;

        let history = driver.query(By::Testid("session-history")).single().await?;
        let step = driver.query(By::Testid("session-steps")).first().await?;
        let prompt = driver.query(By::Testid("session-prompt")).first().await?;
        // Behind the prompt, because the browser scrolls to a step outside the window in any case.
        let script = "arguments[0].scrollBy(0, arguments[1].getBoundingClientRect().top - 100);";
        let arguments = vec![history.to_json()?, step.to_json()?];
        driver.execute(script, arguments).await?;
        step.focus().await?;

        let step = step.rect().await?;
        let prompt = prompt.rect().await?;
        assert!(
            prompt.y + prompt.height <= step.y,
            "{prompt:?} covers {step:?}"
        );
        Ok(())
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
