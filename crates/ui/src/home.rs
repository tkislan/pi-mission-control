use dioxus::prelude::*;
use protocol::SessionSummary;

use crate::panels::{MiddleHeader, Side, SideHeader};
use crate::{Panels, session_path};

/// What the middle of the workspace shows while no session is open.
#[component]
pub fn HomePage(panels: Panels) -> Element {
    rsx! {
        div { "data-testid": "home-page", class: "flex min-h-0 flex-1 flex-col",
            MiddleHeader { panels }
            main { class: "flex flex-1 items-center justify-center p-4 opacity-70", "Choose a session" }
        }
    }
}

/// The left side panel, with a [`HostCard`] for each host in `children`.
#[component]
pub fn SessionList(panels: Panels, username: String, children: Element) -> Element {
    rsx! {
        SideHeader { side: Side::Left, panels,
            div { class: "min-w-0",
                h1 { class: "truncate font-bold", "Pi Mission Control" }
                p { "data-testid": "home-username", class: "truncate text-sm opacity-70", "{username}" }
            }
        }
        nav { class: "flex flex-1 flex-col gap-6 overflow-y-auto p-4", {children} }
    }
}

/// A host's name and links to its sessions.
///
/// `sessions` is `None` while they are loading, and a message if they can't be shown.
#[component]
pub fn HostCard(
    panels: Panels,
    name: String,
    sessions: Option<Result<Vec<SessionSummary>, &'static str>>,
) -> Element {
    // On a phone, the list covers the session that a link opens.
    let panels = Panels {
        left: None,
        ..panels
    };
    let sessions = match sessions {
        None => Err("Loading…"),
        Some(Ok(sessions)) if sessions.is_empty() => Err("No sessions yet"),
        Some(sessions) => sessions,
    };

    rsx! {
        section { "data-testid": "home-host", class: "flex flex-col gap-2",
            h2 { class: "truncate font-semibold", "{name}" }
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
                                    to: panels.url(&session_path(&name, &session.id)),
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
