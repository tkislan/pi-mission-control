//! Messages exchanged between the server, its UI clients, and hosts.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A JSON-RPC 2.0 notification from a host to the server.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(tag = "method", rename_all = "camelCase")]
pub enum HostNotification {
    /// Must be the first message on a connection.
    Register {
        jsonrpc: JsonRpcVersion,
        params: Registration,
    },
}

#[derive(Debug, Deserialize, JsonSchema)]
#[schemars(inline)]
pub enum JsonRpcVersion {
    #[serde(rename = "2.0")]
    V2,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct Registration {
    /// Identifies the host among its user's hosts. Must not be blank.
    pub name: String,
    pub hostname: String,
}

/// A host that has registered at least once.
#[derive(Debug, Serialize)]
pub struct Host {
    pub name: String,
    pub hostname: String,
    pub state: HostState,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum HostState {
    Online,
    Offline,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_committed_schema_matches_the_types() {
        let committed: serde_json::Value =
            serde_json::from_str(include_str!("../host-notification.schema.json")).unwrap();

        assert_eq!(
            committed,
            schemars::schema_for!(HostNotification).to_value(),
            "the command in AGENTS.md updates the schema"
        );
    }
}
