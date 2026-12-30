#![expect(
    unreachable_code,
    reason = "`Routable` generates it for a route or redirect with a `String` in its path"
)]

use dioxus::prelude::*;
use ui::{HomePage, Panels};

use crate::{Login, RequireSignIn, Session, WorkspaceLayout};

#[derive(Clone, PartialEq, Routable)]
pub enum Route {
    #[route("/login")]
    Login,
    #[layout(RequireSignIn)]
    #[layout(WorkspaceLayout)]
    #[redirect("/:.._segments", |_segments: Vec<String>| Route::Home { panels: Panels::default() })]
    #[route("/?:..panels", HomePage)]
    Home { panels: Panels },
    #[route("/hosts/:host/sessions/:id?:..panels")]
    Session {
        host: String,
        id: String,
        panels: Panels,
    },
}
