use dioxus::prelude::*;
use protocol::SessionSummary;

use crate::session_path;

/// What a user sees after signing in.
#[component]
pub fn HomePage(username: String, children: Element) -> Element {
    rsx! {
        div { "data-testid": "home-page", class: "flex min-h-dvh flex-col",
            header { class: "navbar justify-between gap-4 bg-base-200 px-4",
                h1 { class: "shrink-0 text-lg font-bold", "Pi Mission Control" }
                span { "data-testid": "home-username", class: "truncate", "{username}" }
            }
            main { class: "mx-auto flex w-full max-w-3xl flex-1 flex-col gap-6 p-4", {children} }
        }
    }
}

/// A host's name and links to its sessions.
///
/// `sessions` is `None` while they are loading, and a message if they can't be shown.
#[component]
pub fn HostCard(
    name: String,
    sessions: Option<Result<Vec<SessionSummary>, &'static str>>,
) -> Element {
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
                                    to: session_path(&name, &session.id),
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
