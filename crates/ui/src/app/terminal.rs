use dioxus::prelude::*;

use super::terminal_page::TerminalPage;

#[component]
pub fn Terminal(host: String, id: String) -> Element {
    rsx! {
        // The browser's history can lead straight to another terminal, and Dioxus looks at a key only in a list.
        for id in [id] {
            TerminalPage { key: "{host}/{id}", host: host.clone(), id }
        }
    }
}
