mod api;

use dioxus::prelude::*;
use protocol::{Credentials, SignedIn};
use ui::{HomePage, LoginPage, Styles};

enum Screen {
    Login { error: Option<&'static str> },
    Home(SignedIn),
}

impl Screen {
    fn after_failure(error: &gloo_net::Error) -> Self {
        error!("the sign-in request failed: {error}");
        Self::Login {
            error: Some("Something went wrong. Try again."),
        }
    }
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut screen = use_signal(|| None);
    let username = use_signal(String::new);
    let mut password = use_signal(String::new);

    use_future(move || async move {
        screen.set(Some(match api::signed_in().await {
            Ok(Some(user)) => Screen::Home(user),
            Ok(None) => Screen::Login { error: None },
            Err(error) => Screen::after_failure(&error),
        }));
    });

    let sign_in = move |credentials: Credentials| async move {
        let answer = api::sign_in(&credentials).await;
        // An earlier attempt can be answered after the one that signed the user in.
        if matches!(*screen.peek(), Some(Screen::Home(_))) {
            return;
        }
        if answer.is_ok() {
            password.set(String::new());
        }
        screen.set(Some(match answer {
            Ok(Some(user)) => Screen::Home(user),
            Ok(None) => Screen::Login {
                error: Some("Wrong username or password."),
            },
            Err(error) => Screen::after_failure(&error),
        }));
    };

    rsx! {
        document::Title { "Pi Mission Control" }
        Styles {}
        match &*screen.read() {
            None => rsx! {},
            Some(Screen::Login { error }) => rsx! {
                LoginPage { username, password, error: *error, on_sign_in: sign_in }
            },
            Some(Screen::Home(user)) => rsx! {
                HomePage { username: user.username.clone() }
            },
        }
    }
}
