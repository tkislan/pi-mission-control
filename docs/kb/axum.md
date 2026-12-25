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
  its own queue. A ping waits in the same line. The server therefore keeps at most 4 pieces of a file, 256 KiB,
  unconfirmed by the host, and the host does the same for a file that it sends
  ([0045](../adr/0045-send-file-contents-in-binary-frames.md)).

  Measured the same day with files of 5 MiB and the real host on Node 26.15.0, on one machine, through a proxy that
  forwarded a fixed number of bytes a second in each direction. The proxy's sockets had the system's buffer sizes, or
  16 KiB where the table says so. The listing was requested 1 second into the transfer.

  | Case | Without the window | With it |
  |---|---|---|
  | Upload at 64 KiB a second | 503 after 60.0 seconds, nothing written | 204 after 80.5 seconds, the file identical |
  | Listing during an upload at 512 KiB a second | answered only when the upload had ended | 0.46 seconds |
  | Listing during a download at 512 KiB a second | answered 4 ms before the download ended | 0.46 seconds |
  | Listing during an upload, buffers of 16 KiB | 5.1 seconds | 0.43 seconds |
  | Listing during a download, buffers of 16 KiB | 3.7 seconds | 0.43 seconds |

  The 503 came although the host read the whole time: the server's pings waited behind the file, so the server heard
  nothing for the silence limit and ended the connection.
- **A loop that reads and sends on one WebSocket has to read first.** `tokio::select!` picks at random among the
  branches that are ready. While files are uploaded, the branch that sends the next piece is ready after every send.
  When each send blocks, the host's confirmations stay unread every time that branch wins, and the silence limit can
  pass although the host answers. Observed on 2026-12-25 on loopback with socket buffers of 16 KiB, a silence limit of
  2 seconds, and a host that read and confirmed one piece every 500 ms: 2 uploads of 32 pieces at once both got 503
  and the host was listed as offline in 4 of 4 runs, and 1 upload alone in 0 of 3. With `biased;` and the reading
  branch first, as in `serve_until_gone` in `crates/server/src/hosts.rs`, the 2 uploads got 204. The ping timer comes
  before the queue there, because a branch that is ready every time keeps the ones below it from running.
- **A rejected upload can reach the client as a broken connection instead of the status**, when the server answers
  without reading the rest of the body. Observed on 2026-12-25 with a `reqwest` 0.13.5 client on loopback, axum's
  `DefaultBodyLimit` at 5 MiB, and 30 tries for each case: a body 1 byte above the limit got 413 every time, one of
  8 MiB got 413 28 times and "broken pipe" twice, and one of 50 MiB got "broken pipe" every time. `read_content` in
  `crates/server/src/files.rs` therefore reads the body itself. It keeps at most 5 MiB, and reads and discards the rest,
  up to 64 MiB in total, before the server answers 413. A body of 50 MiB now gets 413. It can still happen:
  - Above 64 MiB, the server stops reading and answers anyway. Tried by hand with 1 GiB announced, the 413 arrived, and
    the connection broke after 68 to 69 MiB.
  - Without a valid API key, the server answers 401 before it reads any of the body. A body of 5 MiB and 1 byte got
    "broken pipe" in 30 of 30 tries. The test for that answer therefore announces a `Content-Length` over a raw socket
    and sends no body.
- **`#[derive(FromRef)]` doesn't pass this workspace's Clippy settings.** The code it generates breaks
  `renamed_function_params`, so `crates/server/src/app.rs` implements the trait by hand.
