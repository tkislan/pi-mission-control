//! Shows components and screens one at a time, each with fixed data, to look at and to test.

use dioxus::prelude::*;
use ui::{HomePage, LoginPage, Styles};

type Story = (&'static str, fn() -> Element);

const STORIES: &[Story] = &[
    ("login-page", || {
        rsx! {
            LoginPage {
                username: use_signal(String::new),
                password: use_signal(String::new),
                on_sign_in: |_| {},
            }
        }
    }),
    ("login-page-error", || {
        rsx! {
            LoginPage {
                username: use_signal(|| "someone".to_owned()),
                password: use_signal(String::new),
                error: "Wrong username or password.",
                on_sign_in: |_| {},
            }
        }
    }),
    ("home-page", || {
        rsx! {
            HomePage { username: "someone" }
        }
    }),
];

fn main() {
    dioxus::launch(Gallery);
}

#[component]
fn Gallery() -> Element {
    let route = history().current_route();
    let requested = route.trim_start_matches("/?");
    let story = STORIES.iter().find(|(name, _)| *name == requested);

    rsx! {
        Styles {}
        if let Some((_, story)) = story {
            {story()}
        } else {
            ul { class: "menu",
                for (name, _) in STORIES {
                    li {
                        a { href: "/?{name}", "{name}" }
                    }
                }
            }
        }
    }
}
