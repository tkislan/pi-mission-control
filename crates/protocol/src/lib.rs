//! Messages exchanged between the server, its UI clients, and hosts.

mod object;

use std::fmt;
use std::num::NonZeroU16;

pub use object::Object;
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::de::{Error, IntoDeserializer};
use serde::{Deserialize, Deserializer, Serialize};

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
    /// Replaces the list of open terminals that the host sent before.
    Terminals {
        jsonrpc: JsonRpcVersion,
        params: TerminalList,
    },
    /// What an attached terminal shows next. After `attachTerminal`, this first clears and redraws the screen.
    TerminalOutput {
        jsonrpc: JsonRpcVersion,
        params: TerminalText,
    },
    /// The terminal's shell has ended.
    TerminalEnded {
        jsonrpc: JsonRpcVersion,
        params: TerminalId,
    },
}

/// Anything that the server sends to a host. `type` says whether the host has to answer.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ServerMessage {
    Call(ServerRequest),
    Notification(ServerNotification),
}

/// A JSON-RPC 2.0 notification from the server to a host.
#[derive(Debug, Serialize, JsonSchema)]
#[serde(tag = "method", rename_all = "camelCase")]
pub enum ServerNotification {
    /// The server has accepted and saved the host's registration.
    Registered { jsonrpc: JsonRpcVersion },
    /// Opens the terminal if there is none with this ID, and attaches to it.
    OpenTerminal {
        jsonrpc: JsonRpcVersion,
        params: TerminalSize,
    },
    /// Resizes the terminal, and starts sending its output. If it has ended, the host sends `terminalEnded` again.
    AttachTerminal {
        jsonrpc: JsonRpcVersion,
        params: TerminalSize,
    },
    ResizeTerminal {
        jsonrpc: JsonRpcVersion,
        params: TerminalSize,
    },
    /// Types into the terminal.
    WriteTerminal {
        jsonrpc: JsonRpcVersion,
        params: TerminalText,
    },
}

/// A JSON-RPC 2.0 call from the server to a host.
///
/// A relative path in `params` starts at the folder the host was started in. The `paths` of a git call
/// start at the checkout's root instead.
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
    /// Answered with a `StartedSession` once Pi has accepted the prompt.
    StartSession {
        jsonrpc: JsonRpcVersion,
        id: u32,
        params: StartSessionParams,
    },
    /// Answered with `null` once Pi has queued the prompt or started a run with it.
    SendPrompt {
        jsonrpc: JsonRpcVersion,
        id: u32,
        params: SendPromptParams,
    },
    /// Answered with a `SessionList`.
    ListSessions { jsonrpc: JsonRpcVersion, id: u32 },
    /// Answered with a `SessionTranscript`.
    ReadSession {
        jsonrpc: JsonRpcVersion,
        id: u32,
        params: SessionParams,
    },
    /// Answered with a `GitChanges`.
    GitListChanges {
        jsonrpc: JsonRpcVersion,
        id: u32,
        params: GitDirectoryParams,
    },
    /// Answered with a `GitBranchList`.
    GitListBranches {
        jsonrpc: JsonRpcVersion,
        id: u32,
        params: GitDirectoryParams,
    },
    /// Answered with `null`.
    GitStage {
        jsonrpc: JsonRpcVersion,
        id: u32,
        params: GitPathsParams,
    },
    /// Answered with `null`.
    GitUnstage {
        jsonrpc: JsonRpcVersion,
        id: u32,
        params: GitPathsParams,
    },
    /// Answered with `null`.
    GitReject {
        jsonrpc: JsonRpcVersion,
        id: u32,
        params: GitPathsParams,
    },
    /// Answered with `null`.
    GitCommit {
        jsonrpc: JsonRpcVersion,
        id: u32,
        params: GitCommitParams,
    },
    /// Answered with `null`.
    GitPull {
        jsonrpc: JsonRpcVersion,
        id: u32,
        params: GitDirectoryParams,
    },
    /// Answered with `null`.
    GitPush {
        jsonrpc: JsonRpcVersion,
        id: u32,
        params: GitDirectoryParams,
    },
    /// Answered with `null`.
    GitSync {
        jsonrpc: JsonRpcVersion,
        id: u32,
        params: GitDirectoryParams,
    },
    /// Answered with a `GitCheckoutResult`.
    GitCheckout {
        jsonrpc: JsonRpcVersion,
        id: u32,
        params: GitCheckoutParams,
    },
    /// Answered with a `GitStashList`.
    GitListStash {
        jsonrpc: JsonRpcVersion,
        id: u32,
        params: GitDirectoryParams,
    },
    /// Answered with `null`.
    GitDropStash {
        jsonrpc: JsonRpcVersion,
        id: u32,
        params: GitStashParams,
    },
    /// Answered with `null`.
    GitRestoreStash {
        jsonrpc: JsonRpcVersion,
        id: u32,
        params: GitStashParams,
    },
    /// Answered with a `PullRequest`, or with `null` when the host can't get one.
    ReadPullRequest {
        jsonrpc: JsonRpcVersion,
        id: u32,
        params: GitDirectoryParams,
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
            generator.subschema_for::<StartedSession>(),
            generator.subschema_for::<SessionList>(),
            generator.subschema_for::<SessionTranscript>(),
            generator.subschema_for::<GitChanges>(),
            generator.subschema_for::<GitBranchList>(),
            generator.subschema_for::<GitCheckoutResult>(),
            generator.subschema_for::<GitStashList>(),
            generator.subschema_for::<PullRequest>(),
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
    /// Identifies the host among its user's hosts. One or more of `a`-`z`, `0`-`9`, `-`, and `_`.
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

#[derive(Debug, Deserialize, JsonSchema)]
pub struct TerminalList {
    pub ids: Vec<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct TerminalId {
    pub id: String,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct TerminalText {
    pub id: String,
    pub data: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct TerminalSize {
    pub id: String,
    pub columns: NonZeroU16,
    pub rows: NonZeroU16,
}

/// What a UI client sends over the WebSocket of a terminal. It gets the terminal's output as plain text.
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TerminalInput {
    /// `Open` or `Attach` must be the first message on a connection.
    Open {
        columns: NonZeroU16,
        rows: NonZeroU16,
    },
    Attach {
        columns: NonZeroU16,
        rows: NonZeroU16,
    },
    Resize {
        columns: NonZeroU16,
        rows: NonZeroU16,
    },
    Write(String),
}

/// What `HEAD` points to in a git checkout.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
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
#[serde(rename_all = "camelCase")]
pub struct WriteFileParams {
    pub path: String,
    /// The file's whole content in base64: the standard alphabet of RFC 4648 section 4, padded.
    pub content: String,
    /// The SHA-256 of the content that this one replaces, in the same base64.
    ///
    /// The call fails with `changed`, and writes nothing, when the file is gone or has neither that content nor the
    /// new one. Without it, the host writes in any case.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "String")]
    pub expected_sha256: Option<String>,
}

/// The `result` of a `readFile` call.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ReadFileResult {
    /// The file's whole content in base64: the standard alphabet of RFC 4648 section 4, padded.
    pub content: String,
}

/// The entries of a directory.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
pub struct DirectoryListing {
    pub entries: Vec<DirectoryEntry>,
}

/// One entry of a directory.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
pub struct DirectoryEntry {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: EntryKind,
}

/// What a directory entry is, without following a symlink.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum EntryKind {
    File,
    Directory,
    Symlink,
    Other,
}

/// A prompt, as the `params` of a `startSession` call or the body of a REST request.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct StartSessionParams {
    #[serde(deserialize_with = "not_blank")]
    pub prompt: String,
}

fn not_blank<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let text = String::deserialize(deserializer)?;
    if text.trim().is_empty() {
        return Err(D::Error::custom("must not be blank"));
    }
    Ok(text)
}

/// The `params` of a `sendPrompt` call.
#[derive(Debug, Serialize, JsonSchema)]
pub struct SendPromptParams {
    /// Pi's own ID of the session, which can have ended.
    pub id: String,
    pub prompt: String,
}

/// The `result` of a `startSession` call.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct StartedSession {
    /// Pi's own ID of the session.
    pub id: String,
}

/// The `params` of a `readSession` call.
#[derive(Debug, Serialize, JsonSchema)]
pub struct SessionParams {
    /// Pi's own ID of the session.
    pub id: String,
}

/// The Pi sessions of the folder the host was started in, the latest activity first.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
pub struct SessionList {
    pub sessions: Vec<SessionSummary>,
}

/// One session of a list.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SessionSummary {
    /// Pi's own ID of the session.
    pub id: String,
    /// The start of the first prompt.
    pub title: String,
    /// The time of the latest activity, in ISO 8601.
    pub modified_at: String,
    /// Whether the host itself is running the session.
    pub running: bool,
}

/// The prompts, answers and tool results of a session's current branch, as far as Pi has stored them.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
pub struct SessionTranscript {
    /// Whether the host itself is running the session.
    pub running: bool,
    /// The oldest first.
    pub entries: Vec<TranscriptEntry>,
    /// The prompts that wait until the agent has finished, the next one first.
    // A host from before `sendPrompt` leaves it out.
    #[serde(default)]
    pub queued: Vec<String>,
}

/// One message without its images, with Pi's ID of the entry and its time in ISO 8601.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum TranscriptEntry {
    User {
        id: String,
        timestamp: String,
        text: String,
    },
    Assistant {
        id: String,
        timestamp: String,
        content: Vec<AssistantContent>,
        /// Why the answer failed or was aborted.
        #[serde(skip_serializing_if = "Option::is_none")]
        error: Option<String>,
    },
    ToolResult {
        id: String,
        timestamp: String,
        tool_call_id: String,
        text: String,
        is_error: bool,
    },
}

/// One block of an assistant's answer.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum AssistantContent {
    Text {
        text: String,
    },
    Thinking {
        text: String,
    },
    ToolCall {
        id: String,
        name: String,
        arguments: serde_json::Value,
    },
}

/// Names a git checkout, in a call's `params` or a REST request's query or body.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct GitDirectoryParams {
    /// The call applies to the checkout at or above this folder.
    pub directory: String,
}

/// The uncommitted changes of a git checkout.
///
/// A file with staged and unstaged changes is in `staged` and `unstaged`. One in conflict is only in
/// `conflicted`.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct GitChanges {
    /// The checkout's folder, with a slash at its end. All paths are relative to it.
    pub root: String,
    pub staged: Vec<GitFileChange>,
    pub unstaged: Vec<GitFileChange>,
    pub conflicted: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct GitFileChange {
    /// Relative to the checkout's root.
    pub path: String,
    pub change: GitChangeKind,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum GitChangeKind {
    Added,
    Modified,
    Deleted,
}

/// The names of a repository's branches, the latest commit first.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct GitBranchList {
    /// Missing when no branch is checked out, or it has no commit yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "String")]
    pub current: Option<String>,
    pub local: Vec<String>,
    /// Those that git knows only from a remote, without the remote's name: `topic` for `origin/topic`.
    pub remote: Vec<String>,
}

/// Names files of a git checkout, in a call's `params` or a REST request's body.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct GitPathsParams {
    /// The call applies to the checkout at or above this folder.
    pub directory: String,
    /// Relative to the checkout's root. Never empty: without paths, some git commands apply to every file.
    #[serde(deserialize_with = "not_empty")]
    #[schemars(length(min = 1))]
    pub paths: Vec<String>,
}

fn not_empty<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<String>, D::Error> {
    let list = Vec::deserialize(deserializer)?;
    if list.is_empty() {
        return Err(D::Error::custom("must not be empty"));
    }
    Ok(list)
}

/// The message of a new commit, in a call's `params` or a REST request's body.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct GitCommitParams {
    /// The call applies to the checkout at or above this folder.
    pub directory: String,
    pub message: String,
}

/// The branch to switch to, in a call's `params` or a REST request's body.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct GitCheckoutParams {
    /// The call applies to the checkout at or above this folder.
    pub directory: String,
    /// A local branch, or one that git knows from a remote, without the remote's name.
    pub branch: String,
    /// What to do with changed, new or ignored files that the branch would overwrite. Without it, they
    /// stop the checkout.
    /// - `stash`: puts them into the stash and leaves them there. It doesn't keep a `git rm --cached`, and
    ///   makes no entry when they have no other change.
    /// - `merge`: combines them with the branch's versions, and drops a staged version that differs from
    ///   the one on disk. Fails before the switch when one is staged as deleted or renamed.
    /// - `discard`: replaces them with the branch's versions. The changes are gone for good.
    ///
    /// When the call fails, the files can already be in the stash.
    #[serde(
        default,
        deserialize_with = "optional_name",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "GitFilesInTheWay")]
    pub files_in_the_way: Option<GitFilesInTheWay>,
}

// serde would otherwise also read `{"discard": null}` as `discard`.
fn optional_name<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<GitFilesInTheWay>, D::Error> {
    Option::<String>::deserialize(deserializer)?
        .map(|name| GitFilesInTheWay::deserialize(name.into_deserializer()))
        .transpose()
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum GitFilesInTheWay {
    Stash,
    Merge,
    Discard,
}

/// The `result` of a `gitCheckout` call. A `blocked` checkout has changed nothing.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(
    tag = "outcome",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum GitCheckoutResult {
    Switched {
        /// Why `merge` failed after the switch, such as a conflict or a file that git didn't track. The
        /// stash keeps a copy.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[schemars(with = "String")]
        merge_error: Option<String>,
    },
    Blocked {
        /// Relative to the checkout's root. A folder stands for everything in it.
        in_the_way: Vec<String>,
    },
}

/// The entries of git's stash, the newest first.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct GitStashList {
    pub entries: Vec<GitStashEntry>,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct GitStashEntry {
    pub id: String,
    /// As `git stash list` shows it, such as `On main: In the way of topic`.
    pub description: String,
}

/// Names an entry of git's stash, in a call's `params` or a REST request's query or body.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct GitStashParams {
    /// The call applies to the checkout at or above this folder.
    pub directory: String,
    /// The `id` of a `GitStashEntry`.
    pub id: String,
}

/// The pull request of a checkout's current branch, found by the branch's name.
///
/// It is the open one, or else the newest merged or closed one, which can be from an earlier branch with
/// that name.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PullRequest {
    pub number: u32,
    pub url: String,
    pub state: PullRequestState,
    pub additions: u32,
    pub deletions: u32,
    pub changed_files: u32,
    /// Null when GitHub gives no review decision, even if someone approved.
    #[serde(deserialize_with = "Option::deserialize")]
    pub review: Option<PullRequestReview>,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum PullRequestState {
    Draft,
    Open,
    Merged,
    Closed,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum PullRequestReview {
    Approved,
    ChangesRequested,
    Required,
}

/// The JSON-RPC error object of a failed call.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct CallError {
    /// 1 for a failed operation, -32601 for a call that is unknown or doesn't match the schema.
    pub code: i32,
    pub message: String,
    /// Why the operation failed.
    // Keeps `data` out of the schema's `required`: a host sends other errors without it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<FailureReason>,
}

/// The `data` of a failed operation's error.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum FailureReason {
    NotFound,
    AlreadyExists,
    NotEmpty,
    WrongType,
    PermissionDenied,
    TooLarge,
    Changed,
    HostStopping,
    TimedOut,
    Other,
}

pub const MAXIMUM_USERNAME_CHARACTERS: usize = 25;
pub const MAXIMUM_PASSWORD_CHARACTERS: usize = 30;

/// Whether `text` has 1 to 25 characters, all of them a-z or 0-9.
///
/// The database has the same rule.
#[must_use]
pub fn is_username(text: &str) -> bool {
    (1..=MAXIMUM_USERNAME_CHARACTERS).contains(&text.len())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
}

/// Whether `text` has at most 30 characters, all of them printable ASCII.
///
/// The server also requires a minimum when it creates an account.
#[must_use]
pub fn is_password(text: &str) -> bool {
    text.len() <= MAXIMUM_PASSWORD_CHARACTERS
        && text
            .bytes()
            .all(|byte| byte.is_ascii_graphic() || byte == b' ')
}

/// What a user signs in with.
#[derive(Deserialize, Serialize)]
pub struct Credentials {
    #[serde(deserialize_with = "username")]
    pub username: String,
    #[serde(deserialize_with = "password")]
    pub password: String,
}

fn username<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let text = String::deserialize(deserializer)?;
    if !is_username(&text) {
        return Err(D::Error::custom(format_args!(
            "must have 1 to {MAXIMUM_USERNAME_CHARACTERS} characters, only lowercase letters (a-z) and digits"
        )));
    }
    Ok(text)
}

fn password<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let text = String::deserialize(deserializer)?;
    if !is_password(&text) {
        return Err(D::Error::custom(format_args!(
            "must have at most {MAXIMUM_PASSWORD_CHARACTERS} characters, only printable ASCII"
        )));
    }
    Ok(text)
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
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Host {
    pub name: String,
    pub hostname: String,
    pub state: HostState,
    /// `None` without a git repository, or without a report since the server started.
    pub git_status: Option<GitStatus>,
    /// The IDs of its open terminals. Empty while the host is offline.
    pub terminals: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum HostState {
    Online,
    Offline,
}

#[cfg(test)]
mod tests;
