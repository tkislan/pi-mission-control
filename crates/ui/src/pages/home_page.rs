use dioxus::prelude::*;

use crate::panels::{MiddleHeader, PAGE};

/// What the middle of the workspace shows while no session is open.
#[component]
pub fn HomePage() -> Element {
    rsx! {
        div { "data-testid": "home-page", class: "flex min-h-0 flex-1 flex-col",
            MiddleHeader {}
            main { class: "flex flex-1 items-center justify-center p-4 text-base-content/70 {PAGE}",
                "Choose a session"
            }
        }
    }
}
