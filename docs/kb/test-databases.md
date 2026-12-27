# Databases for the server's tests

Measured on 2026-12-22 on Postgres 18.7, the version in `compose.yaml`, with Docker Compose 5.8.1.

- **The command in `AGENTS.md` creates the template, `test_template`; the tests only copy it.** The user chose this on
  2026-12-22 over a template that the tests built and dropped themselves, which needed a lock and reference counting.
- **Nothing checks the template against the migrations.** After a migration is added or changed, tests run against the
  old schema until the command is run again, because `TestDatabase::create` only copies. Checkouts that share one
  Postgres share the template.
- **`diesel database reset` needs `--no-default-migration`.** Without it, Diesel CLI 2.4.1 added a
  `00000000000000_diesel_initial_setup` migration to `crates/server/migrations` (observed 2026-12-22).
- **A template can't be copied while a session is connected to it.** `CREATE DATABASE … TEMPLATE` waited 5 s, then
  failed with `source database "…" is being accessed by other users`.
- **Several sessions can copy one template at the same time.** Eight concurrent copies of one template all succeeded.
- **A killed test run leaves its databases behind**, named `test_…`. Interrupting one with SIGINT, which is what Ctrl-C
  sends, did.
- **Recreating the container can keep them.** `compose.yaml` declares no volume, but the Postgres image does,
  and `docker compose up --force-recreate` attaches the old one to the new container. `docker compose down` followed
  by `up` started on a new, empty volume, and so did `up --force-recreate -V`. Both left the old volume on
  disk. `docker compose down -v` deleted the volume in use. A new volume has neither the development database's data
  nor the template, so the command in `AGENTS.md` has to be run again.
- **Dropping a test database can hang for a minute while tasks on the same runtime connect.** `TestDatabase` blocks
  its thread while it drops its database. Postgres logged `still waiting for backend with PID … to accept
  ProcSignalBarrier`, then `canceling authentication due to timeout`, in both cases measured:
  - Eight tasks spawned on one multi-thread runtime, each creating and dropping databases, failed in 3 of 3 runs
    after 61 to 126 s with `connection closed`. The same load dropped from each test's body passed in 3 of 3.
  - A plain `#[tokio::test]` whose body dropped its database while four spawned tasks connected in a loop took 59.9 s
    to drop it in 3 of 3 runs. With `flavor = "multi_thread"` it took under 0.2 s in 3 of 3.
- **A test that makes many requests at once can use up Postgres's connections for other test runs.** The server's pool
  holds up to twice the number of logical cores (the default of deadpool 0.13.1, read in its source). When this was
  measured, each request took a connection from it to look up an API key. Now only a host's connection does that
  ([0048](../adr/0048-sign-in-with-a-jwt.md)), and an upload takes none. Observed on 2026-12-25 on 16 cores, with
  Postgres's limit at its default of 100: with a test that started 64 uploads at once, one run of the server's tests
  peaked at 50 to 54 connections instead of 21 to 23, and two runs at the same time failed in 9 of 12 tries with
  `sorry, too many clients already`, in tests picked at random, and left their databases behind. With 16 uploads in
  that test, two runs at the same time passed in 5 of 5 tries. The test,
  `lists_a_host_as_offline_once_it_stops_reading_uploads` in `crates/server/src/hosts_tests.rs`, therefore fills the
  socket buffers with a few files of the largest size instead of many small ones.
