mod api;
mod route;

use dioxus::prelude::*;
use protocol::{Credentials, SignedIn};
use ui::{HomePage, LoginPage, Styles};

use crate::route::Route;

enum Visitor {
    SignedOut { error: Option<&'static str> },
    SignedIn(SignedIn),
}

impl Visitor {
    fn after_failure(error: &gloo_net::Error) -> Self {
        error!("the sign-in request failed: {error}");
        Self::SignedOut {
            error: Some("Something went wrong. Try again."),
        }
    }
}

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
        Styles {}
        if visitor.read().is_some() {
            Router::<Route> {}
        }
    }
}

#[component]
fn RequireSignIn() -> Element {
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

#[component]
fn Login() -> Element {
    let mut visitor = use_context::<Signal<Option<Visitor>>>();
    let username = use_signal(String::new);
    let mut password = use_signal(String::new);

    use_effect(move || {
        if matches!(*visitor.read(), Some(Visitor::SignedIn(_))) {
            navigator().replace(Route::Home);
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

#[component]
fn Home() -> Element {
    let visitor = use_context::<Signal<Option<Visitor>>>();

    rsx! {
        if let Some(Visitor::SignedIn(user)) = &*visitor.read() {
            HomePage { username: user.username.clone() }
        }
    }
}
