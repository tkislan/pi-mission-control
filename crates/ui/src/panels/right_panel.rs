use dioxus::prelude::*;

use super::SLIDE;
use super::panel_size::PanelSize;
use super::panel_state::Side;
use super::resize_handle::ResizeHandle;
use super::right_header::RightHeader;
use crate::Tab;
use crate::url_state::use_url_state;

const MINIMUM_WIDTH_FOR_A_NEW_FILE_OR_TERMINAL_IN_PIXELS: f64 = 640.0;

#[component]
pub(super) fn RightPanel(
    size: PanelSize,
    other_size: PanelSize,
    last_dragged: Signal<Option<Side>>,
    terminals: Option<Vec<String>>,
    children: Element,
) -> Element {
    let mut element = size.element;
    let mut width = size.width;
    let url_state = use_url_state();
    let needs_width = use_memo(move || {
        let panels = &url_state.read().panels;
        panels.file.is_some() || matches!(panels.right, Some(Tab::Terminal(_)))
    });
    use_effect(move || {
        if !needs_width() {
            return;
        }
        // Otherwise, a left panel that was dragged last would keep this one narrow.
        last_dragged.set(Some(Side::Right));
        // `peek`, because a user can drag the panel narrower afterwards.
        if *width.peek() < MINIMUM_WIDTH_FOR_A_NEW_FILE_OR_TERMINAL_IN_PIXELS {
            width.set(MINIMUM_WIDTH_FOR_A_NEW_FILE_OR_TERMINAL_IN_PIXELS);
        }
    });
    let visibility = if url_state.read().panels.right.is_some() {
        ""
    } else {
        "max-md:invisible max-md:translate-x-full md:hidden"
    };

    rsx! {
        aside {
            "data-testid": "panel-right",
            class: "flex flex-col bg-base-200 max-md:absolute max-md:inset-0 md:relative md:w-(--panel-width) md:min-w-56 {SLIDE} {visibility}",
            class: if last_dragged() == Some(Side::Right) { "shrink" } else { "shrink-9999" },
            style: "--panel-width: {width}px",
            onmounted: move |event| element.set(Some(event.data())),
            RightHeader { terminals }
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
