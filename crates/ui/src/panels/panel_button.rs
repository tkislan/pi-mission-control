use dioxus::prelude::*;

use super::panel_state::Side;

/// A button whose icon is a window with the panel on `side` filled in.
#[component]
pub(crate) fn PanelButton(
    test_id: &'static str,
    label: &'static str,
    side: Side,
    #[props(default)] visibility: &'static str,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    let filled_x = match side {
        Side::Left => "3",
        Side::Right => "15",
    };

    rsx! {
        button {
            "data-testid": test_id,
            class: "btn btn-square btn-ghost {visibility}",
            "aria-label": label,
            onclick,
            svg {
                "aria-hidden": "true",
                class: "size-5",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                rect { x: "3", y: "4", width: "18", height: "16", rx: "2" }
                rect { x: filled_x, y: "4", width: "6", height: "16", fill: "currentColor", stroke: "none" }
            }
        }
    }
}
