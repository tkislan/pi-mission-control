# 0050: Keep the web UI's state in Dioxus for now

- Status: Accepted
- Date: 2026-12-27

## Context

[0011](0011-share-client-logic-in-a-rust-core.md) puts the state and logic of every UI into a core built with Crux, in
`crates/client`. The web UI is still the only UI. It has a login page and an empty home page, and the only state they
need is who is signed in.

## Decision

The core is postponed. The web UI keeps its state in Dioxus signals and makes its requests in `crates/ui/src/api.rs`.
`crates/client` stays empty until then.

The question comes back with whichever is first:

- The web UI follows a session live. That needs the rules for catching up after a lost connection
  ([0033](0033-route-sessions-to-the-host.md)), which 0011 wants in the core.
- Work on a second UI starts, such as a native app.

## Alternatives

- **Crux now, as 0011 decided.** Nothing would have to move later. But no other UI shares the code yet, and Crux 0.20
  adds 20 packages. `cargo deny` refuses two of them as unmaintained: `bincode`
  ([RUSTSEC-2025-0141](https://rustsec.org/advisories/RUSTSEC-2025-0141.html)) and `proc-macro-error`
  ([RUSTSEC-2024-0370](https://rustsec.org/advisories/RUSTSEC-2024-0370.html)).
- **A core without Crux.** No new packages, but the effects and test helpers would be ours to design (0011), for a
  sign-in that only one UI uses.

## Consequences

The reasons for Crux in 0011 still hold. Only the time changes.

State that is in signals by then has to move into the core.

If Crux still needs the two crates by then, using it takes an exception in `deny.toml`.

Until then the web UI's rules are tested in the browser ([0042](0042-test-the-web-ui-in-a-browser.md)), not in the core
as [0020](0020-test-against-a-real-postgres.md) says.
