mod api;
mod app;
mod route;
mod visitor;

use dioxus::prelude::*;
use ui::Styles;

use crate::route::Route;
use crate::visitor::Visitor;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut visitor = use_context_provider(|| Signal::new(None));

    use_future(move || async move {
        visitor.set(Some(match api::me().await {
            Ok(Some(user)) => Visitor::SignedIn(user),
            Ok(None) => Visitor::SignedOut { error: None },
            Err(error) => Visitor::after_failure(&error),
        }));
    });

    rsx! {
        document::Title { "Pi Mission Control" }
        Styles {
            if visitor.read().is_some() {
                Router::<Route> {}
            }
        }
    }
}
