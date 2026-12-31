mod api;
mod route;

use dioxus::prelude::*;
use protocol::{Credentials, HostState, SignedIn};
use ui::{
    HomePage, HostCard, LoginPage, OpenSession, Panels, SessionDetails, SessionList, SessionPage,
    Styles, UrlState, Workspace,
};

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

    let answer = hosts.read();
    let hosts = match &*answer {
        None => Err("Loading…"),
        Some(Err(message)) => Err(*message),
        Some(Ok(hosts)) => Ok(hosts),
    };
    let git_status = session
        .as_ref()
        .ok_or("Open a session to see its details")
        .and_then(|session| {
            let host = hosts?.iter().find(|host| host.name == session.host);
            host.map(|host| host.git_status.clone())
                .ok_or("This host isn't connected.")
        });

    rsx! {
        if let Some(Visitor::SignedIn(user)) = &*visitor.read() {
            Workspace {
                url_state: UrlState { session, panels },
                left: rsx! {
                    SessionList { username: user.username.clone(),
                        match hosts {
                            Err(message) => rsx! {
                                p { class: "opacity-70", "{message}" }
                            },
                            Ok(hosts) if hosts.is_empty() => rsx! {
                                p { class: "opacity-70", "No host has connected yet" }
                            },
                            Ok(hosts) => rsx! {
                                for host in hosts {
                                    match host.state {
                                        HostState::Online => rsx! {
                                            OnlineHost { key: "{host.name}", name: host.name.clone() }
                                        },
                                        HostState::Offline => rsx! {
                                            HostCard {
                                                key: "{host.name}",
                                                name: host.name.clone(),
                                                sessions: Err("Offline"),
                                            }
                                        },
                                    }
                                }
                            },
                        }
                    }
                },
                right: rsx! {
                    SessionDetails { git_status }
                },
                Outlet::<Route> {}
            }
        }
    }
}

#[component]
fn OnlineHost(name: ReadSignal<String>) -> Element {
    let visitor = use_context::<Signal<Option<Visitor>>>();
    let sessions = use_resource(move || async move {
        let name = name();
        load_or_sign_out(visitor, api::sessions(&name)).await
    });

    rsx! {
        HostCard { name: name(), sessions: sessions() }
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
