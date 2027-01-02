use dioxus::prelude::*;
use protocol::SessionSummary;

use crate::terminal_path;
use crate::url_state::use_url_state;

/// A host's name and links to its sessions and terminals.
///
/// `sessions` is `None` while they are loading, and a message if they can't be shown. `terminals` is `None`
/// when none can be opened.
#[component]
pub fn HostCard(
    name: String,
    sessions: Option<Result<Vec<SessionSummary>, &'static str>>,
    terminals: Option<Vec<String>>,
) -> Element {
    let url_state = use_url_state();
    let sessions = match sessions {
        None => Err("Loading…"),
        Some(Ok(sessions)) if sessions.is_empty() => Err("No sessions yet"),
        Some(sessions) => sessions,
    };

    rsx! {
        section { "data-testid": "home-host", class: "flex flex-col gap-2",
            h2 { class: "truncate font-semibold", "{name}" }
            if let Some(terminals) = terminals {
                div { class: "flex flex-wrap gap-2",
                    for id in &terminals {
                        Link {
                            key: "{id}",
                            "data-testid": "home-terminal",
                            class: "btn btn-sm",
                            to: terminal_path(&name, id),
                            "Terminal {id}"
                        }
                    }
                    Link {
                        "data-testid": "home-new-terminal",
                        class: "btn btn-outline btn-sm",
                        to: terminal_path(&name, "new"),
                        "New terminal"
                    }
                }
            }
            match sessions {
                Err(message) => rsx! {
                    p { class: "opacity-70", "{message}" }
                },
                Ok(sessions) => rsx! {
                    ul { class: "overflow-hidden rounded-box border border-base-300",
                        for session in sessions {
                            li {
                                key: "{session.id}",
                                class: "border-base-300 not-first:border-t",
                                Link {
                                    "data-testid": "home-session",
                                    class: "flex min-h-11 items-center gap-2 px-3 py-2 hover:bg-base-200",
                                    to: url_state.read().session_url(&name, &session.id),
                                    span { class: "min-w-0 flex-1 truncate", "{session.title}" }
                                    if session.running {
                                        span { class: "badge badge-soft badge-info", "Running" }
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
