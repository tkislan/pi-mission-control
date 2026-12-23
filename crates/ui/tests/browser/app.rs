use thirtyfour::prelude::*;
use thirtyfour::testing::{BrowserTestError, run_browser_test};

use crate::harness::{open_browser, serve_build};

#[tokio::test]
async fn login_keeps_the_password_out_of_the_address() -> Result<(), BrowserTestError> {
    let address = serve_build("ui").await;

    run_browser_test(open_browser(), |driver| async move {
        driver.goto(&address).await?;
        let username = driver.query(By::Name("username")).single().await?;
        username.send_keys("someone").await?;
        let password = driver
            .query(By::Css("input[name=password][type=password]"))
            .single()
            .await?;
        password.send_keys("some-password").await?;

        driver
            .query(By::Tag("button"))
            .with_text("Login")
            .single()
            .await?
            .click()
            .await?;

        assert_eq!(driver.current_url().await?.as_str(), address);
        Ok(())
    })
    .await
}
