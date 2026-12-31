use dioxus::prelude::*;
use protocol::GitStatus;

use crate::panels::{PanelButton, Side, use_panel_state};

/// What the right side panel shows: the git status of the open session's host.
///
/// `git_status` is `Ok(None)` without a git repository, and a message if there is no status to show.
#[component]
pub fn SessionDetails(git_status: Result<Option<GitStatus>, &'static str>) -> Element {
    let panel_state = use_panel_state();

    rsx! {
        header { class: "navbar bg-base-200",
            h2 { class: "min-w-0 flex-1 truncate px-2 font-bold", "Details" }
            PanelButton {
                test_id: "panel-right-hide",
                label: "Hide details",
                side: Side::Right,
                onclick: move |_| panel_state.close(Side::Right),
            }
        }
        div { class: "flex-1 overflow-y-auto p-4 wrap-anywhere",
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
        }
    }
}

fn short_commit(commit: &str) -> Element {
    rsx! {
        span { class: "font-mono text-sm opacity-70", "{commit:.7}" }
    }
}
