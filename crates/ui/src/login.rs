use dioxus::prelude::*;

/// Asks for a username and a password. It doesn't send them anywhere yet.
#[component]
pub fn LoginPage() -> Element {
    rsx! {
        main { class: "flex min-h-dvh items-center justify-center p-4",
            form {
                "data-testid": "login-form",
                class: "flex w-full max-w-sm flex-col gap-4",
                onsubmit: |event| event.prevent_default(),
                h1 { class: "text-center text-2xl font-bold", "Pi Mission Control" }
                label { class: "flex flex-col gap-1",
                    "Username"
                    input {
                        "data-testid": "login-username",
                        class: "input w-full",
                        name: "username",
                        autocomplete: "username",
                    }
                }
                label { class: "flex flex-col gap-1",
                    "Password"
                    input {
                        "data-testid": "login-password",
                        class: "input w-full",
                        name: "password",
                        r#type: "password",
                        autocomplete: "current-password",
                    }
                }
                button { "data-testid": "login-button", class: "btn btn-primary", "Login" }
            }
        }
    }
}
