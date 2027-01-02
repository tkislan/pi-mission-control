use dioxus::prelude::*;
use ui::{OpenSession, SessionDetails, Tab, UrlState, Workspace};

use super::files::Files;
use super::session_list_container::SessionListContainer;
use crate::api;
use crate::route::Route;
use crate::visitor::{Visitor, load_or_sign_out};

#[component]
pub fn WorkspaceLayout() -> Element {
    let visitor = use_context::<Signal<Option<Visitor>>>();
    let hosts = use_resource(move || load_or_sign_out(visitor, api::hosts()));
    let (session, panels) = match use_route() {
        Route::Login | Route::NewTerminal { .. } | Route::Terminal { .. } => return rsx! {},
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
    let right = match (panels.tab(), &session) {
        (Tab::Details, _) => rsx! {
            SessionDetails { git_status }
        },
        (Tab::Files, None) => rsx! {
            p { class: "p-4 opacity-70", "Open a session to see its files" }
        },
        (Tab::Files, Some(session)) => rsx! {
            Files { host: session.host.clone(), file: panels.file.clone() }
        },
    };

    rsx! {
        Workspace {
            url_state: UrlState { session, panels },
            left: rsx! {
                SessionListContainer { hosts }
            },
            right,
            Outlet::<Route> {}
        }
    }
}
