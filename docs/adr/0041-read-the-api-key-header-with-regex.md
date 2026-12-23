# 0041: Read the API key from its header with a regular expression

- Status: Accepted
- Date: 2026-12-23

## Context

A client sends its API key as `Authorization: Bearer <key>` ([0004](0004-api-key-pairing.md)). The server accepted only
that exact spelling. [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110#section-11.1) allows any case for `Bearer`, and
one or more spaces after it.

## Decision

The server matches the header against one pattern from the [`regex`](https://crates.io/crates/regex) crate, which
captures the key. The pattern ignores the case of `Bearer`, and accepts only a key of printable ASCII without spaces.

## Alternatives

- **The standard library.** No dependency, but separate steps to split the header, compare the scheme, trim the spaces,
  and check the key.
- **`TypedHeader` from `axum-extra`**, which [0023](0023-server-libraries.md) already picks for cookies. It ignores the
  case too, but the key would still need its own check.

## Consequences

The crates that `regex` needs were in `Cargo.lock` already, through the web UI. The server now contains them too.
