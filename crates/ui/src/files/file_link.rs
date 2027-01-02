use dioxus::prelude::*;

use super::TreeVisibility;
use crate::url_state::use_url_state;

/// A file in the tree, as a link that opens it. Panics outside a [`FileBrowser`](crate::FileBrowser).
#[component]
pub fn FileLink(name: String, path: String) -> Element {
    let url_state = use_url_state();
    let TreeVisibility(mut tree_visibility) = use_context();
    let background = if url_state.read().panels.file.as_ref() == Some(&path) {
        "bg-base-content/10"
    } else {
        "hover:bg-base-content/5"
    };

    rsx! {
        li {
            Link {
                "data-testid": "files-file",
                class: "flex min-h-11 items-center rounded-field pr-2 pl-6 {background} md:min-h-9",
                to: url_state.read().file_url(&path),
                // A click on the open file doesn't change the URL, but still has to show the file.
                onclick: move |_| tree_visibility.set(None),
                span { class: "truncate", "{name}" }
            }
        }
    }
}
