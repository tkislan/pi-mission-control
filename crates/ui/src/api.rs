//! The browser keeps the cookie that signs these requests in.

use dioxus::prelude::error;
use gloo_net::Error;
use gloo_net::http::{Request, RequestBuilder, Response};
use protocol::{
    Credentials, DirectoryListing, Host, SessionList, SessionSummary, SessionTranscript, SignedIn,
};
use ui::{session_path, sessions_path};

/// What the statuses of a request mean for the user, as far as that depends on the request.
type Messages = [(u16, &'static str)];

const SESSION_MESSAGES: &Messages = &[
    (404, "The host doesn't have this session."),
    (413, "This session is too long to show."),
];

const FOLDER_MESSAGES: &Messages = &[
    (403, "The host isn't allowed to read this folder."),
    (404, "The host doesn't have this folder."),
    (409, "This isn't a folder."),
];

const FILE_MESSAGES: &Messages = &[
    (403, "The host isn't allowed to read this file."),
    (404, "The host doesn't have this file."),
    (409, "This is a folder or a device, not a file."),
    (413, "This file is larger than 2 MiB."),
];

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
    Ok(get("/hosts", &[]).await?.json().await?)
}

pub async fn sessions(host: &str) -> Result<Vec<SessionSummary>, Failure> {
    let response = get(&sessions_path(host), SESSION_MESSAGES).await?;
    let list: SessionList = response.json().await?;
    Ok(list.sessions)
}

pub async fn transcript(host: &str, id: &str) -> Result<SessionTranscript, Failure> {
    let response = get(&session_path(host, id), SESSION_MESSAGES).await?;
    Ok(response.json().await?)
}

/// Lists a folder of a host, in no particular order.
pub async fn directory(host: &str, path: &str) -> Result<DirectoryListing, Failure> {
    let request = Request::get(&format!("/api/hosts/{host}/directory")).query([("path", path)]);
    Ok(send(request, FOLDER_MESSAGES).await?.json().await?)
}

/// Reads a file of a host, and fails if it isn't text.
pub async fn file_text(host: &str, path: &str) -> Result<String, Failure> {
    let request = Request::get(&format!("/api/hosts/{host}/file")).query([("path", path)]);
    let content = send(request, FILE_MESSAGES).await?.binary().await?;
    match String::from_utf8(content) {
        Ok(text) if !text.contains('\0') => Ok(text),
        _ => Err(Failure::Message("This file isn't text.")),
    }
}

async fn get(path: &str, messages: &Messages) -> Result<Response, Failure> {
    send(Request::get(&format!("/api{path}")), messages).await
}

async fn send(request: RequestBuilder, messages: &Messages) -> Result<Response, Failure> {
    let response = request.send().await?;
    let status = response.status();
    match status {
        200 => return Ok(response),
        401 => return Err(Failure::SignedOut),
        503 => return Err(Failure::Message("This host isn't connected.")),
        _ => {}
    }
    match messages.iter().find(|(known, _)| *known == status) {
        Some((_, message)) => Err(Failure::Message(message)),
        None => Err(Error::GlooError(format!("the server answered {status}")).into()),
    }
}
