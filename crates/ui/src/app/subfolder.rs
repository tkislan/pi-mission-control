use dioxus::prelude::*;
use ui::{Folder, UrlState};

use super::folder_entries::FolderEntries;

/// A [`Folder`] that reads its entries each time it opens. It starts open if the open file is below it.
#[component]
pub fn Subfolder(host: ReadSignal<String>, path: ReadSignal<String>, name: String) -> Element {
    let url_state = use_context::<ReadSignal<UrlState>>();
    let mut is_open = use_signal(|| {
        let url_state = url_state.peek();
        let file = url_state.panels.file.as_deref().unwrap_or_default();
        file.strip_prefix(&*path.peek())
            .is_some_and(|rest| rest.starts_with('/'))
    });

    rsx! {
        Folder { name, is_open: is_open(), onclick: move |_| is_open.toggle(),
            FolderEntries { host, path }
        }
    }
}
