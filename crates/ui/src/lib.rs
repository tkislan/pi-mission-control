//! The web UI's screens and the components they are made of.

mod login;

use dioxus::prelude::*;

#[doc(inline)]
pub use login::LoginPage;

/// The stylesheet that every screen and component needs.
#[component]
pub fn Styles() -> Element {
    // `asset!` would stop `cargo clippy` and `cargo test` until `mise run css` has generated the file.
    let stylesheet = option_asset!("/assets/tailwind.css");

    rsx! {
        if let Some(stylesheet) = stylesheet {
            document::Stylesheet { href: stylesheet }
        }
    }
}
