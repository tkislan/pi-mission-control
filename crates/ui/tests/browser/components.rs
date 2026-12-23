use thirtyfour::prelude::*;
use thirtyfour::testing::{BrowserTestError, run_browser_test};

use crate::harness::{assert_screenshots, open_browser, serve_build};

#[tokio::test]
async fn login_page() -> Result<(), BrowserTestError> {
    let address = serve_build("gallery").await;

    run_browser_test(open_browser(), |driver| async move {
        driver.goto(format!("{address}?login-page")).await?;

        driver.query(By::Testid("login-form")).single().await?;
        assert_screenshots(&driver, "login-page").await
    })
    .await
}
