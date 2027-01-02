use dioxus::prelude::*;

use super::TreeVisibility;
use crate::panels::{PAGE, PanelButton, Side};
use crate::url_state::use_url_state;

const MINIMUM_WIDTH_FOR_TREE_AND_FILE_IN_PIXELS: f64 = 512.0;

/// What the **Files** tab shows: the host's folders, and the file that the URL opens.
///
/// `tree` is a list of [`Folder`](crate::Folder)s and [`FileLink`](crate::FileLink)s, and
/// `children` are a [`FileText`](crate::FileText). A message can take the place of either.
#[component]
pub fn FileBrowser(tree: Element, children: Element) -> Element {
    let url_state = use_url_state();
    let file = use_memo(move || url_state.read().panels.file.clone());
    let mut is_wide = use_signal(|| false);
    let TreeVisibility(mut tree_visibility) =
        use_context_provider(|| TreeVisibility(Signal::new(None)));
    use_effect(move || {
        file.read();
        tree_visibility.set(None);
    });

    let has_file = file.read().is_some();
    let is_tree_visible = !has_file || tree_visibility().unwrap_or(is_wide());
    let is_beside_file = has_file && is_wide();
    let toggle_label = if is_tree_visible {
        "Hide folders"
    } else {
        "Show folders"
    };

    rsx! {
        div {
            class: "flex min-h-0 flex-1 flex-col",
            onresize: move |event| {
                if let Ok(size) = event.get_border_box_size() {
                    is_wide.set(size.width >= MINIMUM_WIDTH_FOR_TREE_AND_FILE_IN_PIXELS);
                }
            },
            if let Some(path) = &*file.read() {
                header { class: "flex items-center gap-2 px-2 pb-2",
                    PanelButton {
                        test_id: "files-tree-toggle",
                        label: toggle_label,
                        side: Side::Left,
                        onclick: move |_| tree_visibility.set(Some(!is_tree_visible)),
                    }
                    h2 { "data-testid": "files-path", class: "min-w-0 flex-1 text-sm wrap-anywhere", "{path}" }
                    Link {
                        "data-testid": "files-close",
                        class: "btn btn-square btn-ghost text-base-content/70 hover:bg-base-content/5",
                        "aria-label": "Close the file",
                        to: url_state.read().tree_url(),
                        "✕"
                    }
                }
            }
            div { class: "flex min-h-0 flex-1",
                nav {
                    "data-testid": "files-tree",
                    "aria-label": "Folders and files",
                    class: "overflow-y-auto px-2",
                    class: if is_beside_file { "w-2/5 max-w-80 flex-none" } else { "flex-1" },
                    class: if !is_tree_visible { "hidden" },
                    {tree}
                }
                if has_file {
                    div {
                        class: "min-w-0 flex-1 overflow-clip md:mr-2 md:mb-2 {PAGE}",
                        class: if is_tree_visible && !is_wide() { "hidden" },
                        {children}
                    }
                }
            }
        }
    }
}
