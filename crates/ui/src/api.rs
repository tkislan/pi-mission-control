//! The browser keeps the cookie that signs these requests in.

use dioxus::prelude::error;
use gloo_net::Error;
use gloo_net::http::{Request, Response};
use protocol::{Credentials, Host, SessionList, SessionSummary, SessionTranscript, SignedIn};
use ui::{session_path, sessions_path};

pub enum Failure {
    SignedOut,
    Message(&'static str),
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        error!("a request failed: {error}");
        Self::Message("Something went wrong. Try again.")
    }
}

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

pub async fn hosts() -> Result<Vec<Host>, Failure> {
    Ok(get("/hosts").await?.json().await?)
}

pub async fn sessions(host: &str) -> Result<Vec<SessionSummary>, Failure> {
    let list: SessionList = get(&sessions_path(host)).await?.json().await?;
    Ok(list.sessions)
}

pub async fn transcript(host: &str, id: &str) -> Result<SessionTranscript, Failure> {
    Ok(get(&session_path(host, id)).await?.json().await?)
}

async fn get(path: &str) -> Result<Response, Failure> {
    let response = Request::get(&format!("/api{path}")).send().await?;
    match response.status() {
        200 => Ok(response),
        401 => Err(Failure::SignedOut),
        404 => Err(Failure::Message("The host doesn't have this session.")),
        413 => Err(Failure::Message("This session is too long to show.")),
        503 => Err(Failure::Message("This host isn't connected.")),
        status => Err(Error::GlooError(format!("the server answered {status}")).into()),
    }
}
