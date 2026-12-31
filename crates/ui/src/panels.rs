use std::rc::Rc;

use dioxus::prelude::*;

use crate::UrlState;
use crate::url_state::use_url_state;

const DEFAULT_WIDTH_IN_PIXELS: f64 = 256.0;

const SLIDE: &str = "max-md:transition-[translate,visibility] max-md:duration-300 max-md:motion-reduce:transition-none";

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Side {
    Left,
    Right,
}

impl Side {
    fn name(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

/// Reads, opens, and closes the side panels, whose state is in the URL.
#[derive(Clone, Copy)]
pub(crate) struct PanelState {
    url_state: ReadSignal<UrlState>,
}

pub(crate) fn use_panel_state() -> PanelState {
    PanelState {
        url_state: use_url_state(),
    }
}

impl PanelState {
    /// `None` leaves it to the width of the window. At `/`, the list is open unless the URL closes it.
    pub fn is_open(self, side: Side) -> Option<bool> {
        let UrlState { session, panels } = &*self.url_state.read();
        match side {
            Side::Left if session.is_none() => panels.left.or(Some(true)),
            Side::Left => panels.left,
            Side::Right => panels.right,
        }
    }

    pub fn open(self, side: Side) {
        navigator().push(self.url_with(side, Some(true)));
    }

    pub fn close(self, side: Side) {
        navigator().push(self.url_with(side, Some(false)));
    }

    fn url_with(self, side: Side, is_open: Option<bool>) -> String {
        let mut url_state = self.url_state.cloned();
        match side {
            Side::Left => url_state.panels.left = is_open,
            Side::Right => url_state.panels.right = is_open,
        }
        url_state.to_string()
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Size {
    element: Signal<Option<Rc<MountedData>>>,
    width: Signal<f64>,
}

impl Size {
    async fn adopt_rendered_width(mut self) {
        let Some(element) = self.element.cloned() else {
            return;
        };
        if let Ok(rect) = element.get_client_rect().await
            && rect.width() > 0.0
        {
            self.width.set(rect.width());
        }
    }
}

fn use_size() -> Size {
    Size {
        element: use_signal(|| None),
        width: use_signal(|| DEFAULT_WIDTH_IN_PIXELS),
    }
}

/// Fills the window with two side panels and `children` between them.
///
/// Each of the three parts has to bring its own header and scroll by itself. In a window narrower
/// than 768 pixels, where only one side panel fits, `Workspace` removes the right one from the URL
/// when both are open.
///
/// This crate's components for the three parts read `url_state` from a context, and panic outside a
/// `Workspace`.
#[component]
pub fn Workspace(
    url_state: ReadSignal<UrlState>,
    left: Element,
    right: Element,
    children: Element,
) -> Element {
    use_context_provider(|| url_state);
    let panel_state = PanelState { url_state };
    let is_left_open = panel_state.is_open(Side::Left) == Some(true);
    let is_right_open = panel_state.is_open(Side::Right) == Some(true);
    let left_size = use_size();
    let right_size = use_size();
    let last_dragged = use_signal(|| None);

    rsx! {
        div { class: "relative flex h-dvh overflow-clip",
            SidePanel {
                side: Side::Left,
                size: left_size,
                other_size: right_size,
                last_dragged,
                {left}
            }
            div {
                "data-testid": "panel-middle",
                // `isolate` keeps a pinned prompt from covering the right panel while that slides in.
                class: "isolate flex min-w-0 flex-1 flex-col md:min-w-80 {SLIDE}",
                class: if is_left_open || is_right_open { "max-md:invisible" },
                {children}
            }
            SidePanel {
                side: Side::Right,
                size: right_size,
                other_size: left_size,
                last_dragged,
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

#[component]
fn SidePanel(
    side: Side,
    size: Size,
    other_size: Size,
    last_dragged: Signal<Option<Side>>,
    children: Element,
) -> Element {
    let mut element = size.element;
    let width = size.width;
    let place = match side {
        Side::Left => "max-md:z-10 md:border-r",
        Side::Right => "md:border-l",
    };
    let visibility = match (side, use_panel_state().is_open(side)) {
        (_, Some(true)) => "",
        (Side::Left, Some(false)) => "max-md:invisible max-md:-translate-x-full md:hidden",
        (Side::Left, None) => "max-md:invisible max-md:-translate-x-full",
        (Side::Right, Some(false)) => "max-md:invisible max-md:translate-x-full md:hidden",
        (Side::Right, None) => "max-md:invisible max-md:translate-x-full md:max-xl:hidden",
    };

    rsx! {
        aside {
            "data-testid": "panel-{side.name()}",
            class: "flex flex-col border-base-300 bg-base-100 max-md:absolute max-md:inset-0 md:relative md:w-(--panel-width) md:min-w-56 {SLIDE} {place} {visibility}",
            class: if last_dragged() == Some(side) { "shrink" } else { "shrink-9999" },
            style: "--panel-width: {width}px",
            onmounted: move |event| element.set(Some(event.data())),
            {children}
            ResizeHandle { side, size, other_size, last_dragged }
        }
    }
}

#[component]
fn ResizeHandle(
    side: Side,
    size: Size,
    other_size: Size,
    last_dragged: Signal<Option<Side>>,
) -> Element {
    let mut width = size.width;
    let mut drag_start = use_signal(|| None);
    let place = match side {
        // At `right-0`, the handle would cover the list's scrollbar.
        Side::Left => "left-full",
        Side::Right => "left-0",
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
            "data-testid": "panel-{side.name()}-resize",
            class: "absolute inset-y-0 w-2 cursor-col-resize touch-none select-none hover:bg-primary/40 max-md:hidden pointer-coarse:w-4 {place}",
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

#[component]
pub(crate) fn SideHeader(side: Side, children: Element) -> Element {
    let button = rsx! {
        PanelButton { side, opens: false }
    };

    match side {
        Side::Left => header(button, children, rsx! {}),
        Side::Right => header(rsx! {}, children, button),
    }
}

#[component]
pub(crate) fn MiddleHeader(children: Element) -> Element {
    header(
        rsx! {
            PanelButton { side: Side::Left, opens: true }
        },
        children,
        rsx! {
            PanelButton { side: Side::Right, opens: true }
        },
    )
}

fn header(left_button: Element, content: Element, right_button: Element) -> Element {
    rsx! {
        header { class: "navbar bg-base-200",
            {left_button}
            div { class: "flex min-w-0 flex-1 items-center gap-2 px-2", {content} }
            {right_button}
        }
    }
}

#[component]
fn PanelButton(side: Side, opens: bool) -> Element {
    let panel_state = use_panel_state();
    let (test_id, label) = match (side, opens) {
        (Side::Left, false) => ("panel-left-hide", "Hide sessions"),
        (Side::Left, true) => ("panel-left-show", "Show sessions"),
        (Side::Right, false) => ("panel-right-hide", "Hide details"),
        (Side::Right, true) => ("panel-right-show", "Show details"),
    };
    let marked_x = match side {
        Side::Left => "3",
        Side::Right => "15",
    };
    let visibility = match (opens, panel_state.is_open(side), side) {
        (false, ..) | (true, Some(false), _) => "",
        (true, Some(true), _) => "hidden",
        (true, None, Side::Left) => "md:hidden",
        (true, None, Side::Right) => "xl:hidden",
    };

    rsx! {
        button {
            "data-testid": test_id,
            class: "btn btn-square btn-ghost {visibility}",
            "aria-label": label,
            onclick: move |_| if opens { panel_state.open(side) } else { panel_state.close(side) },
            svg {
                "aria-hidden": "true",
                class: "size-5",
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                rect { x: "3", y: "4", width: "18", height: "16", rx: "2" }
                rect { x: marked_x, y: "4", width: "6", height: "16", fill: "currentColor", stroke: "none" }
            }
        }
    }
}
