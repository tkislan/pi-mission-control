# 0010: Query Postgres with Diesel

- Status: Accepted, running migrations at the start superseded by [0036](0036-run-migrations-with-the-diesel-cli.md)
- Date: 2026-12-13

## Context

Queries should be checked against the database schema when the app compiles, without a full
ORM: the equivalent of Kysely with generated types.

## Decision

[Diesel](https://diesel.rs) as a query builder, with
[`diesel-async`](https://crates.io/crates/diesel-async) for `tokio`. The Diesel CLI generates
`schema.rs` from the migrated database, and that file is committed. CI generates it again and fails
if it differs.

The app runs its own migrations when it starts, so it never runs against an older schema than
the one it was compiled for.

## Alternatives

All three ran the same queries against Postgres 18 on 2026-12-13.

- **[`sqlx`](https://github.com/launchbadge/sqlx) 0.9.1.** Plain SQL checked against a live
  database or a committed cache. It missed that a `LEFT JOIN` followed by `ORDER BY` returns
  nulls: the query compiled and failed at runtime. Optional filters have to be written into
  the SQL.
- **[Cornucopia](https://github.com/cornucopia-rs/cornucopia) 1.0.1.** Generates Rust from
  `.sql` files, and the only one of the three that checks column types at runtime. It treats
  every column as non-null unless the query says otherwise, even one the schema declares
  nullable. Optional filters have to be written into the SQL.

## Consequences

Diesel 2.4.1 refused to compile the `LEFT JOIN` until its columns were marked nullable, and
adds filters conditionally without string building. Compiling needs no database.

Its compiler errors are long and hard to read.

SQL the builder can't express goes through `sql_query`, which isn't checked. That includes
recursive queries, the usual way to follow one branch of a Pi session in SQL. Loading the
session's entries and following the branch in Rust avoids it.

Column types are trusted, not checked, at runtime. Changing a `bigint` column to `text` under a
running app produced a wrong number instead of an error, with `sqlx`'s checked queries as well.
The schema may only change through migrations, and a column's type never changes in place
while an older version of the app is running.
