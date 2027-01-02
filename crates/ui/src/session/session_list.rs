use dioxus::prelude::*;

use crate::panels::{PanelButton, Side, use_panel_state};

/// What the left side panel shows: the user, and `children`, which are a
/// [`HostCard`](crate::HostCard) for each host or a message.
#[component]
pub fn SessionList(username: String, children: Element) -> Element {
    let panel_state = use_panel_state();

    rsx! {
        header { class: "flex h-14 shrink-0 items-center px-2",
            PanelButton {
                test_id: "panel-left-hide",
                label: "Hide sessions",
                side: Side::Left,
                onclick: move |_| panel_state.close(Side::Left),
            }
            div { class: "min-w-0 flex-1 px-2",
                h1 { class: "truncate font-medium", "Pi Mission Control" }
                p { "data-testid": "home-username", class: "truncate text-sm opacity-70", "{username}" }
            }
        }
        nav { class: "flex flex-1 flex-col gap-4 overflow-y-auto p-2", {children} }
    }
}
