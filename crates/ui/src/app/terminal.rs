use dioxus::prelude::*;

use super::terminal_screen::TerminalScreen;

#[component]
pub fn Terminal(host: String, id: String) -> Element {
    rsx! {
        // A tab can lead straight from one terminal to another, and Dioxus looks at a key only in a list.
        for id in [id] {
            TerminalScreen { key: "{host}/{id}", host: host.clone(), id }
        }
    }
}
