use dioxus::prelude::*;

/// A folder in the tree, with its entries as `children`, which it shows only while it is open.
#[component]
pub fn Folder(
    name: String,
    is_open: bool,
    onclick: EventHandler<MouseEvent>,
    children: Element,
) -> Element {
    rsx! {
        li {
            button {
                "data-testid": "files-folder",
                class: "flex min-h-11 w-full cursor-pointer items-center gap-2 rounded-field px-2 text-left hover:bg-base-content/5 md:min-h-9",
                "aria-expanded": is_open,
                onclick,
                span {
                    "aria-hidden": "true",
                    class: "w-2 shrink-0 transition-transform",
                    class: if is_open { "rotate-90" },
                    "›"
                }
                span { class: "truncate", "{name}" }
            }
            if is_open {
                div { class: "pl-3", {children} }
            }
        }
    }
}
