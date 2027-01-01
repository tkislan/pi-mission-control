use dioxus::prelude::*;
use ui::{FileBrowser, FileText};

use super::folder_entries::FolderEntries;
use crate::api;
use crate::visitor::{Visitor, load_or_sign_out};

/// Fills the [`FileBrowser`] with the folder that the host was started in, and with the open file.
#[component]
pub fn Files(host: ReadSignal<String>, file: ReadSignal<Option<String>>) -> Element {
    let visitor = use_context::<Signal<Option<Visitor>>>();
    let text = use_resource(move || async move {
        let (host, path) = (host(), file()?);
        Some(load_or_sign_out(visitor, api::file_text(&host, &path)).await)
    });
    // Going from one file to another keeps the old text until the new one arrives.
    let is_current = *text.state().read() == UseResourceState::Ready;
    let text = text.read();
    let text = match text.as_ref().filter(|_| is_current) {
        Some(Some(Ok(text))) => Ok(text),
        Some(Some(Err(message))) => Err(*message),
        _ => Err("Loading…"),
    };

    rsx! {
        FileBrowser {
            tree: rsx! {
                FolderEntries { host, path: "." }
            },
            match text {
                Ok(text) => rsx! {
                    FileText { path: file().unwrap_or_default(), text: text.clone() }
                },
                Err(message) => rsx! {
                    p { "data-testid": "files-message", class: "p-4 opacity-70", "{message}" }
                },
            }
        }
    }
}
