use std::fmt::{self, Display, Formatter};

use dioxus::prelude::*;

use crate::session_path;

/// What the web UI's URL says. `Display` writes that URL.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UrlState {
    /// `None` at `/`.
    pub session: Option<OpenSession>,
    pub panels: Panels,
}

/// The session that a page's URL opens.
#[derive(Debug, Clone, PartialEq)]
pub struct OpenSession {
    pub host: String,
    pub id: String,
}

/// Which side panels a page's URL opens or closes.
///
/// `None` leaves it to the width of the window, except that the left one is open at `/`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Panels {
    pub left: Option<bool>,
    pub right: Option<bool>,
}

/// The state that the [`Workspace`](crate::Workspace) around a component got from the app.
pub(crate) fn use_url_state() -> ReadSignal<UrlState> {
    use_context()
}

impl UrlState {
    /// The URL that opens a session, and closes the list where it would cover the session.
    pub(crate) fn session_url(&self, host: &str, id: &str) -> String {
        let url_state = Self {
            session: Some(OpenSession {
                host: host.to_owned(),
                id: id.to_owned(),
            }),
            panels: Panels {
                left: None,
                ..self.panels
            },
        };
        url_state.to_string()
    }
}

impl Display for UrlState {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match &self.session {
            Some(OpenSession { host, id }) => f.write_str(&session_path(host, id))?,
            None => f.write_str("/")?,
        }
        // With a bare `?`, the router doesn't see that a link leads to the page that is open.
        if self.panels == Panels::default() {
            return Ok(());
        }
        write!(f, "?{}", self.panels)
    }
}

impl From<&str> for Panels {
    /// Ignores every part of the query that it doesn't know.
    fn from(query: &str) -> Self {
        let mut panels = Self::default();
        for part in query.split('&') {
            match part {
                "left=open" => panels.left = Some(true),
                "left=closed" => panels.left = Some(false),
                "right=open" => panels.right = Some(true),
                "right=closed" => panels.right = Some(false),
                _ => {}
            }
        }
        panels
    }
}

impl Display for Panels {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let left = self
            .left
            .map(|is_open| if is_open { "left=open" } else { "left=closed" });
        let right = self.right.map(|is_open| {
            if is_open {
                "right=open"
            } else {
                "right=closed"
            }
        });
        let parts: Vec<_> = left.into_iter().chain(right).collect();
        f.write_str(&parts.join("&"))
    }
}

#[cfg(test)]
#[path = "url_state_tests.rs"]
mod tests;
