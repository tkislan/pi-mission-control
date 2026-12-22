# How Postgres behaves under the tests' databases

Measured on 2026-12-22 on Postgres 18.7, the version in `compose.yaml`, with Docker Compose 5.8.1.

- **A template can't be copied while a session is connected to it.** `CREATE DATABASE … TEMPLATE` waited 5 s, then
  failed with `source database "…" is being accessed by other users`.
- **Several sessions can copy one template at the same time.** Eight concurrent copies of one template all succeeded.
- **A killed test run leaves its databases behind**, named `test_…`. Interrupting one with SIGINT, which is what Ctrl-C
  sends, did.
- **Recreating the container can keep them.** `compose.yaml` declares no volume, but the Postgres image does,
  and `docker compose up --force-recreate` attaches the old one to the new container. `docker compose down` followed
  by `up` started on a new, empty volume, without the development database too, and so did `up --force-recreate -V`.
  Both left the old volume on disk. `docker compose down -v` deleted the volume in use.
- **Dropping a test database from a spawned task can hang for a minute.** Eight tasks spawned on one runtime, each
  creating and dropping databases, failed in 3 of 3 runs after 61 to 126 s with `connection closed`. Postgres logged
  `still waiting for backend with PID … to accept ProcSignalBarrier`, then `canceling authentication due to timeout`.
  The same load dropped from each test's body passed in 3 of 3. `TestDatabase` blocks its thread while it drops its
  database, and in a spawned task that thread is a Tokio worker.
