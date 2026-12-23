use dioxus::prelude::*;
use ui::{LoginPage, Styles};

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Title { "Pi Mission Control" }
        Styles {}
        LoginPage {}
    }
}
