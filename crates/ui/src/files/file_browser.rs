use dioxus::prelude::*;

use super::TreeVisibility;
use crate::panels::{PanelButton, Side};
use crate::url_state::use_url_state;

/// What the **Files** tab shows: the host's folders, and the file that the URL opens.
///
/// `tree` is a list of [`Folder`](crate::Folder)s and [`FileLink`](crate::FileLink)s, and `children` are the
/// open file's [`FileText`](crate::FileText). A message can take the place of either. In a panel narrower than
/// 512 pixels, only one of the two is visible.
#[component]
pub fn FileBrowser(tree: Element, children: Element) -> Element {
    let url_state = use_url_state();
    let file = use_memo(move || url_state.read().panels.file.clone());
    let TreeVisibility(mut is_tree_visible) =
        use_context_provider(|| TreeVisibility(Signal::new(None)));
    // A click on a link isn't the only way to another file: the Back button leads to one too.
    use_effect(move || {
        file.read();
        is_tree_visible.set(None);
    });

    let has_file = file.read().is_some();
    let (tree_visibility, file_visibility, show_visibility, hide_visibility) =
        match is_tree_visible() {
            Some(true) => ("", "@max-lg:hidden", "hidden", ""),
            Some(false) => ("hidden", "", "", "hidden"),
            None => ("@max-lg:hidden", "", "@lg:hidden", "@max-lg:hidden"),
        };

    rsx! {
        div { class: "@container flex min-h-0 flex-1 flex-col",
            if let Some(path) = &*file.read() {
                header { class: "flex items-center gap-2 border-b border-base-300 p-2",
                    PanelButton {
                        test_id: "files-tree-show",
                        label: "Show folders",
                        side: Side::Left,
                        visibility: show_visibility,
                        onclick: move |_| is_tree_visible.set(Some(true)),
                    }
                    PanelButton {
                        test_id: "files-tree-hide",
                        label: "Hide folders",
                        side: Side::Left,
                        visibility: hide_visibility,
                        onclick: move |_| is_tree_visible.set(Some(false)),
                    }
                    h2 { "data-testid": "files-path", class: "min-w-0 flex-1 text-sm wrap-anywhere", "{path}" }
                    Link {
                        "data-testid": "files-close",
                        class: "btn btn-square btn-ghost",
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
                    class: "flex-1 overflow-y-auto border-base-300",
                    class: if has_file { "@lg:w-2/5 @lg:max-w-80 @lg:flex-none @lg:border-r {tree_visibility}" },
                    {tree}
                }
                if has_file {
                    div { class: "min-w-0 flex-1 {file_visibility}", {children} }
                }
            }
        }
    }
}
