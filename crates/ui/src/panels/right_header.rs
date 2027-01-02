use dioxus::prelude::*;

use super::panel_button::PanelButton;
use super::panel_state::{Side, use_panel_state};
use crate::Tab;
use crate::url_state::use_url_state;

#[component]
pub(super) fn RightHeader(terminals: Option<Vec<String>>) -> Element {
    let panel_state = use_panel_state();
    let url_state = use_url_state();
    let open_tab = url_state.read().panels.tab();
    let can_open_terminal = terminals.is_some();
    let mut terminals = terminals.unwrap_or_default();
    // The list can be older than the host's report of this terminal.
    if let Tab::Terminal(id) = &open_tab
        && !terminals.contains(id)
    {
        terminals.push(id.clone());
    }
    let mut tabs = vec![
        (Tab::Details, "panel-right-details", "Details".to_owned()),
        (Tab::Files, "panel-right-files", "Files".to_owned()),
    ];
    tabs.extend(
        terminals
            .into_iter()
            .map(|id| (Tab::Terminal(id.clone()), "panel-right-terminal", id)),
    );
    let open_new_terminal = move |_| async move {
        let id = document::eval("return Math.random().toString(36).slice(2, 6)").join::<String>();
        let id = id.await.expect("a string");
        navigator().push(url_state.read().tab_url(Tab::Terminal(id)));
    };

    rsx! {
        header { class: "flex h-14 shrink-0 items-center px-2",
            div { class: "flex min-w-0 flex-1 items-center",
                nav { class: "flex min-w-0 overflow-x-auto [scrollbar-width:none]",
                    for (tab, test_id, label) in tabs {
                        Link {
                            key: "{test_id}/{label}",
                            "data-testid": test_id,
                            class: if tab == open_tab { "btn btn-ghost bg-base-content/10 px-2 font-medium -outline-offset-2" } else { "btn btn-ghost px-2 font-medium text-base-content/70 -outline-offset-2 hover:bg-base-content/5" },
                            to: url_state.read().tab_url(tab),
                            {label}
                        }
                    }
                }
                if can_open_terminal {
                    button {
                        "data-testid": "panel-right-new-terminal",
                        class: "btn btn-square btn-ghost text-base-content/70 hover:bg-base-content/5",
                        "aria-label": "New terminal",
                        onclick: open_new_terminal,
                        "+"
                    }
                }
            }
            PanelButton {
                test_id: "panel-right-hide",
                label: "Hide the right panel",
                side: Side::Right,
                onclick: move |_| panel_state.close(Side::Right),
            }
        }
    }
}
