use dioxus::prelude::*;
use protocol::{Host, HostState};
use ui::{HostCard, SessionList};

use super::online_host::OnlineHost;
use crate::visitor::Visitor;

/// Fills the [`SessionList`] with the signed-in user, the hosts, and their sessions.
#[component]
pub fn SessionListContainer(hosts: Resource<Result<Vec<Host>, &'static str>>) -> Element {
    let visitor = use_context::<Signal<Option<Visitor>>>();
    let Some(Visitor::SignedIn(user)) = &*visitor.read() else {
        return rsx! {};
    };
    let answer = hosts.read();
    let hosts = match &*answer {
        None => Err("Loading…"),
        Some(Err(message)) => Err(*message),
        Some(Ok(hosts)) if hosts.is_empty() => Err("No host has connected yet"),
        Some(Ok(hosts)) => Ok(hosts),
    };

    rsx! {
        SessionList { username: user.username.clone(),
            match hosts {
                Err(message) => rsx! {
                    p { class: "opacity-70", "{message}" }
                },
                Ok(hosts) => rsx! {
                    for host in hosts {
                        match host.state {
                            HostState::Online => rsx! {
                                OnlineHost {
                                    key: "{host.name}",
                                    name: host.name.clone(),
                                    terminals: host.terminals.clone(),
                                }
                            },
                            HostState::Offline => rsx! {
                                HostCard {
                                    key: "{host.name}",
                                    name: host.name.clone(),
                                    sessions: Err("Offline"),
                                }
                            },
                        }
                    }
                },
            }
        }
    }
}
