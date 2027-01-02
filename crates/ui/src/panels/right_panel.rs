use dioxus::prelude::*;

use super::SLIDE;
use super::panel_size::PanelSize;
use super::panel_state::{Side, use_panel_state};
use super::resize_handle::ResizeHandle;
use super::right_header::RightHeader;
use crate::url_state::use_url_state;

const MINIMUM_WIDTH_FOR_A_NEW_FILE_IN_PIXELS: f64 = 640.0;

#[component]
pub(super) fn RightPanel(
    size: PanelSize,
    other_size: PanelSize,
    last_dragged: Signal<Option<Side>>,
    children: Element,
) -> Element {
    let mut element = size.element;
    let mut width = size.width;
    let url_state = use_url_state();
    let has_file = use_memo(move || url_state.read().panels.file.is_some());
    use_effect(move || {
        if !has_file() {
            return;
        }
        // Otherwise, a left panel that was dragged last would keep this one narrow.
        last_dragged.set(Some(Side::Right));
        // `peek`, because a user can drag the panel narrower while a file is open.
        if *width.peek() < MINIMUM_WIDTH_FOR_A_NEW_FILE_IN_PIXELS {
            width.set(MINIMUM_WIDTH_FOR_A_NEW_FILE_IN_PIXELS);
        }
    });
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
            RightHeader {}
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
