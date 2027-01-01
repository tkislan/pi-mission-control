mod file_browser;
mod file_link;
mod file_text;
mod folder;

use dioxus::prelude::Signal;

pub use file_browser::FileBrowser;
pub use file_link::FileLink;
pub use file_text::FileText;
pub use folder::Folder;

/// Whether the tree is visible while a file is open. `None` leaves it to the width of the panel.
#[derive(Clone, Copy)]
struct TreeVisibility(Signal<Option<bool>>);
