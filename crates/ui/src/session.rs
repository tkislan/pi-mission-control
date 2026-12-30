use dioxus::prelude::*;
use protocol::{SessionTranscript, TranscriptEntry};

use crate::transcript::transcript_view;

/// One session of a host, opened at its end.
///
/// `transcript` is `None` while it is loading, and a message if it can't be shown.
#[component]
pub fn SessionPage(
    host: String,
    transcript: Option<Result<SessionTranscript, &'static str>>,
) -> Element {
    let (title, is_running) = match &transcript {
        Some(Ok(transcript)) => (first_prompt(transcript), transcript.running),
        _ => (None, false),
    };
    let title = title.unwrap_or("Session");

    rsx! {
        div { "data-testid": "session-page", class: "flex min-h-dvh flex-col",
            header { "data-testid": "session-header", class: "sticky top-0 z-10 navbar gap-2 bg-base-200 px-4",
                Link {
                    "data-testid": "session-back",
                    class: "btn btn-square btn-ghost",
                    "aria-label": "Back to the sessions",
                    to: "/",
                    "←"
                }
                div { class: "min-w-0 flex-1",
                    h1 { class: "truncate font-bold", "{title}" }
                    p { class: "truncate text-sm opacity-70", "{host}" }
                }
                if is_running {
                    span { class: "badge badge-soft badge-info", "Running" }
                }
            }
            main { class: "mx-auto flex w-full max-w-3xl flex-1 flex-col gap-4 p-4",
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

fn first_prompt(transcript: &SessionTranscript) -> Option<&str> {
    transcript.entries.iter().find_map(|entry| match entry {
        TranscriptEntry::User { text, .. } if !text.trim().is_empty() => Some(text.as_str()),
        _ => None,
    })
}
