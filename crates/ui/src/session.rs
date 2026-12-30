use dioxus::prelude::*;
use protocol::{GitStatus, SessionTranscript, TranscriptEntry};

use crate::Panels;
use crate::panels::{MiddleHeader, Side, SideHeader};
use crate::transcript::transcript_view;

/// One session of a host, opened at its end.
///
/// `transcript` is `None` while it is loading, and a message if it can't be shown.
#[component]
pub fn SessionPage(
    panels: Panels,
    host: String,
    transcript: Option<Result<SessionTranscript, &'static str>>,
) -> Element {
    let (title, is_running) = match &transcript {
        Some(Ok(transcript)) => (first_prompt(transcript), transcript.running),
        _ => (None, false),
    };
    let title = title.unwrap_or("Session");

    rsx! {
        div { "data-testid": "session-page", class: "flex min-h-0 flex-1 flex-col",
            MiddleHeader { panels,
                div { class: "min-w-0 flex-1",
                    h1 { class: "truncate font-bold", "{title}" }
                    p { class: "truncate text-sm opacity-70", "{host}" }
                }
                if is_running {
                    span { class: "badge badge-soft badge-info", "Running" }
                }
            }
            main { "data-testid": "session-history", class: "flex-1 overflow-y-auto",
                div { class: "mx-auto flex max-w-3xl flex-col gap-4 p-4",
                    match &transcript {
                        None => rsx! {
                            p { class: "opacity-70", "Loading…" }
                        },
                        Some(Err(message)) => rsx! {
                            div { "data-testid": "session-load-error", class: "alert alert-error", role: "alert", "{message}" }
                        },
                        Some(Ok(transcript)) => rsx! {
                            {transcript_view(&transcript.entries)}
                            div {
                                onmounted: async |end: MountedEvent| {
                                    if let Err(error) = end.scroll_to(ScrollBehavior::Instant).await {
                                        error!("can't scroll to the end of the session: {error}");
                                    }
                                },
                            }
                        },
                    }
                }
            }
        }
    }
}

/// The right side panel, with the git status of the open session's host.
///
/// `git_status` is `None` while no session is open, and a message if it can't be shown.
#[component]
pub fn SessionDetails(
    panels: Panels,
    git_status: Option<Result<Option<GitStatus>, &'static str>>,
) -> Element {
    rsx! {
        SideHeader { side: Side::Right, panels,
            h2 { class: "truncate font-bold", "Details" }
        }
        div { class: "flex-1 overflow-y-auto p-4 wrap-anywhere",
            if let Some(git_status) = git_status {
                p { "data-testid": "details-git-status",
                    match git_status {
                        Err(message) => rsx! {
                            span { class: "opacity-70", "{message}" }
                        },
                        Ok(None) => rsx! { "No git repository" },
                        Ok(Some(GitStatus::Unborn)) => rsx! { "No commit yet" },
                        Ok(Some(GitStatus::Detached { commit })) => rsx! {
                            "Detached at "
                            {short_commit(&commit)}
                        },
                        Ok(Some(GitStatus::Branch { branch, commit })) => rsx! {
                            "{branch} "
                            {short_commit(&commit)}
                        },
                    }
                }
            } else {
                p { class: "opacity-70", "Open a session to see its details" }
            }
        }
    }
}

fn short_commit(commit: &str) -> Element {
    rsx! {
        span { class: "font-mono text-sm opacity-70", "{commit:.7}" }
    }
}

fn first_prompt(transcript: &SessionTranscript) -> Option<&str> {
    transcript.entries.iter().find_map(|entry| match entry {
        TranscriptEntry::User { text, .. } if !text.trim().is_empty() => Some(text.as_str()),
        _ => None,
    })
}
