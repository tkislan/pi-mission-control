# 0062: Let a write name the content that it replaces

- Status: Accepted
- Date: 2027-01-02

## Context

A user and the agent can work on the same file of a host. The file can then change after the user opened it and before
they save it. Nothing detected that ([0045](0045-send-file-contents-as-base64-in-the-json.md)), so saving would have
silently undone what the agent had just written.

## Decision

A `writeFile` call can have `expectedSha256`: the SHA-256 of the content that it replaces, in the same base64 as
`content`. The host reads the file right before it writes, and compares. If the file is gone or has other content, the
host writes nothing, and the call fails with the reason `changed`. A file above 2 MiB can't have been read through the
app (0045), so it counts as changed too.

A file that already has the new content counts as written. The answer to a write can get lost, and the same write then
succeeds when it is sent again, instead of reporting the user's own change.

Over REST, the hash is the file's `ETag`, in quotes:

- `GET /api/hosts/{name}/file` answers with the `ETag` of the content. `PUT` answers 204 with the `ETag` of the content
  it wrote, so the next write can name that without reading the file first.
- `PUT` with an `ETag` in `If-Match` passes the hash on to the host, and answers 412 if the call fails with `changed`.
- `If-Match` has to be exactly one such `ETag`. Anything else answers 400 without a call to the host, also what
  [HTTP allows](https://www.rfc-editor.org/rfc/rfc9110#section-13.1.1) there: `*` and a list.

Without `If-Match`, the host writes in any case. A user who knows about the change can overwrite it that way.

## Alternatives

- **Letting the web UI read the file again right before it saves.** About 20 lines, and no change to the protocol. But a
  change that the agent makes during the upload would be lost, and an upload can take seconds: at 512 KiB a second, a
  file of 2 MiB took 5.5 seconds (0045).

## Consequences

This supersedes the sentence in 0045 that the last write wins. It now does so only without `If-Match`.

The check isn't a lock. Between the host's comparison and its write, a few milliseconds are unprotected. What another
program on the host, such as the agent, writes to the file in that time is lost. Another write from the app can't come
in between, because a host carries out one file operation at a time (0045).

A change on the host is noticed only when someone saves, not while they edit.
