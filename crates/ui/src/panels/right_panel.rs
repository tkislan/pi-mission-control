use dioxus::prelude::*;

use super::SLIDE;
use super::panel_size::PanelSize;
use super::panel_state::{Side, use_panel_state};
use super::resize_handle::ResizeHandle;

#[component]
pub(super) fn RightPanel(
    size: PanelSize,
    other_size: PanelSize,
    last_dragged: Signal<Option<Side>>,
    children: Element,
) -> Element {
    let mut element = size.element;
    let width = size.width;
    let visibility = match use_panel_state().is_open(Side::Right) {
        Some(true) => "",
        Some(false) => "max-md:invisible max-md:translate-x-full md:hidden",
        None => "max-md:invisible max-md:translate-x-full md:max-xl:hidden",
    };

    rsx! {
        aside {
            "data-testid": "panel-right",
            class: "flex flex-col border-base-300 bg-base-100 max-md:absolute max-md:inset-0 md:relative md:w-(--panel-width) md:min-w-56 md:border-l {SLIDE} {visibility}",
            class: if last_dragged() == Some(Side::Right) { "shrink" } else { "shrink-9999" },
            style: "--panel-width: {width}px",
            onmounted: move |event| element.set(Some(event.data())),
            {children}
            ResizeHandle {
                side: Side::Right,
                size,
                other_size,
                last_dragged,
            }
        }
    }
}
