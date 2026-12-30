#![expect(
    unreachable_code,
    reason = "`Routable` generates it for a route or redirect with a `String` in its path"
)]

use dioxus::prelude::*;

use crate::{Home, Login, RequireSignIn, Session};

#[derive(Clone, PartialEq, Routable)]
pub enum Route {
    #[route("/login")]
    Login,
    #[layout(RequireSignIn)]
    #[redirect("/:.._segments", |_segments: Vec<String>| Route::Home)]
    #[route("/")]
    Home,
    #[route("/hosts/:host/sessions/:id")]
    Session { host: String, id: String },
}
