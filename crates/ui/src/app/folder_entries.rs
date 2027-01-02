use dioxus::prelude::*;
use protocol::EntryKind;
use ui::FileLink;

use super::subfolder::Subfolder;
use crate::api;
use crate::visitor::{Visitor, load_or_sign_out};

#[component]
pub fn FolderEntries(host: ReadSignal<String>, path: ReadSignal<String>) -> Element {
    let visitor = use_context::<Signal<Option<Visitor>>>();
    let entries = use_resource(move || async move {
        let (host, path) = (host(), path());
        let listing = load_or_sign_out(visitor, api::directory(&host, &path)).await?;
        let mut entries = listing.entries;
        entries.sort_by_cached_key(|entry| {
            (
                entry.kind != EntryKind::Directory,
                entry.name.to_lowercase(),
            )
        });
        Ok(entries)
    });
    // `use_resource` keeps the old entries until the new ones arrive.
    let is_current = *entries.state().read() == UseResourceState::Ready;
    let entries = entries.read();
    let entries = match entries.as_ref().filter(|_| is_current) {
        None => Err("Loading…"),
        Some(Err(message)) => Err(*message),
        Some(Ok(entries)) if entries.is_empty() => Err("This folder is empty"),
        Some(Ok(entries)) => Ok(entries),
    };
    let path_of = |name: &str| match path.read().as_str() {
        "." => name.to_owned(),
        folder => format!("{folder}/{name}"),
    };

    rsx! {
        match entries {
            Err(message) => rsx! {
                p { "data-testid": "files-tree-message", class: "py-2 pr-2 pl-6 opacity-70", "{message}" }
            },
            Ok(entries) => rsx! {
                ul {
                    for entry in entries {
                        match entry.kind {
                            EntryKind::Directory => rsx! {
                                Subfolder {
                                    key: "{entry.name}",
                                    host,
                                    path: path_of(&entry.name),
                                    name: entry.name.clone(),
                                }
                            },
                            EntryKind::File | EntryKind::Symlink => rsx! {
                                FileLink {
                                    key: "{entry.name}",
                                    name: entry.name.clone(),
                                    path: path_of(&entry.name),
                                }
                            },
                            EntryKind::Other => rsx! {
                                li {
                                    key: "{entry.name}",
                                    "data-testid": "files-other",
                                    class: "flex min-h-11 items-center pr-2 pl-6 opacity-50 md:min-h-9",
                                    span { class: "truncate", "{entry.name}" }
                                }
                            },
                        }
                    }
                }
            },
        }
    }
}
