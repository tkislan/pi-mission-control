use dioxus::prelude::*;
use protocol::SessionSummary;

use super::running::Running;
use crate::url_state::use_url_state;

/// A host's name and links to its sessions.
///
/// `sessions` is `None` while they are loading, and a message if they can't be shown.
#[component]
pub fn HostCard(
    name: String,
    sessions: Option<Result<Vec<SessionSummary>, &'static str>>,
) -> Element {
    let url_state = use_url_state();
    let sessions = match sessions {
        None => Err("Loading…"),
        Some(Ok(sessions)) if sessions.is_empty() => Err("No sessions yet"),
        Some(sessions) => sessions,
    };

    rsx! {
        section { "data-testid": "home-host", class: "flex flex-col",
            h2 { class: "truncate px-2 py-1 opacity-70", "{name}" }
            match sessions {
                Err(message) => rsx! {
                    p { class: "px-2 py-1 text-sm opacity-70", "{message}" }
                },
                Ok(sessions) => rsx! {
                    ul {
                        for session in sessions {
                            li { key: "{session.id}",
                                Link {
                                    "data-testid": "home-session",
                                    class: "flex min-h-11 items-center gap-2 rounded-field px-2 hover:bg-base-content/5 md:min-h-9",
                                    to: url_state.read().session_url(&name, &session.id),
                                    span { class: "min-w-0 flex-1 truncate", "{session.title}" }
                                    if session.running {
                                        Running {}
                                    }
                                }
                            }
                        }
                    }
                },
            }
        }
    }
}
