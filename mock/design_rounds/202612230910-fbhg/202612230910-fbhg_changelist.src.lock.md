# src changelist

The source of `202612230910-fbhg_changelist.doc.lock.md`, one part.

## The tests

- `mock/crates/homma-engine/tests/fetch.rs`: through the binary, a page held and the program not started, one not held, `--again`, the choice, and each refusal.

## The code

- `mock/crates/homma-api/src/config/tables.rs`, `src/lib.rs`: the `[fetch]` table.
- `mock/crates/homma-core/src/config.rs`, `config/keys.rs`: the table carried and its keys known.
- `mock/crates/homma-engine/src/cmd/fetch/`: the records read, the program started, and the answer.
- `mock/crates/homma-engine/src/cli/fetch.rs`, `cli/mod.rs`, `recording/commands.rs`, `cmd/mod.rs`, `cmd/runs/more.rs`: the command.

## The record

- `mock/test-history/`: the run's record.
