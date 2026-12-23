# src changelist

The source of `202612230425-ilrj_changelist.doc.lock.md`, one part, its tests first.

## The tests

- `mock/crates/homma-engine/tests/read.rs`, `read_kept.rs`, and `tests/support/reading.rs` they share: by the built engine over a planted workspace and a stand-in for the model that counts its calls, each test the design's section lists.
- `mock/crates/homma-engine/src/cmd/read/tests.rs`: what an abstract is held to; a text of two parts; an entry not of its digest.
- `mock/crates/homma-engine/src/cli/values.rs`: the forms of a range and each refusal.
- `mock/crates/homma-api/src/config/tables.rs`, `paths.rs`, `mock/crates/homma-core/src/config/keys_tests.rs`: the `[read]` table and `summaries`, their defaults and refusals, and their keys among those the engine reads.

## The code

- `mock/crates/homma-api/src/config/tables.rs`, `config/paths.rs`, `src/lib.rs`: `ReadConfig`, `Ending`, `Paths::summaries`.
- `mock/crates/homma-core/src/config.rs`, `src/config/keys.rs`: the `[read]` table held raw and its keys grafted.
- `mock/crates/homma-engine/src/cmd/util/kept.rs`, `cmd/util.rs`, `cmd/ask/cache.rs`: the clone store of small files by key, out of `ask` and used by both.
- `mock/crates/homma-engine/src/cli/read.rs`, `cli/mod.rs`, `cli/values.rs`, `cli/recording/commands.rs`: the verb declared, `LineRange`, and the verb recorded.
- `mock/crates/homma-engine/src/cmd/read/mod.rs`, `made.rs`, `store.rs`, `cmd/mod.rs`, `cmd/runs/more.rs`: what a file gives, what a model makes of it, where that is kept, and the verb run.
- `mock/crates/homma-engine/src/cmd/more/line.rs`: a switch and an operand have a caller, so they are no longer said to have none.
