# 0025: Watch dependencies with Dependabot and cargo-deny

- Status: Accepted, Dependabot superseded by [0043](0043-update-dependencies-with-renovate.md)
- Date: 2026-12-13

## Context

The app can run commands on people's machines, so a known hole in a library or in Rust itself has to be
noticed and fixed quickly.

## Decision

[Dependabot](https://docs.github.com/en/code-security/dependabot) opens pull requests for new versions of
the Rust libraries, the Rust toolchain in `rust-toolchain.toml`, GitHub Actions, and Docker images.

[`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) runs in CI and fails on libraries with a known
vulnerability, abandoned ones, unexpected licenses, and packages from unexpected places.

Command-line tools written in Rust, such as the Diesel CLI and `cargo-deny`, are pinned in `mise.toml`
next to the Dioxus CLI.

## Alternatives

- **`cargo-audit` instead of `cargo-deny`.** Reads the same list of vulnerabilities, but checks neither
  licenses nor where packages come from.
- **Renovate instead of Dependabot.** Also updates `mise.toml`, but is a separate app that needs access to
  the repository.
- **The Diesel CLI as an ordinary Cargo dependency.** Cargo can only depend on libraries, and the CLI
  isn't one: Cargo 1.100.1 warns and builds nothing to run. Depending on a program needs an unstable
  Cargo feature.

## Consequences

No tool audits the Rust toolchain: the newest entry for it in the
[advisory database](https://github.com/rustsec/advisory-db/tree/main/rust) `cargo-deny` reads is from
2022. Security fixes to Rust arrive as point releases, so merging Dependabot's toolchain updates promptly
is what keeps it safe.

Tools in `mise.toml` are updated by hand. A pull request that updates `dioxus` needs the same version of
the Dioxus CLI added to it.
