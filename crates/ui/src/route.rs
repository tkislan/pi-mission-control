#![expect(
    unreachable_code,
    reason = "`Routable` generates it for a route or redirect with a `String` in its path"
)]

use dioxus::prelude::*;
use ui::Panels;

use crate::app::{Home, Login, NewTerminal, RequireSignIn, Session, Terminal, WorkspaceLayout};

#[derive(Clone, PartialEq, Routable)]
pub enum Route {
    #[route("/login")]
    Login,
    #[layout(RequireSignIn)]
    #[layout(WorkspaceLayout)]
    #[redirect("/:.._segments", |_segments: Vec<String>| Route::Home { panels: Panels::default() })]
    #[route("/?:..panels")]
    Home { panels: Panels },
    #[route("/hosts/:host/sessions/:id?:..panels")]
    Session {
        host: String,
        id: String,
        panels: Panels,
    },
    #[end_layout]
    #[route("/hosts/:host/terminals/new")]
    NewTerminal { host: String },
    #[route("/hosts/:host/terminals/:id")]
    Terminal { host: String, id: String },
}
