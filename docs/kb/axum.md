# What axum's documentation doesn't say

Observed on axum 0.8.9 on 2026-12-22.

- **After a close frame arrives, read the WebSocket once more before dropping it.** The documentation of
  `Message::Close` says that axum answers the frame by itself and that the socket can be dropped. The answer is sent
  only by the next `recv()`. When the server dropped the socket right away, Node 26.15's client reported code 1006 and
  an unclean close in 3 of 3 runs. With one more `recv()` it reported 1000 and a clean close in 3 of 3.
- **`#[derive(FromRef)]` doesn't pass this workspace's Clippy settings.** The code it generates breaks
  `renamed_function_params`, so `crates/server/src/app.rs` implements the trait by hand.
