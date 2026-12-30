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
        assert_screenshots(&driver, "session-page-open", 2500).await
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
            .set_device_metrics_override(320, 200, 1.0, true)
            .await?;
        driver.goto(format!("{address}?session-page")).await?;

        let header = driver.query(By::Testid("session-header")).single().await?;
        let prompts = driver.query(By::Testid("session-prompt"));
        let prompts = prompts.all_from_selector_required().await?;
        let texts = driver.find_all(By::Testid("session-text")).await?;
        let last_error = driver.query(By::Testid("session-error")).single().await?;

        for (part, prompt) in [(&last_error, &prompts[1]), (&texts[1], &prompts[0])] {
            part.scroll_into_view().await?;
            let header = header.rect().await?;
            assert_eq!(prompt.rect().await?.y, header.y + header.height);
            let first = prompts[0].rect().await?;
            let last = prompts[1].rect().await?;
            assert!(
                first.y + first.height <= last.y,
                "{first:?} overlaps {last:?}"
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
            .set_device_metrics_override(320, 480, 1.0, true)
            .await?;
        driver.goto(format!("{address}?session-page")).await?;

        let step = driver.query(By::Testid("session-steps")).first().await?;
        let prompt = driver.query(By::Testid("session-prompt")).first().await?;
        // Behind the prompt, because the browser scrolls to a step outside the window in any case.
        let script = "scrollBy(0, arguments[0].getBoundingClientRect().top - 100);";
        driver.execute(script, vec![step.to_json()?]).await?;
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
