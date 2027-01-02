use dioxus::prelude::*;

use super::panel_size::PanelSize;
use super::panel_state::Side;

#[component]
pub(super) fn ResizeHandle(
    side: Side,
    size: PanelSize,
    other_size: PanelSize,
    last_dragged: Signal<Option<Side>>,
) -> Element {
    let mut width = size.width;
    let mut drag_start = use_signal(|| None);
    let (test_id, place) = match side {
        // At `right-0`, the handle would cover the list's scrollbar.
        Side::Left => ("panel-left-resize", "left-full"),
        Side::Right => ("panel-right-resize", "-left-2"),
    };
    let adopt_rendered_widths = move || async move {
        size.adopt_rendered_width().await;
        other_size.adopt_rendered_width().await;
    };
    let end_drag = move |event: PointerEvent| async move {
        if !event.is_primary() {
            return;
        }
        drag_start.set(None);
        adopt_rendered_widths().await;
    };

    rsx! {
        div {
            "data-testid": test_id,
            class: "absolute inset-y-0 w-2 cursor-col-resize touch-none select-none hover:bg-base-content/10 max-md:hidden pointer-coarse:w-4 {place}",
            // Covers the page, so that the handle gets every move of the mouse.
            class: if drag_start().is_some() { "z-20 after:fixed after:inset-0" } else { "z-10" },
            onpointerdown: move |event| async move {
                if !event.is_primary() {
                    return;
                }
                adopt_rendered_widths().await;
                last_dragged.set(Some(side));
                drag_start.set(Some((width(), event.client_coordinates().x)));
            },
            onpointermove: move |event| async move {
                let Some((start_width, start_x)) = drag_start().filter(|_| event.is_primary()) else {
                    return;
                };
                // No `pointerup` arrives for a button released outside the window.
                if event.held_buttons().is_empty() {
                    return end_drag(event).await;
                }
                let moved = event.client_coordinates().x - start_x;
                let new_width = match side {
                    Side::Left => start_width + moved,
                    Side::Right => start_width - moved,
                };
                // A negative width is invalid, and the panel would get as wide as its content.
                width.set(new_width.max(0.0));
            },
            onpointerup: end_drag,
            onpointercancel: end_drag,
        }
    }
}
