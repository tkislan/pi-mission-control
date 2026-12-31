use dioxus::prelude::*;
use protocol::SignedIn;

use crate::api;

pub enum Visitor {
    SignedOut { error: Option<&'static str> },
    SignedIn(SignedIn),
}

impl Visitor {
    pub fn after_failure(error: &gloo_net::Error) -> Self {
        error!("the sign-in request failed: {error}");
        Self::SignedOut {
            error: Some("Something went wrong. Try again."),
        }
    }
}

pub async fn load_or_sign_out<T>(
    mut visitor: Signal<Option<Visitor>>,
    request: impl Future<Output = Result<T, api::Failure>>,
) -> Result<T, &'static str> {
    request.await.map_err(|failure| match failure {
        api::Failure::SignedOut => {
            visitor.set(Some(Visitor::SignedOut { error: None }));
            "You are signed out."
        }
        api::Failure::Message(message) => message,
    })
}
