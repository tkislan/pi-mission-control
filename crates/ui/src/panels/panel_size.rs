use std::rc::Rc;

use dioxus::prelude::*;

const DEFAULT_WIDTH_IN_PIXELS: f64 = 256.0;

#[derive(Clone, Copy, PartialEq)]
pub(super) struct PanelSize {
    pub element: Signal<Option<Rc<MountedData>>>,
    pub width: Signal<f64>,
}

impl PanelSize {
    pub async fn adopt_rendered_width(mut self) {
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

pub(super) fn use_panel_size() -> PanelSize {
    PanelSize {
        element: use_signal(|| None),
        width: use_signal(|| DEFAULT_WIDTH_IN_PIXELS),
    }
}
