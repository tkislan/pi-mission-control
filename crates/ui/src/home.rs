use dioxus::prelude::*;

/// What a user sees after signing in.
#[component]
pub fn HomePage(username: String) -> Element {
    rsx! {
        div { "data-testid": "home-page", class: "flex min-h-dvh flex-col",
            header { class: "navbar justify-between gap-4 bg-base-200 px-4",
                h1 { class: "shrink-0 text-lg font-bold", "Pi Mission Control" }
                span { "data-testid": "home-username", class: "truncate", "{username}" }
            }
            main { class: "flex flex-1 items-center justify-center p-4", "Nothing here yet" }
        }
    }
}
