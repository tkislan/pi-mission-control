use thirtyfour::prelude::*;
use thirtyfour::testing::{BrowserTestError, run_browser_test};

use crate::harness::{open_browser, serve_build};

#[tokio::test]
async fn login_keeps_the_password_out_of_the_address() -> Result<(), BrowserTestError> {
    let address = serve_build("ui").await;

    run_browser_test(open_browser(), |driver| async move {
        driver.goto(&address).await?;
        let username = driver.query(By::Testid("login-username")).single().await?;
        username.send_keys("someone").await?;
        let password = driver.query(By::Testid("login-password")).single().await?;
        assert_eq!(password.attr("type").await?.as_deref(), Some("password"));
        password.send_keys("some-password").await?;

        driver
            .query(By::Testid("login-button"))
            .single()
            .await?
            .click()
            .await?;

        assert_eq!(driver.current_url().await?.as_str(), address);
        Ok(())
    })
    .await
}
