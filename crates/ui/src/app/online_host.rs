use dioxus::prelude::*;
use ui::HostCard;

use crate::api;
use crate::visitor::{Visitor, load_or_sign_out};

#[component]
pub fn OnlineHost(name: ReadSignal<String>, terminals: Vec<String>) -> Element {
    let visitor = use_context::<Signal<Option<Visitor>>>();
    let sessions = use_resource(move || async move {
        let name = name();
        load_or_sign_out(visitor, api::sessions(&name)).await
    });

    rsx! {
        HostCard { name: name(), sessions: sessions(), terminals }
    }
}
