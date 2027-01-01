use dioxus::prelude::*;

use super::panel_button::PanelButton;
use super::panel_state::{Side, use_panel_state};

#[component]
pub(crate) fn MiddleHeader(children: Element) -> Element {
    let panel_state = use_panel_state();
    let left_button_visibility = match panel_state.is_open(Side::Left) {
        Some(true) => "hidden",
        Some(false) => "",
        None => "md:hidden",
    };
    let right_button_visibility = match panel_state.is_open(Side::Right) {
        Some(true) => "hidden",
        Some(false) => "",
        None => "xl:hidden",
    };

    rsx! {
        header { class: "navbar bg-base-200",
            PanelButton {
                test_id: "panel-left-show",
                label: "Show sessions",
                side: Side::Left,
                visibility: left_button_visibility,
                onclick: move |_| panel_state.open(Side::Left),
            }
            div { class: "flex min-w-0 flex-1 items-center gap-2 px-2", {children} }
            PanelButton {
                test_id: "panel-right-show",
                label: "Show details and files",
                side: Side::Right,
                visibility: right_button_visibility,
                onclick: move |_| panel_state.open(Side::Right),
            }
        }
    }
}
