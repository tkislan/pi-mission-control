use dioxus::prelude::*;
use serde_json::json;
use ui::terminal_path;

// The whole folder: the asset of `terminal.js` alone would keep its name after an update of xterm.js.
static SCRIPTS: Asset = asset!("/assets/terminal");

/// A terminal of a host, over the whole window.
#[component]
pub fn TerminalPage(host: String, id: String) -> Element {
    // As JSON, because the ID comes from the page's URL and can contain quotes.
    let url = json!(format!("/api{}", terminal_path(&host, &id)));
    let show = move |_| {
        document::eval(&format!(
            "const element = document.getElementById('terminal');
             const {{ open }} = await import('{SCRIPTS}/terminal.js');
             open(element, {url});"
        ));
    };

    rsx! {
        document::Stylesheet { href: asset!("/assets/terminal/xterm.css") }
        div { "data-testid": "terminal-page", class: "flex h-dvh flex-col",
            header { class: "navbar gap-2 bg-base-200 px-4",
                Link {
                    "data-testid": "terminal-back",
                    class: "btn btn-square btn-ghost",
                    "aria-label": "Back to the hosts",
                    to: "/",
                    "←"
                }
                h1 { class: "truncate font-bold", "Terminal {id} on {host}" }
            }
            // Without the clip, a phone could scroll the page to xterm.js's hidden text field.
            main {
                id: "terminal",
                class: "min-h-0 flex-1 overflow-clip bg-black",
                onmounted: show,
            }
        }
    }
}
