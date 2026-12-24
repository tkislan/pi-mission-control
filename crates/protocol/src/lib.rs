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
    /// Replaces the git status that the host sent before.
    GitStatus {
        jsonrpc: JsonRpcVersion,
        params: GitStatusReport,
    },
}

/// A JSON-RPC 2.0 notification from the server to a host.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(tag = "method", rename_all = "camelCase")]
pub enum ServerNotification {
    /// The server has accepted and saved the host's registration.
    Registered { jsonrpc: JsonRpcVersion },
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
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

#[derive(Debug, Deserialize, JsonSchema)]
pub struct GitStatusReport {
    /// Null when the host's folder isn't in a git repository.
    // serde would otherwise read a missing field as `None`, which the schema refuses.
    #[serde(deserialize_with = "Option::deserialize")]
    pub status: Option<GitStatus>,
}

/// What `HEAD` points to in a git checkout.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
#[serde(tag = "head", rename_all = "camelCase")]
pub enum GitStatus {
    Branch {
        branch: String,
        commit: String,
    },
    Detached {
        commit: String,
    },
    /// A branch without a commit, as after `git init`.
    Unborn,
}

/// A host that has registered at least once.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Host {
    pub name: String,
    pub hostname: String,
    pub state: HostState,
    /// `None` without a git repository, or without a report since the server started.
    pub git_status: Option<GitStatus>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum HostState {
    Online,
    Offline,
}

#[cfg(test)]
mod tests {
    use schemars::generate::SchemaSettings;

    use super::*;

    #[test]
    fn the_committed_schemas_match_the_types() {
        let generator = || SchemaSettings::default().for_serialize().into_generator();

        for (committed, generated) in [
            (
                include_str!("../host-notification.schema.json"),
                generator().into_root_schema_for::<HostNotification>(),
            ),
            (
                include_str!("../server-notification.schema.json"),
                generator().into_root_schema_for::<ServerNotification>(),
            ),
        ] {
            let committed: serde_json::Value = serde_json::from_str(committed).unwrap();

            assert_eq!(
                committed,
                generated.to_value(),
                "the command in AGENTS.md updates the schemas"
            );
        }
    }

    #[test]
    fn refuses_a_git_status_message_without_a_status() {
        let message = r#"{"jsonrpc": "2.0", "method": "gitStatus", "params": {}}"#;

        let error = serde_json::from_str::<HostNotification>(message).unwrap_err();

        assert!(
            error.to_string().contains("missing field `status`"),
            "{error}"
        );
    }
}
