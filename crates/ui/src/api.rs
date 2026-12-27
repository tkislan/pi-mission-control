//! The browser keeps the cookie that signs these requests in.

use gloo_net::Error;
use gloo_net::http::{Request, Response};
use protocol::{Credentials, SignedIn};

pub async fn me() -> Result<Option<SignedIn>, Error> {
    read(&Request::get("/api/me").send().await?).await
}

pub async fn sign_in(credentials: &Credentials) -> Result<Option<SignedIn>, Error> {
    read(
        &Request::post("/api/sign-in")
            .json(credentials)?
            .send()
            .await?,
    )
    .await
}

async fn read(response: &Response) -> Result<Option<SignedIn>, Error> {
    match response.status() {
        200 => response.json().await.map(Some),
        // 422 is for a username or a password in the wrong format.
        401 | 422 => Ok(None),
        status => Err(Error::GlooError(format!("the server answered {status}"))),
    }
}
