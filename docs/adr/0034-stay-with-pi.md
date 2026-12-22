# 0034: Stay with Pi as the agent, not goose or Rig

- Status: Accepted
- Date: 2026-12-22

## Context

An agent written in Rust would let the host share the app's language and its protocol types. goose and Rig both are,
and both send their questions as structured forms, while Pi's extensions ask through
[plain dialogs](https://github.com/tkislan/dev-host/blob/main/docs/kb/pi-questions.md).

## Decision

The agent stays Pi, run through its SDK by a host in TypeScript
([dev-host's 0005](https://github.com/tkislan/dev-host/blob/main/docs/adr/0005-run-sessions-through-the-pi-sdk.md)).

## Alternatives

- **[goose](https://github.com/aaif-goose/goose)** 1.64.0, read but not run. The host would drive it as a separate
  process over the Agent Client Protocol. Its forms time out after 5 minutes, a limit fixed in the code, which is too
  short for someone answering from a phone. Steering a running session is still marked unstable. The library for
  embedding it, `oi-kit-agent`, is in alpha and leaves storing sessions to the host.
- **[Rig](https://github.com/0xPlaygrounds/rig)** 0.47.2, built and tried with a fake model. `rig --json` sent a
  question with its choices as one event and took the answer. But its coding agent is two months old, one person wrote
  96% of the last three months' commits, and about a third of those commits are marked as breaking. It refuses
  sessions stored in another version's format, and the app keeps no copy of them
  ([0033](0033-route-sessions-to-the-host.md)). Each machine needs a Rust toolchain, because Rig compiles its agent
  there.

## Consequences

The host keeps depending on types generated for TypeScript ([0006](0006-protocol-types-from-json-schema.md)).

The host turns the agent's entries into the protocol's types (0033), so a later change of agent falls mostly on the
host. Rig is worth another look once it reads sessions from its older versions and has more than one regular
maintainer.
