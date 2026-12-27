//! Messages exchanged between the server, its UI clients, and hosts.

use std::fmt;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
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

/// A JSON-RPC 2.0 call from the server to a host.
///
/// A relative path in `params` starts at the folder the host was started in.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(tag = "method", rename_all = "camelCase")]
pub enum ServerRequest {
    /// Answered with a `DirectoryListing`.
    ListDirectory {
        jsonrpc: JsonRpcVersion,
        id: u32,
        params: PathParams,
    },
    /// Answered with a `ReadFileResult`.
    ReadFile {
        jsonrpc: JsonRpcVersion,
        id: u32,
        params: PathParams,
    },
    /// Answered with `null`.
    WriteFile {
        jsonrpc: JsonRpcVersion,
        id: u32,
        params: WriteFileParams,
    },
    /// Answered with `null`.
    DeleteFile {
        jsonrpc: JsonRpcVersion,
        id: u32,
        params: PathParams,
    },
    /// Answered with `null`.
    CreateDirectory {
        jsonrpc: JsonRpcVersion,
        id: u32,
        params: RecursiveParams,
    },
    /// Answered with `null`.
    DeleteDirectory {
        jsonrpc: JsonRpcVersion,
        id: u32,
        params: RecursiveParams,
    },
}

/// A host's answer to the `ServerRequest` with the same `id`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum HostResponse {
    // Tried before `Result`, so that an answer with a result and a valid error is a failure.
    Error {
        jsonrpc: JsonRpcVersion,
        id: u32,
        error: CallError,
    },
    Result {
        jsonrpc: JsonRpcVersion,
        id: u32,
        /// To be read as the type that belongs to the call's method.
        #[schemars(schema_with = "any_result")]
        result: serde_json::Value,
    },
}

fn any_result(generator: &mut SchemaGenerator) -> Schema {
    json_schema!({
        "anyOf": [
            generator.subschema_for::<DirectoryListing>(),
            generator.subschema_for::<ReadFileResult>(),
            { "type": "null" },
        ]
    })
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

/// Names a file or directory, in a call's `params` or a REST request's query.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct PathParams {
    pub path: String,
}

/// Names a directory to create or delete, in a call's `params` or a REST request's query.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct RecursiveParams {
    pub path: String,
    /// Creates missing parents and accepts an existing directory, or deletes one with its contents.
    #[serde(default)]
    pub recursive: bool,
}

/// The `params` of a `writeFile` call.
#[derive(Debug, Serialize, JsonSchema)]
pub struct WriteFileParams {
    pub path: String,
    /// The file's whole content in base64: the standard alphabet of RFC 4648 section 4, padded.
    pub content: String,
}

/// The `result` of a `readFile` call.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ReadFileResult {
    /// The file's whole content in base64: the standard alphabet of RFC 4648 section 4, padded.
    pub content: String,
}

/// The entries of a directory.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct DirectoryListing {
    pub entries: Vec<DirectoryEntry>,
}

/// One entry of a directory.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct DirectoryEntry {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: EntryKind,
}

/// What a directory entry is, without following a symlink.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum EntryKind {
    File,
    Directory,
    Symlink,
    Other,
}

/// The JSON-RPC error object of a failed call.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct CallError {
    /// 1 for a failed file operation, -32601 for a call that is unknown or doesn't match the schema.
    pub code: i32,
    pub message: String,
    /// Why a file operation failed.
    // Keeps `data` out of the schema's `required`: a host sends other errors without it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<FailureReason>,
}

/// The `data` of a failed file operation's error.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum FailureReason {
    NotFound,
    AlreadyExists,
    NotEmpty,
    WrongType,
    PermissionDenied,
    TooLarge,
    Other,
}

/// The database has the same limit.
pub const MAXIMUM_USERNAME_CHARACTERS: usize = 25;

/// What a user signs in with.
#[derive(Deserialize, Serialize)]
pub struct Credentials {
    pub username: String,
    pub password: String,
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credentials")
            .field("username", &self.username)
            .finish_non_exhaustive()
    }
}

/// The user who is signed in.
#[derive(Debug, Deserialize, Serialize)]
pub struct SignedIn {
    pub username: String,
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
mod tests;
