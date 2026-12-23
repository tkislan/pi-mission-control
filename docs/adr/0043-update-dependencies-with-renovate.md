# 0043: Update dependencies with Renovate, and pin Tailwind and daisyUI for it

- Status: Accepted
- Date: 2026-12-23

## Context

[0025](0025-keep-dependencies-current.md) chose Dependabot, which was never set up and can't update `mise.toml`. Nothing
updated the daisyUI file kept in this repository ([0024](0024-web-ui-libraries.md)), and Tailwind's version was fixed
inside the Dioxus CLI ([0021](0021-style-the-web-ui-with-tailwind.md)): its newest release, 0.7.12, still runs the
Tailwind 4.1.5 that 0.7.0 did, while 4.3.5 is current.

axum has no recommended way to do this. It only serves the finished files.

## Decision

[Renovate](https://docs.renovatebot.com) opens the pull requests for new versions, as `renovate.json` describes. It
covers the Rust libraries and toolchain, GitHub Actions with their lock file, container images, and `mise.toml`.

Tailwind and daisyUI are pinned in `mise.toml`, and mise downloads both from their GitHub releases. `mise run css`
generates the stylesheet, and the Dioxus CLI no longer runs Tailwind.

## Alternatives

- **Tailwind from the Dioxus CLI, as before.** One command less while developing, but Tailwind only changes when Dioxus
  changes it, and `dx build` reports success when Tailwind fails. Its Tailwind 4.1.5 also ignores `NODE_PATH`, so
  daisyUI would need a copy or a link in the repository. Dioxus's main branch has moved to 4.3.5.
- **A `package.json` with both, as [daisyUI's guide for Dioxus](https://daisyui.com/docs/install/dioxus/) does.**
  Renovate reads it too, but it needs Node and npm.
- **Tailwind from a `build.rs`, as [Topcoat](https://github.com/tokio-rs/topcoat/blob/main/docs/tailwind.md), a
  framework from axum's GitHub organization, does.** `dx serve` shows many edits without running Cargo, so new classes
  would have no styles until the next full build.
- **Keeping the daisyUI file here, with a Renovate rule for its version.** Mend's hosted Renovate can change a version
  in a file, but can't download the new file.

## Consequences

Renovate starts once its GitHub app has access to this repository and `renovate.json` is on `main`.

`crates/ui` doesn't compile until `mise run css` has run, so that no build, such as one for a release, can end up
without styles. Clippy and the tests need it too. While developing, it runs in a second terminal.

An update of Tailwind, daisyUI, or the browser can change the screenshots. Its pull request then fails until someone
looks at the new ones and commits them.

The Dioxus CLI has releases that the `dioxus` crate doesn't, such as 0.7.12. Renovate looks up the crate's versions for
both and updates them together.
