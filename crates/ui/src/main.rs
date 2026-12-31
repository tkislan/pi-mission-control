mod api;
mod route;
mod session_list_container;

use dioxus::prelude::*;
use protocol::{Credentials, SignedIn};
use ui::{
    HomePage, LoginPage, OpenSession, Panels, SessionDetails, SessionPage, Styles, UrlState,
    Workspace,
};

use crate::route::Route;
use crate::session_list_container::SessionListContainer;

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
        Styles {
            if visitor.read().is_some() {
                Router::<Route> {}
            }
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

async fn load_or_sign_out<T>(
    mut visitor: Signal<Option<Visitor>>,
    request: impl Future<Output = Result<T, api::Failure>>,
) -> Result<T, &'static str> {
    request.await.map_err(|failure| match failure {
        api::Failure::SignedOut => {
            visitor.set(Some(Visitor::SignedOut { error: None }));
            "You are signed out."
        }
        api::Failure::Message(message) => message,
    })
}

#[component]
fn WorkspaceLayout() -> Element {
    let visitor = use_context::<Signal<Option<Visitor>>>();
    let hosts = use_resource(move || load_or_sign_out(visitor, api::hosts()));
    let (session, panels) = match use_route() {
        Route::Login => return rsx! {},
        Route::Home { panels } => (None, panels),
        Route::Session { host, id, panels } => (Some(OpenSession { host, id }), panels),
    };

    let git_status = match (&session, &*hosts.read()) {
        (None, _) => Err("Open a session to see its details"),
        (_, None) => Err("Loading…"),
        (_, Some(Err(message))) => Err(*message),
        (Some(session), Some(Ok(hosts))) => hosts
            .iter()
            .find(|host| host.name == session.host)
            .map(|host| host.git_status.clone())
            .ok_or("This host isn't connected."),
    };

    rsx! {
        Workspace {
            url_state: UrlState { session, panels },
            left: rsx! {
                SessionListContainer { hosts }
            },
            right: rsx! {
                SessionDetails { git_status }
            },
            Outlet::<Route> {}
        }
    }
}

#[component]
fn Home(panels: Panels) -> Element {
    rsx! {
        HomePage {}
    }
}

#[component]
fn Session(host: ReadSignal<String>, id: ReadSignal<String>, panels: Panels) -> Element {
    let visitor = use_context::<Signal<Option<Visitor>>>();
    let transcript = use_resource(move || async move {
        let (host, id) = (host(), id());
        load_or_sign_out(visitor, api::transcript(&host, &id)).await
    });
    // Going from one session to another keeps this component, and `use_resource` keeps the old
    // transcript until the new one arrives.
    let is_current = *transcript.state().read() == UseResourceState::Ready;

    rsx! {
        SessionPage { host: host(), transcript: transcript().filter(|_| is_current) }
    }
}
