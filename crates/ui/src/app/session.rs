use dioxus::prelude::*;
use ui::{Panels, SessionPage};

use crate::api;
use crate::visitor::{Visitor, load_or_sign_out};

#[component]
pub fn Session(host: ReadSignal<String>, id: ReadSignal<String>, panels: Panels) -> Element {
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
