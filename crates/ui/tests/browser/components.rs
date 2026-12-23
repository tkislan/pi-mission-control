use thirtyfour::prelude::*;
use thirtyfour::testing::{BrowserTestError, run_browser_test};

use crate::harness::{assert_screenshot, open_browser, serve_build, use_phone_size};

#[tokio::test]
async fn login_page_on_a_phone() -> Result<(), BrowserTestError> {
    let address = serve_build("gallery").await;

    run_browser_test(open_browser(), |driver| async move {
        use_phone_size(&driver).await?;

        driver.goto(format!("{address}?login-page")).await?;

        driver.query(By::Tag("form")).single().await?;
        assert_screenshot(&driver, "login-page").await
    })
    .await
}
