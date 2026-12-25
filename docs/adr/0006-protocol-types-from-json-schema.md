# 0006: Generate the protocol's TypeScript types from Rust through JSON Schema

- Status: Accepted, every message being JSON superseded by [0045](0045-send-file-contents-in-binary-frames.md)
- Date: 2026-12-13

## Context

The app is Rust; the extension is TypeScript. The extension is released from
another repository, so it will receive messages from app versions it wasn't built with.
Compile-time types alone can't catch that.

## Decision

Messages are JSON, defined once as Rust types in this repository:

1. [`schemars`](https://crates.io/crates/schemars) derives a JSON Schema from the same
   `serde` attributes that shape the JSON.
2. The schema is committed here as the contract, and a test fails when it no longer matches
   the Rust types.
3. [`json-schema-to-typescript`](https://www.npmjs.com/package/json-schema-to-typescript)
   generates the TypeScript types from it.
4. The extension validates incoming messages against the schema with `typebox`, which Pi
   provides to extensions.

New optional fields and new message types are compatible changes. Receivers skip message
types they don't know. Any other change is breaking.

## Alternatives

Tried on the same tagged enum on 2026-12-13: `schemars` 1.2.3, `json-schema-to-typescript`
16.0.0, `typebox` 1.3.27 (the version in Pi 1.10.0), `ts-rs` 12.0.1.

- **[`ts-rs`](https://crates.io/crates/ts-rs).** One step instead of two, but types only: an
  incoming message would be trusted without a check. By default it also types `u64` as
  `bigint`, while `JSON.parse` returns a `number`.
- **Protocol Buffers.** The strongest rules for changing messages over time, and generated
  code on both sides. It adds a schema language and a generator for each side, and its binary
  messages can't be read in the browser's network tab. Worth revisiting if a third language
  joins or message size becomes a problem.
- **`typeshare`.** Types only, like `ts-rs`; its strength is Swift and Kotlin output.

## Consequences

Integers above 2^53 lose precision in JavaScript, so larger identifiers are sent as strings.

The extension repository needs a copy of the schema, taken from a known commit of this one.
