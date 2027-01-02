use dioxus::prelude::*;
use ui::terminal_path;

use crate::terminal_connection::keep_connected;
use crate::visitor::Visitor;

// The whole folder: the asset of `terminal.js` alone would keep its name after an update of xterm.js.
static SCRIPTS: Asset = asset!("/assets/terminal");

#[component]
pub fn TerminalScreen(host: String, id: String) -> Element {
    let visitor = use_context::<Signal<Option<Visitor>>>();
    let offline = use_signal(|| false);
    let url = format!("/api{}", terminal_path(&host, &id));
    let show = move |_| {
        let screen = document::eval(&format!(
            "const element = document.getElementById('terminal');
             const {{ show }} = await import('{SCRIPTS}/terminal.js');
             await show(element, dioxus);"
        ));
        let url = url.clone();
        spawn(async move {
            if let Err(error) = keep_connected(&url, screen, offline, visitor).await {
                error!("the terminal failed: {error}");
            }
        });
    };

    rsx! {
        document::Stylesheet { href: asset!("/assets/terminal/xterm.css") }
        // xterm.js would count padding on its own element as room for text.
        div { class: "flex min-h-0 flex-1 flex-col rounded-t-xl bg-black p-2 ring-1 ring-base-300 md:mr-2 md:mb-2 md:rounded-b-xl",
            // Without the clip, a phone could scroll the page to xterm.js's hidden text field.
            div {
                id: "terminal",
                class: "min-h-0 flex-1 overflow-clip",
                class: if offline() { "opacity-50" },
                onmounted: show,
            }
        }
    }
}
