use dioxus::prelude::*;
use protocol::HostState;
use ui::{OpenSession, Panels, SessionDetails, Tab, UrlState, Workspace};

use super::files::Files;
use super::session_list_container::SessionListContainer;
use super::terminal::Terminal;
use crate::api;
use crate::route::Route;
use crate::visitor::{Visitor, load_or_sign_out};

#[component]
pub fn WorkspaceLayout() -> Element {
    let visitor = use_context::<Signal<Option<Visitor>>>();
    let (session, panels) = match use_route() {
        Route::Login => (None, Panels::default()),
        Route::Home { panels } => (None, panels),
        Route::Session { host, id, panels } => (Some(OpenSession { host, id }), panels),
    };
    let tab = panels.tab();
    let terminal = match &tab {
        Tab::Terminal(id) => Some(id.clone()),
        _ => None,
    };
    let mut hosts = use_signal(|| None);
    // Nothing else updates the hosts' lists of terminals.
    use_resource(use_reactive(&terminal, move |_| async move {
        let answer = load_or_sign_out(visitor, api::hosts()).await;
        // Otherwise, one failed update would take the sessions off the page.
        if answer.is_ok() || !matches!(*hosts.peek(), Some(Ok(_))) {
            hosts.set(Some(answer));
        }
    }));

    let answer = hosts.read();
    let host = match (&session, &*answer) {
        (None, _) => Err("Open a session to see its details"),
        (_, None) => Err("Loading…"),
        (_, Some(Err(message))) => Err(*message),
        (Some(session), Some(Ok(hosts))) => hosts
            .iter()
            .find(|host| host.name == session.host)
            .ok_or("This host isn't connected."),
    };
    let git_status = host.map(|host| host.git_status.clone());
    let terminals = host
        .ok()
        .filter(|host| host.state == HostState::Online)
        .map(|host| host.terminals.clone());
    let right = match (tab, &session) {
        (Tab::Details, _) | (Tab::Terminal(_), None) => rsx! {
            SessionDetails { git_status }
        },
        (Tab::Files, None) => rsx! {
            p { class: "p-4 opacity-70", "Open a session to see its files" }
        },
        (Tab::Files, Some(session)) => rsx! {
            Files { host: session.host.clone(), file: panels.file.clone() }
        },
        (Tab::Terminal(id), Some(session)) => rsx! {
            Terminal { host: session.host.clone(), id }
        },
    };

    rsx! {
        Workspace {
            url_state: UrlState { session, panels },
            terminals,
            left: rsx! {
                SessionListContainer { hosts }
            },
            right,
            Outlet::<Route> {}
        }
    }
}
