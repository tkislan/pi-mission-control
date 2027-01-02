use dioxus::prelude::*;
use protocol::{Credentials, MAXIMUM_USERNAME_CHARACTERS};

/// Asks for a username and a password, and says why the last sign-in failed.
#[component]
pub fn LoginPage(
    mut username: Signal<String>,
    mut password: Signal<String>,
    error: Option<&'static str>,
    on_sign_in: EventHandler<Credentials>,
) -> Element {
    rsx! {
        main { class: "flex min-h-dvh items-center justify-center bg-base-200 p-4",
            form {
                "data-testid": "login-form",
                class: "flex w-full max-w-sm flex-col gap-4 rounded-box bg-base-100 p-6 ring-1 ring-base-300",
                onsubmit: move |event| {
                    event.prevent_default();
                    on_sign_in.call(Credentials { username: username(), password: password() });
                },
                h1 { class: "text-center text-xl font-medium", "Pi Mission Control" }
                label { class: "flex flex-col gap-1",
                    "Username"
                    input {
                        "data-testid": "login-username",
                        class: "input w-full",
                        name: "username",
                        autocomplete: "username",
                        autocapitalize: "none",
                        maxlength: MAXIMUM_USERNAME_CHARACTERS,
                        value: username,
                        oninput: move |event| username.set(event.value()),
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
                        value: password,
                        oninput: move |event| password.set(event.value()),
                    }
                }
                if let Some(error) = error {
                    div {
                        "data-testid": "login-error",
                        class: "alert alert-soft alert-error",
                        role: "alert",
                        "{error}"
                    }
                }
                button { "data-testid": "login-button", class: "btn btn-primary", "Login" }
            }
        }
    }
}
