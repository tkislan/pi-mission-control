use dioxus::prelude::*;
use ui::{HomePage, Panels};

#[component]
pub fn Home(panels: Panels) -> Element {
    rsx! {
        HomePage {}
    }
}
