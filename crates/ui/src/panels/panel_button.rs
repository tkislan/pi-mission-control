use dioxus::prelude::*;

use super::panel_state::Side;

/// A button whose icon is a window with a line beside the panel on `side`.
#[component]
pub(crate) fn PanelButton(
    test_id: &'static str,
    label: &'static str,
    side: Side,
    #[props(default)] visibility: &'static str,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    let divider = match side {
        Side::Left => "M9 4v16",
        Side::Right => "M15 4v16",
    };

    rsx! {
        button {
            "data-testid": test_id,
            class: "btn btn-square btn-ghost text-base-content/70 hover:bg-base-content/5 {visibility}",
            "aria-label": label,
            onclick,
            svg {
                "aria-hidden": "true",
                class: "size-5",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "1.5",
                rect { x: "3", y: "4", width: "18", height: "16", rx: "2" }
                path { d: divider }
            }
        }
    }
}
