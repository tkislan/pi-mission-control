use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Title { "Pi Mission Control" }
        h1 { "Pi Mission Control" }
    }
}
