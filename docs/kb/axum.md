# What axum's documentation doesn't say

Observed on axum 0.8.9 on 2026-12-22.

- **After a close frame arrives, read the WebSocket once more before dropping it.** The documentation of
  `Message::Close` says that axum answers the frame by itself and that the socket can be dropped. The answer is sent
  only by the next `recv()`. When the server dropped the socket right away, Node 26.15's client reported code 1006 and
  an unclean close in 3 of 3 runs. With one more `recv()` it reported 1000 and a clean close in 3 of 3.
- **Nothing can be sent after a close frame arrives.** `send` then fails with `SendAfterClosing`, and doesn't send the
  answer to the close frame either (read in tungstenite 0.29.0, `WebSocketContext::write`). A loop that also sends has
  to do that `recv()` before anything else, as `serve_until_gone` in `crates/server/src/hosts.rs` does.
- **A `send` that returns has only filled a buffer, so later messages wait behind all of it.** Observed on 2026-12-25
  on loopback with 5 MiB sent in pieces of 64 KiB, the next one after each `send` returned: a message queued right after
  the first piece arrived after 19 to 26 of the 80 pieces, in 5 of 5 runs, although the server held at most 2 of them in
  its own queue. A ping waits in the same line. With the real host behind a proxy that forwarded 512 KiB a second and
  had socket buffers of 16 KiB, a listing requested 1 second into a 5 MiB upload was answered 5.1 seconds later, and
  3.7 seconds later during a download, while each transfer took 10.2 seconds. With the system's buffer sizes on the
  proxy, the listing during an upload was answered only when the upload had ended. At 64 KiB a second with those buffer
  sizes, a 5 MiB upload was answered 503 after 60.0 seconds, the silence limit: the host read the whole time, but the
  server's pings waited behind the file, so the server heard nothing and ended the connection. The file wasn't written.
  With buffers of 16 KiB, the same upload was answered 204 after 80.8 seconds.
- **A rejected upload can reach the client as a broken connection instead of the status.** axum answers without reading
  the rest of the body. Observed on 2026-12-25 with a `reqwest` 0.13.5 client on loopback, a 5 MiB `DefaultBodyLimit`,
  and 30 tries for each case: a body 1 byte above the limit got 413 every time, one of 8 MiB got 413 28 times and
  "broken pipe" twice, one of 50 MiB got "broken pipe" every time, and so did 5 MiB and 1 byte without an API key, which
  is answered from the headers alone. The test for that last answer therefore announces a `Content-Length` over a raw
  socket and sends no body.
- **`#[derive(FromRef)]` doesn't pass this workspace's Clippy settings.** The code it generates breaks
  `renamed_function_params`, so `crates/server/src/app.rs` implements the trait by hand.
