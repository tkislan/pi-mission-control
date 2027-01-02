//! The web UI's screens and the components they are made of.

mod files;
mod pages;
mod panels;
mod session;
mod styles;
mod url_state;

#[doc(inline)]
pub use files::{FileBrowser, FileLink, FileText, Folder};
#[doc(inline)]
pub use pages::{HomePage, LoginPage, SessionPage};
#[doc(inline)]
pub use panels::Workspace;
#[doc(inline)]
pub use session::{HostCard, SessionDetails, SessionList};
#[doc(inline)]
pub use styles::Styles;
#[doc(inline)]
pub use url_state::{OpenSession, Panels, Tab, UrlState};

/// The path of a host's sessions in the server's API, without `/api`.
#[must_use]
pub fn sessions_path(host: &str) -> String {
    format!("/hosts/{host}/sessions")
}

/// The path of a session's page, and of its transcript in the server's API, without `/api`.
#[must_use]
pub fn session_path(host: &str, id: &str) -> String {
    format!("{}/{id}", sessions_path(host))
}

/// The path of a terminal's page, and of its WebSocket in the server's API, without `/api`.
#[must_use]
pub fn terminal_path(host: &str, id: &str) -> String {
    format!("/hosts/{host}/terminals/{id}")
}
