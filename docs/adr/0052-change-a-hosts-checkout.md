# 0052: Change a host's git checkouts through the app

- Status: Accepted
- Date: 2026-12-28

## Context

The app reaches a host's files ([0046](0046-reach-every-file-of-the-hosts-user.md)) and Pi sessions
([0048](0048-start-and-read-sessions.md)), and knows the branch and commit of the checkout that the host works in
([0044](0044-confirm-registration-and-keep-git-status-in-memory.md)). It can't commit or push what an agent has changed,
or switch the branch.

The host can do all of that with the `git` command
([dev-host's 0014](https://github.com/tkislan/dev-host/blob/main/docs/adr/0014-change-checkouts-through-the-git-command.md)
says what each action does).

## Decision

There are 13 calls, each with a REST endpoint under `/api/hosts/{name}/git`:

| Request | Call | Success |
|---|---|---|
| `GET /changes` | `gitListChanges` | 200 with the staged, unstaged and conflicted files |
| `GET /branches` | `gitListBranches` | 200 with the local branches and those that only a remote has |
| `POST /stage` | `gitStage` | 204 |
| `POST /unstage` | `gitUnstage` | 204 |
| `POST /reject` | `gitReject` | 204 |
| `POST /commit` | `gitCommit` | 204 |
| `POST /pull` | `gitPull` | 204 |
| `POST /push` | `gitPush` | 204 |
| `POST /sync` | `gitSync` | 204 |
| `POST /checkout` | `gitCheckout` | 200 with the outcome |
| `GET /stash` | `gitListStash` | 200 with the entries of git's stash |
| `DELETE /stash` | `gitDropStash` | 204 |
| `POST /stash/restore` | `gitRestoreStash` | 204 |

The input is in the query of a `GET` or `DELETE`, and in the JSON body of a `POST`. Its `directory` can name any
checkout that the host's user can reach, as with files (0046).

A checkout that would overwrite uncommitted changes is a result, not a failure. It answers 200 with the outcome
`blocked` and the names of the files in the way, and nothing has changed. The client can then send it again and say
whether to stash, merge or discard the files that are in the way by then. Discard can therefore delete a change that an
agent has made in the meantime.

When git refuses an action, such as a commit with nothing staged, the app answers 502 with git's own message.

A git action has the same 60 seconds as every other call ([0045](0045-send-file-contents-as-base64-in-the-json.md)),
although the host gives each git command 2 minutes.

A host that stops interrupts its git actions, as Ctrl-C does in a terminal. The app then answers 503.

An action that failed can still have happened, or have changed files. A client therefore never repeats one
automatically, and lists the changes again after each action, also after a failed one.

## Alternatives

- **A longer limit for git actions.** Fewer slow commits and pushes would get a 504. The user turned down 5 minutes. A
  connection can still fail during a call, so a client would have to look at what happened anyway.
- **Cancelling a running action from the app.** Nobody would have to wait for a hook that hangs. But it needs another
  call and a way to name the running action, so it is left out for now.
- **Answering a blocked checkout with a failure status, such as 409.** The status alone would tell that the branch is
  still the old one. But a failed call carries only a message and a reason, so the names of the files would need an
  error of their own.

## Consequences

After a 504, or a 503 because the connection failed, a slow commit or push can still finish. The response doesn't say
whether it did.

A pull or checkout that is interrupted while git updates files can leave some of them updated.

Restoring a stash entry with conflicts fails, but has changed files.

A checkout can lose staged changes without an error, when the branch has a file in place of their folder.
