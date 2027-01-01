use std::fmt::{self, Display, Formatter, Write};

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

/// Which side panels a page's URL opens or closes, and which file it opens.
///
/// A panel that is `None` is left to the width of the window, except that the left one is open at `/`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Panels {
    pub left: Option<bool>,
    pub right: Option<RightPanelState>,
    /// The path of the open file on the session's host.
    pub file: Option<String>,
}

/// What a page's URL says about the right side panel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RightPanelState {
    Open(Tab),
    Closed,
}

/// A part of the right side panel, which shows one at a time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tab {
    Details,
    Files,
}

/// The state that the [`Workspace`](crate::Workspace) around a component got from the app.
pub(crate) fn use_url_state() -> ReadSignal<UrlState> {
    use_context()
}

impl UrlState {
    /// The URL that opens a session, and closes the list where it would cover the session.
    ///
    /// It keeps the open file only for a session of the same host.
    pub(crate) fn session_url(&self, host: &str, id: &str) -> String {
        let is_same_host = self.session.as_ref().is_some_and(|open| open.host == host);
        let url_state = Self {
            session: Some(OpenSession {
                host: host.to_owned(),
                id: id.to_owned(),
            }),
            panels: Panels {
                left: None,
                right: self.panels.right,
                file: self.panels.file.clone().filter(|_| is_same_host),
            },
        };
        url_state.to_string()
    }

    /// The URL that shows a tab of the right panel, and keeps the open file.
    pub(crate) fn tab_url(&self, tab: Tab) -> String {
        self.right_panel_url(tab, self.panels.file.clone())
    }

    /// The URL that opens a file of the session's host.
    #[expect(dead_code, reason = "the file browser isn't there yet")]
    pub(crate) fn file_url(&self, path: &str) -> String {
        self.right_panel_url(Tab::Files, Some(path.to_owned()))
    }

    /// The URL that shows the host's folders without an open file.
    #[expect(dead_code, reason = "the file browser isn't there yet")]
    pub(crate) fn tree_url(&self) -> String {
        self.right_panel_url(Tab::Files, None)
    }

    fn right_panel_url(&self, tab: Tab, file: Option<String>) -> String {
        let url_state = Self {
            session: self.session.clone(),
            panels: Panels {
                left: self.panels.left,
                right: Some(RightPanelState::Open(tab)),
                file,
            },
        };
        url_state.to_string()
    }
}

impl Panels {
    /// The tab that the right side panel shows, or would show if it were visible.
    #[must_use]
    pub fn tab(&self) -> Tab {
        match self.right {
            Some(RightPanelState::Open(tab)) => tab,
            _ if self.file.is_some() => Tab::Files,
            _ => Tab::Details,
        }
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
    ///
    /// The router has already decoded `query`, so a `&` after `file=` can be part of the path.
    fn from(query: &str) -> Self {
        let mut panels = Self::default();
        let mut rest = query;
        while !rest.is_empty() {
            if let Some(path) = rest.strip_prefix("file=") {
                panels.file = Some(path.to_owned());
                break;
            }
            let (part, next) = rest.split_once('&').unwrap_or((rest, ""));
            match part {
                "left=open" => panels.left = Some(true),
                "left=closed" => panels.left = Some(false),
                "right=details" => panels.right = Some(RightPanelState::Open(Tab::Details)),
                "right=files" => panels.right = Some(RightPanelState::Open(Tab::Files)),
                "right=closed" => panels.right = Some(RightPanelState::Closed),
                _ => {}
            }
            rest = next;
        }
        panels
    }
}

impl Display for Panels {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let left = self
            .left
            .map(|is_open| if is_open { "left=open" } else { "left=closed" });
        let right = self.right.map(|right| match right {
            RightPanelState::Open(Tab::Details) => "right=details",
            RightPanelState::Open(Tab::Files) => "right=files",
            RightPanelState::Closed => "right=closed",
        });
        let file = self.file.as_ref().map(|_| "file=");
        let parts: Vec<_> = left.into_iter().chain(right).chain(file).collect();
        f.write_str(&parts.join("&"))?;

        // The router and the browser would each encode only some of these bytes, and a link that differs
        // from the browser's URL adds a history entry with every click.
        for byte in self.file.iter().flat_map(|path| path.bytes()) {
            if byte.is_ascii_alphanumeric() || b"/.-_".contains(&byte) {
                f.write_char(char::from(byte))?;
            } else {
                write!(f, "%{byte:02X}")?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "url_state_tests.rs"]
mod tests;
