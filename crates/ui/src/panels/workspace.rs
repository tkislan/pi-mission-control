use dioxus::prelude::*;

use super::SLIDE;
use super::left_panel::LeftPanel;
use super::panel_size::use_panel_size;
use super::panel_state::{Side, use_panel_state};
use super::right_panel::RightPanel;
use crate::UrlState;

/// Fills the window with two side panels and `children` between them.
///
/// Each of the three parts has to scroll by itself, and all but `right` have to bring their own header.
/// In a window narrower than 768 pixels, where only one side panel fits, `Workspace` removes the right
/// one from the URL when both are open.
///
/// `terminals` are the IDs of those on the open session's host, or `None` when none can be opened.
///
/// This crate's components for the three parts read `url_state` from a context, and panic outside a
/// `Workspace`.
#[component]
pub fn Workspace(
    url_state: ReadSignal<UrlState>,
    terminals: Option<Vec<String>>,
    left: Element,
    right: Element,
    children: Element,
) -> Element {
    use_context_provider(|| url_state);
    let panel_state = use_panel_state();
    let is_left_open = panel_state.is_open(Side::Left) == Some(true);
    let is_right_open = panel_state.is_open(Side::Right) == Some(true);
    let left_size = use_panel_size();
    let right_size = use_panel_size();
    let last_dragged = use_signal(|| None);

    rsx! {
        div { class: "relative flex h-dvh overflow-clip bg-base-200",
            LeftPanel {
                size: left_size,
                other_size: right_size,
                last_dragged,
                {left}
            }
            div {
                "data-testid": "panel-middle",
                // `isolate` keeps a pinned prompt from covering the right panel while that slides in.
                class: "isolate flex min-w-0 flex-1 flex-col md:min-w-80 md:px-2 md:pb-2 {SLIDE}",
                class: if is_left_open || is_right_open { "max-md:invisible" },
                {children}
            }
            RightPanel {
                size: right_size,
                other_size: left_size,
                last_dragged,
                terminals,
                {right}
            }
            if is_left_open && is_right_open {
                div {
                    class: "absolute inset-0 md:hidden",
                    onresize: move |event| {
                        // It also runs, with the size 0, while the element isn't displayed.
                        if event.get_border_box_size().is_ok_and(|size| size.width > 0.0) {
                            navigator().replace(panel_state.url_with(Side::Right, None));
                        }
                    },
                }
            }
        }
    }
}
