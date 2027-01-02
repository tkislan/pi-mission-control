//! Shows components and screens one at a time, each with fixed data, to look at and to test.

use dioxus::prelude::*;
use protocol::{GitStatus, SessionSummary, SessionTranscript};
use serde_json::{Value, json};
use ui::{
    FileBrowser, FileLink, FileText, Folder, HomePage, HostCard, LoginPage, OpenSession, Panels,
    SessionDetails, SessionList, SessionPage, Styles, Tab, UrlState, Workspace,
};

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
            Workspace {
                url_state: UrlState::default(),
                left: session_list(),
                right: rsx! {
                    SessionDetails { git_status: Err("Open a session to see its details") }
                },
                HomePage {}
            }
        }
    }),
    ("session-page", || session_page(Panels::default())),
    ("session-page-details", || {
        session_page(Panels {
            right: Some(Tab::Details),
            ..Panels::default()
        })
    }),
    ("session-page-files", || {
        session_page(Panels {
            right: Some(Tab::Files),
            file: Some("src/login.rs".to_owned()),
            ..Panels::default()
        })
    }),
];

const PROMPT: &str =
    "The login page keeps showing the old error while I type a new password. Can you fix that?";

const OPEN_FILE: &str = r#"use protocol::Credentials;

/// Says why the form can't be sent yet.
pub fn problem_with(credentials: &Credentials) -> Option<&'static str> {
    // The server checks the same limit again.
    if credentials.password.len() > 30 {
        return Some("This password is too long.");
    }
    None
}
"#;

fn session_list() -> Element {
    rsx! {
        SessionList { username: "someone",
            HostCard { name: "build-box", sessions: Ok(sessions()) }
            HostCard { name: "laptop", sessions: Err("Offline") }
        }
    }
}

fn session_page(panels: Panels) -> Element {
    let git_status = GitStatus::Branch {
        branch: "clear-login-error".to_owned(),
        commit: "3f9c2d17b0e84a65c1d2f7a9e6b3840512cd7fe8".to_owned(),
    };
    let session = OpenSession {
        host: "build-box".to_owned(),
        id: "a".to_owned(),
    };

    let right = match panels.tab() {
        Tab::Files => file_browser(),
        // A terminal needs a server.
        Tab::Details | Tab::Terminal(_) => rsx! {
            SessionDetails { git_status: Ok(Some(git_status)) }
        },
    };

    rsx! {
        Workspace {
            url_state: UrlState { session: Some(session), panels },
            terminals: vec!["k3x9".to_owned(), "p07a".to_owned()],
            left: session_list(),
            right,
            SessionPage { host: "build-box", transcript: Ok(transcript()) }
        }
    }
}

fn file_browser() -> Element {
    rsx! {
        FileBrowser {
            tree: rsx! {
                ul {
                    Folder { name: "docs", is_open: false, onclick: |_| {} }
                    Folder { name: "src", is_open: true, onclick: |_| {},
                        ul {
                            Folder { name: "pages", is_open: false, onclick: |_| {} }
                            FileLink { name: "login.rs", path: "src/login.rs" }
                            FileLink { name: "main.rs", path: "src/main.rs" }
                        }
                    }
                    FileLink { name: "Cargo.toml", path: "Cargo.toml" }
                    FileLink { name: "README.md", path: "README.md" }
                }
            },
            FileText { path: "src/login.rs", text: OPEN_FILE }
        }
    }
}

fn sessions() -> Vec<SessionSummary> {
    let sessions = json!([
        {"id": "a", "title": PROMPT, "modifiedAt": "", "running": true},
        {"id": "b", "title": "Update the dependencies", "modifiedAt": "", "running": false},
    ]);
    serde_json::from_value(sessions).expect("the sessions have the protocol's format")
}

// Longer than every screen in the tests, because Chromium moves a transcript that fits on one back to
// its top.
fn transcript() -> SessionTranscript {
    let failed_search = "/bin/bash: line 1: rg: command not found\n\nCommand exited with code 127";
    let failed_edit = "Validation failed for tool \"edit\":\n  - edits.0.oldText: missing";
    let old_text = "password.set(event.value())";
    let new_text = "password.set(event.value());\non_edit.call(());";
    let last_text = "## Done\n\n\
        The old error now disappears as soon as someone types.\n\n\
        - `LoginPage` has a new `on_edit` handler\n\
        - All **4 tests** pass\n\n\
        ```rust\non_edit: EventHandler<()>,\n```\n\n\
        | File | Change |\n\
        |---|---|\n\
        | `crates/server/src/dev_host_tests/files/mod.rs` | +3 −1 |";
    let explanation = "The page kept the server's last answer, and only the next answer replaced it.\n\n\
        1. Someone signs in with a wrong password, and the server refuses it.\n\
        2. The page shows the error above the form.\n\
        3. They type a new password. Nothing asks the server again yet, so the error stays.\n\
        4. They submit the form, and the new answer replaces the error.\n\n\
        Now the third step clears the error. It is gone with the first key they press, and comes \
        back only when the server refuses the new password too.";

    let transcript = json!({"running": true, "entries": [
        answer(&json!([{"type": "text", "text": "The tests failed again after the last change."}])),
        prompt(&format!("{PROMPT}\n\n1. Find the cause\n2. Fix it\n3. Add a test\n4. Run all tests")),
        answer(&json!([
            {"type": "thinking", "text": "Only the next answer replaces it.\nWhere is it set?"},
            call("1", "bash", &json!({"command": "rg login-error"})),
            call("2", "read", &json!({"path": "src/login.rs", "limit": 2})),
        ])),
        result("1", true, failed_search),
        result("2", false, "use dioxus::prelude::*;\nuse protocol::Credentials;"),
        answer(&json!([
            {"type": "text", "text": "I'll clear the message as soon as someone types."},
            call("3", "edit", &json!({"path": "src/login.rs", "edits": [{"newText": new_text}]})),
        ])),
        result("3", true, failed_edit),
        answer(&json!([
            call("4", "edit", &json!({
                "path": "src/login.rs",
                "edits": [{"oldText": old_text, "newText": new_text}],
            })),
            call("5", "write", &json!({"path": "notes.md", "content": "- Clear it\n- Test it"})),
            call("6", "grep", &json!({"pattern": "on_edit"})),
            call("7", "read", &json!({"path": "notes.md"})),
        ])),
        result("4", false, "Successfully replaced 1 block(s) in src/login.rs."),
        result("5", false, "Successfully wrote to notes.md"),
        result("6", false, "src/login.rs:49: on_edit.call(());"),
        result("7", false, "- Clear it\n- Test it"),
        answer(&json!([{"type": "text", "text": last_text}])),
        prompt("Why did it stay?"),
        answer(&json!([{"type": "text", "text": explanation}])),
        prompt("Now commit it.\nDon't push it yet."),
        {
            "type": "assistant",
            "id": "",
            "timestamp": "",
            "content": [],
            "error": "The model is overloaded",
        },
    ]});
    serde_json::from_value(transcript).expect("the transcript has the protocol's format")
}

fn prompt(text: &str) -> Value {
    json!({"type": "user", "id": "", "timestamp": "", "text": text})
}

fn answer(content: &Value) -> Value {
    json!({"type": "assistant", "id": "", "timestamp": "", "content": content})
}

fn call(id: &str, name: &str, arguments: &Value) -> Value {
    json!({"type": "toolCall", "id": id, "name": name, "arguments": arguments})
}

fn result(call_id: &str, is_error: bool, text: &str) -> Value {
    json!({
        "type": "toolResult",
        "id": "",
        "timestamp": "",
        "toolCallId": call_id,
        "text": text,
        "isError": is_error,
    })
}

#[derive(Clone, PartialEq, Routable)]
enum Route {
    #[route("/?:..story")]
    Gallery { story: String },
}

fn main() {
    dioxus::launch(|| {
        rsx! {
            Styles { Router::<Route> {} }
        }
    });
}

#[component]
fn Gallery(story: String) -> Element {
    let story = STORIES.iter().find(|(name, _)| *name == story);

    rsx! {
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
