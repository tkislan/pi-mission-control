use dioxus::prelude::*;

use crate::route::Route;
use crate::visitor::Visitor;

#[component]
pub fn RequireSignIn() -> Element {
    let visitor = use_context::<Signal<Option<Visitor>>>();

    use_effect(move || {
        if matches!(*visitor.read(), Some(Visitor::SignedOut { .. })) {
            navigator().replace(Route::Login);
        }
    });

    rsx! {
        if matches!(*visitor.read(), Some(Visitor::SignedIn(_))) {
            Outlet::<Route> {}
        }
    }
}
