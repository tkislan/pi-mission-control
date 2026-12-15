# 0028: Store sessions and entries in two tables, and parse entries when reading

- Status: Accepted, `sessions` extended by [0031](0031-sync-subagent-sessions-from-their-files.md)
- Date: 2026-12-14

## Context

[0009](0009-store-data-in-postgres.md) keeps each of Pi's entries as it arrived, in a `json` column that
queries can't look into. [0027](0027-sync-sessions-by-last-entry-and-count.md) says what identifies a session.

## Decision

```sql
create table sessions (
    id uuid primary key default uuidv7(),
    user_id uuid not null references users (id) on delete cascade,
    pi_session_id text not null,
    started_at timestamptz not null,
    machine text not null,
    directory text not null,
    forked_from text,
    name text,
    first_prompt text,
    last_activity_at timestamptz not null,
    unique (user_id, pi_session_id, started_at)
);
create index on sessions (user_id, last_activity_at desc);

create table entries (
    session_id uuid not null references sessions (id) on delete cascade,
    entry_id text not null,
    position bigint not null generated always as identity,
    parent_id text,
    type text not null,
    role text,
    recorded_at timestamptz not null,
    body json not null,
    primary key (session_id, entry_id),
    unique (session_id, position)
);
```

`body` is Pi's entry, unchanged. The fields that every entry has are copied into columns, along with the
role of a message. The name, the first prompt, and the last activity are copied to the session, so listing
sessions reads no entries.

The server parses entries when it reads them and sends UI clients types of its own. A type it doesn't know
becomes a placeholder.

Storing entries locks the session's row first. `position` is handed out on insert, not on commit, so without
the lock a reader that continues after the last position it saw can skip an entry for good.

## Alternatives

- **Also store the parsed form.** It would have to be rebuilt after every change to it, to save the 44 ms
  that loading and parsing a session of 5,000 entries and 10 MB took.
- **Order entries by Pi's timestamp.** Several entries can have the same one.
- **A foreign key from an entry to its parent.** One missing parent would stop the rest of the session from
  being stored.

## Consequences

`parent_id` and `position` are enough to follow a branch, so the server can load the bodies of one page
only. With 20,000 entries and 38 MB, the last 50 took 19 ms and the whole session 130 ms.

An entry ID is unique only within its session: a clone or fork keeps the IDs of the entries it copies.

Search and usage totals will need columns of their own, filled by Rust code from the stored entries.

Pi can write half of a surrogate pair, such as `\ud83d`, which is valid JSON but not valid text in Rust. Those
escapes have to be replaced before parsing. `text` columns can't hold a NUL character, which has to be removed
from copied fields.
