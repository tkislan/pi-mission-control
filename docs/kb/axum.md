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
  on loopback, with code that is gone now and sent 5 MiB in pieces of 64 KiB, the next one after each `send` returned: a
  message queued right after the first piece arrived after 19 to 26 of the 80 pieces, in 5 of 5 runs, although the
  server held at most 2 of them in its own queue. A ping waits in the same line.

  The transfers below were measured the same day with the real host on Node 26.15.0, on one machine, through a proxy
  that forwarded a fixed number of bytes a second in each direction. The proxy's sockets had the system's buffer sizes,
  or 16 KiB where a table says so. A listing was requested 1 second into a transfer, and its time counts from then.

  The server and the host now send a file as one message
  ([0045](../adr/0045-send-file-contents-as-base64-in-the-json.md)), so everything behind it waits until it is through.
  With files of 2 MiB, which are messages of about 2.8 MB:

  | Case | Result |
  |---|---|
  | Upload at 64 KiB a second | 204 after 43.1 seconds, the host online throughout, the file identical |
  | Upload at 32 KiB a second | 503 after 59.9 seconds, the host listed as offline, nothing written |
  | Listing during an upload at 512 KiB a second | 4.5 seconds, when the upload ended |
  | Listing during a download at 512 KiB a second | 4.4 seconds |
  | The same two listings, buffers of 16 KiB | 4.5 seconds each |

  Files sent to a host at the same time share the limits, because the server reads nothing while it sends: it reads
  the answer to one file only when the next one is through. Observed the same day with a fake host on loopback that
  answered each call as soon as it had all of it, through such a proxy, with a silence limit of 3 seconds, files of
  2 MiB, and socket buffers of 16 KiB:

  | Rate | Case | Result |
  |---|---|---|
  | 1.4 MB a second | 1 upload | 204 after 2.6 seconds, the host online |
  | 1.4 MB a second | 2 uploads at once | both 503 after 3.09 seconds, the host offline, in 3 of 3 runs |
  | 1.4 MB a second | 2 uploads, one after the other | 204 and 204 |
  | 1.4 MB a second | An upload and a download at once | both failed, the host offline, in 3 of 3 runs |
  | 1.4 MB a second | 2 downloads at once | 200 and 504, the host online |
  | 2.8 MB a second | 2 uploads at once | 204 and 204 after 3.0 seconds |
  | 2.8 MB a second | 3 uploads at once | 204, 504 and 504, the host online |

  In the second row the host had the first file after 2.6 seconds, and in the last row it had the second file 0.1
  seconds before that file's 504. With the system's buffer sizes, the upload and the download at once got 204 and 200
  in 2 of 2 runs.

  The next table belongs to code that was built before and is gone. It sent files of 5 MiB in pieces of 64 KiB, at first
  one after another, and then with a window: at most 4 pieces that the receiver hadn't confirmed.

  | Case | Without the window | With it |
  |---|---|---|
  | Upload at 64 KiB a second | 503 after 60.0 seconds, nothing written | 204 after 80.5 seconds, the file identical |
  | Listing during an upload at 512 KiB a second | answered only when the upload had ended | 0.46 seconds |
  | Listing during a download at 512 KiB a second | answered 4 ms before the download ended | 0.46 seconds |
  | Listing during an upload, buffers of 16 KiB | 5.1 seconds | 0.43 seconds |
  | Listing during a download, buffers of 16 KiB | 3.7 seconds | 0.43 seconds |

  Both 503s have the same cause: the server's pings waited behind the file, so the server heard nothing from the host
  for the silence limit and ended the connection.
- **The server limits the size of a host's message, not Node's client.** The server accepts frames up to 16 MiB and
  messages up to 64 MiB, the defaults of tungstenite 0.29.0 (read in its source, `WebSocketConfig::default`). Node's
  client sends each message as one frame, so a host can send at most 16 MiB in one. Between that client and a raw
  WebSocket server, text messages of 2.8 MB, 16 MiB, 64 MiB and 128 MiB arrived both ways, each as one frame (observed
  on 2026-12-25 on Node 22.19.0 and 26.15.1).
- **A loop that reads and sends on one WebSocket has to read first.** `tokio::select!` picks at random among the
  branches that are ready, and the one that sends is ready again after every send while messages are queued. When each
  send blocks, what the host sent stays unread every time that branch wins, and the silence limit can pass although the
  host answers. Observed on 2026-12-25 with the code that sent files in pieces and is gone now, on loopback with socket
  buffers of 16 KiB, a silence limit of 2 seconds, and a host that read and confirmed one piece every 500 ms: 2 uploads
  of 32 pieces at once both got 503 and the host was listed as offline in 4 of 4 runs, and 1 upload alone in 0 of 3.
  With `biased;` and the reading branch first, the 2 uploads got 204. `serve_until_gone` in
  `crates/server/src/hosts.rs` still does it that way, because sending a whole file can take long. The ping timer comes
  before the queue there, because a branch that is ready every time keeps the ones below it from running.
- **A rejected upload can reach the client as a broken connection instead of the status**, when the server answers
  without reading the rest of the body. Observed on 2026-12-25 with a `reqwest` 0.13.5 client on loopback, axum's
  `DefaultBodyLimit` at 5 MiB, and 30 tries for each case: a body 1 byte above the limit got 413 every time, one of
  8 MiB got 413 28 times and "broken pipe" twice, and one of 50 MiB got "broken pipe" every time. `read_content` in
  `crates/server/src/files.rs` therefore reads the body itself. It keeps at most 2 MiB, the limit now, and reads and
  discards the rest, up to 64 MiB in total, before the server answers 413. A body of 50 MiB now gets 413. The broken
  connection can still happen:
  - Above 64 MiB, the server stops reading and answers anyway. Tried by hand with 1 GiB announced, the 413 arrived, and
    the connection broke after 68 to 69 MiB.
  - When nobody is signed in, the server answers 401 before it reads any of the body. A body of 5 MiB and 1 byte got
    "broken pipe" in 30 of 30 tries, when an API key was still what the server checked. The test for that answer
    therefore announces a `Content-Length` over a raw socket and sends no body.
  - The request that starts a session goes through axum's `Json`, which stops reading at 2 MiB. Up to 3 MiB, `reqwest`
    got 413 every time, and with 10 MiB "broken pipe" in 85 of 120 tries. Through Traefik 3.8.1, a client gets 502
    instead of the broken connection, Chromium in 7 of 20 tries with 3 MiB (observed on 2026-12-27). A prompt is limited
    to 1 MiB, so one somewhat above the limit gets a clear 413. The 2 MiB count the JSON, where an escaped character
    takes up to 6 bytes, so a prompt full of those can be refused below 1 MiB.
- **`Json` answers 422 to some broken JSON.** It reads the body straight into its type and reports the first problem, so
  a wrong value before the broken part hides it: `{"prompt": 1` got 422 (observed on 2026-12-27). `start` and
  `send_prompt` in `crates/server/src/sessions.rs` and the handlers in `git.rs` read a `RawValue` first, which is only
  checked for its syntax. Reading a `Value` first would accept a repeated key and keep the last one.
- **`#[derive(FromRef)]` doesn't pass this workspace's Clippy settings.** The code it generates breaks
  `renamed_function_params`, so `crates/server/src/app.rs` implements the trait by hand.
