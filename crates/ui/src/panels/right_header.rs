use dioxus::prelude::*;

use super::panel_button::PanelButton;
use super::panel_state::{Side, use_panel_state};
use crate::Tab;
use crate::url_state::use_url_state;

#[component]
pub(super) fn RightHeader() -> Element {
    let panel_state = use_panel_state();
    let url_state = use_url_state();
    let open_tab = url_state.read().panels.tab();

    rsx! {
        header { class: "navbar bg-base-200",
            div { class: "tabs tabs-border min-w-0 flex-1", role: "tablist",
                for (tab, test_id, label) in [
                    (Tab::Details, "panel-right-details", "Details"),
                    (Tab::Files, "panel-right-files", "Files"),
                ] {
                    Link {
                        "data-testid": test_id,
                        class: "tab",
                        role: "tab",
                        "aria-selected": tab == open_tab,
                        to: url_state.read().tab_url(tab),
                        {label}
                    }
                }
            }
            PanelButton {
                test_id: "panel-right-hide",
                label: "Hide details and files",
                side: Side::Right,
                onclick: move |_| panel_state.close(Side::Right),
            }
        }
    }
}
