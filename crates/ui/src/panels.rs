use std::fmt::{self, Display, Formatter};
use std::rc::Rc;

use dioxus::prelude::*;

const DEFAULT_WIDTH_IN_PIXELS: f64 = 256.0;

const SLIDE: &str = "max-md:transition-[translate,visibility] max-md:duration-300 max-md:motion-reduce:transition-none";

/// Which side panels a page's URL opens or closes.
///
/// `None` leaves it to the width of the window.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Panels {
    pub left: Option<bool>,
    pub right: Option<bool>,
}

impl Panels {
    pub(crate) fn url(self, path: &str) -> String {
        // With a bare `?`, the router doesn't see that a link leads to the page that is open.
        if self == Self::default() {
            return path.to_owned();
        }
        format!("{path}?{self}")
    }
}

impl From<&str> for Panels {
    /// Ignores every part of the query that it doesn't know.
    fn from(query: &str) -> Self {
        let mut panels = Self::default();
        for part in query.split('&') {
            match part {
                "left=open" => panels.left = Some(true),
                "left=closed" => panels.left = Some(false),
                "right=open" => panels.right = Some(true),
                "right=closed" => panels.right = Some(false),
                _ => {}
            }
        }
        panels
    }
}

impl Display for Panels {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let left = self
            .left
            .map(|is_open| if is_open { "left=open" } else { "left=closed" });
        let right = self.right.map(|is_open| {
            if is_open {
                "right=open"
            } else {
                "right=closed"
            }
        });
        let parts: Vec<_> = left.into_iter().chain(right).collect();
        f.write_str(&parts.join("&"))
    }
}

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
#[component]
pub fn Workspace(panels: Panels, left: Element, right: Element, children: Element) -> Element {
    let left_size = use_size();
    let right_size = use_size();
    let last_dragged = use_signal(|| None);
    let is_covered = panels.left == Some(true) || panels.right == Some(true);

    rsx! {
        div { class: "relative flex h-dvh overflow-clip",
            SidePanel {
                side: Side::Left,
                is_open: panels.left,
                size: left_size,
                other_size: right_size,
                last_dragged,
                {left}
            }
            div {
                "data-testid": "panel-middle",
                class: "flex min-w-0 flex-1 flex-col md:min-w-80 {SLIDE}",
                class: if is_covered { "max-md:invisible" },
                {children}
            }
            SidePanel {
                side: Side::Right,
                is_open: panels.right,
                size: right_size,
                other_size: left_size,
                last_dragged,
                {right}
            }
            if panels.left == Some(true) && panels.right == Some(true) {
                div {
                    class: "absolute inset-0 md:hidden",
                    onresize: move |event| {
                        // It also runs, with the size 0, while the element isn't displayed.
                        if event.get_border_box_size().is_ok_and(|size| size.width > 0.0) {
                            let panels = Panels { right: None, ..panels };
                            navigator().replace(panels.url(&current_path()));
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
    is_open: Option<bool>,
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
    let visibility = match (side, is_open) {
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
pub(crate) fn SideHeader(side: Side, panels: Panels, children: Element) -> Element {
    let button = rsx! {
        PanelButton { side, panels, opens: false }
    };

    match side {
        Side::Left => header(button, children, rsx! {}),
        Side::Right => header(rsx! {}, children, button),
    }
}

#[component]
pub(crate) fn MiddleHeader(panels: Panels, children: Element) -> Element {
    header(
        rsx! {
            PanelButton { side: Side::Left, panels, opens: true }
        },
        children,
        rsx! {
            PanelButton { side: Side::Right, panels, opens: true }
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
fn PanelButton(side: Side, panels: Panels, opens: bool) -> Element {
    let mut target = panels;
    let panel = match side {
        Side::Left => &mut target.left,
        Side::Right => &mut target.right,
    };
    let is_open = panel.replace(opens);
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
    let visibility = match (opens, is_open, side) {
        (false, ..) | (true, Some(false), _) => "",
        (true, Some(true), _) => "hidden",
        (true, None, Side::Left) => "md:hidden",
        (true, None, Side::Right) => "xl:hidden",
    };

    rsx! {
        Link {
            "data-testid": test_id,
            class: "btn btn-square btn-ghost {visibility}",
            "aria-label": label,
            to: target.url(&current_path()),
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

fn current_path() -> String {
    let mut url = router().full_route_string();
    url.truncate(url.find(['?', '#']).unwrap_or(url.len()));
    url
}

#[cfg(test)]
#[path = "panels_tests.rs"]
mod tests;
