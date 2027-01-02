use std::fmt::{self, Display, Formatter, Write};

use dioxus::prelude::*;

use crate::session_path;

/// Starts the name of every part of the query that belongs to the **Files** tab.
const FILES_PREFIX: &str = "files_";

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
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Panels {
    /// `None` leaves it to the width of the window, except that the left panel is open at `/`.
    pub left: Option<bool>,
    /// The tab that the right panel shows. `None` hides the panel.
    pub right: Option<Tab>,
    /// The path of the open file on the session's host.
    pub file: Option<String>,
}

/// A part of the right side panel, which shows one at a time.
#[derive(Debug, Clone, PartialEq)]
pub enum Tab {
    Details,
    Files,
    /// The terminal with this ID on the session's host.
    Terminal(String),
}

/// The state that the [`Workspace`](crate::Workspace) around a component got from the app.
pub(crate) fn use_url_state() -> ReadSignal<UrlState> {
    use_context()
}

impl UrlState {
    /// The URL that opens a session, and closes the list where it would cover the session.
    pub(crate) fn session_url(&self, host: &str, id: &str) -> String {
        let is_same_host = self.session.as_ref().is_some_and(|open| open.host == host);
        let right = match &self.panels.right {
            Some(Tab::Terminal(_)) if !is_same_host => Some(Tab::Details),
            right => right.clone(),
        };
        let url_state = Self {
            session: Some(OpenSession {
                host: host.to_owned(),
                id: id.to_owned(),
            }),
            panels: Panels {
                left: None,
                right,
                file: self.panels.file.clone().filter(|_| is_same_host),
            },
        };
        url_state.to_string()
    }

    pub(crate) fn tab_url(&self, tab: Tab) -> String {
        self.right_panel_url(tab, self.panels.file.clone())
    }

    pub(crate) fn file_url(&self, path: &str) -> String {
        self.right_panel_url(Tab::Files, Some(path.to_owned()))
    }

    pub(crate) fn tree_url(&self) -> String {
        self.right_panel_url(Tab::Files, None)
    }

    fn right_panel_url(&self, tab: Tab, file: Option<String>) -> String {
        let url_state = Self {
            session: self.session.clone(),
            panels: Panels {
                left: self.panels.left,
                right: Some(tab),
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
        self.right.clone().unwrap_or(Tab::Details)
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
    /// The router has already decoded `query`, so a `&` after `files_file=` can be part of the path.
    fn from(query: &str) -> Self {
        let mut panels = Self::default();
        let mut rest = query;
        while !rest.is_empty() {
            let files_part = rest.strip_prefix(FILES_PREFIX);
            if let Some(path) = files_part.and_then(|part| part.strip_prefix("file=")) {
                panels.file = Some(path.to_owned());
                break;
            }
            let (part, next) = rest.split_once('&').unwrap_or((rest, ""));
            match part {
                "left=open" => panels.left = Some(true),
                "left=closed" => panels.left = Some(false),
                "right=details" => panels.right = Some(Tab::Details),
                "right=files" => panels.right = Some(Tab::Files),
                _ if let Some(id) = part.strip_prefix("right=terminal/") => {
                    panels.right = Some(Tab::Terminal(id.to_owned()));
                }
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
        let right = self.right.as_ref().map(|right| match right {
            Tab::Details => "right=details".to_owned(),
            Tab::Files => "right=files".to_owned(),
            Tab::Terminal(id) => format!("right=terminal/{}", encode(id)),
        });
        let left = left.map(str::to_owned);
        let parts: Vec<_> = left.into_iter().chain(right).collect();
        f.write_str(&parts.join("&"))?;

        let Some(path) = &self.file else {
            return Ok(());
        };
        if !parts.is_empty() {
            f.write_char('&')?;
        }
        write!(f, "{FILES_PREFIX}file={}", encode(path))
    }
}

// The router and the browser would each encode only some characters, and a link that differs from the
// browser's URL adds a history entry with every click.
fn encode(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"/.-_".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            write!(encoded, "%{byte:02X}").expect("writing to a string can't fail");
        }
    }
    encoded
}

#[cfg(test)]
#[path = "url_state_tests.rs"]
mod tests;
