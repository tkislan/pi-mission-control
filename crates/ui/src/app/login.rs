use dioxus::prelude::*;
use protocol::Credentials;
use ui::{LoginPage, Panels};

use crate::api;
use crate::route::Route;
use crate::visitor::Visitor;

#[component]
pub fn Login() -> Element {
    let mut visitor = use_context::<Signal<Option<Visitor>>>();
    let username = use_signal(String::new);
    let mut password = use_signal(String::new);

    use_effect(move || {
        if matches!(*visitor.read(), Some(Visitor::SignedIn(_))) {
            navigator().replace(Route::Home {
                panels: Panels::default(),
            });
        }
    });

    let sign_in = move |credentials: Credentials| async move {
        let answer = api::sign_in(&credentials).await;
        // An earlier attempt can be answered after the one that signed the user in.
        if matches!(*visitor.peek(), Some(Visitor::SignedIn(_))) {
            return;
        }
        if answer.is_ok() {
            password.set(String::new());
        }
        visitor.set(Some(match answer {
            Ok(Some(user)) => Visitor::SignedIn(user),
            Ok(None) => Visitor::SignedOut {
                error: Some("Wrong username or password."),
            },
            Err(error) => Visitor::after_failure(&error),
        }));
    };

    rsx! {
        if let Some(Visitor::SignedOut { error }) = &*visitor.read() {
            LoginPage { username, password, error: *error, on_sign_in: sign_in }
        }
    }
}
