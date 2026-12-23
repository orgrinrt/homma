# src changelist

The source of `202612230623-yfti_changelist.doc.lock.md`, one part.

## The tests

- `mock/crates/homma-engine/tests/seat_denied_unfinished.rs`: through the binary, a call whose reading outlasts the hook's time and one whose reading runs out of stack, each what the verb answers and each refused by a hook that blocks where it fails.
- `mock/crates/homma-api/tests/agent_hook_place.rs`: `onFailure` among the fields a row carries.
- `mock/crates/homma-org/tests/seats/commands.rs`: the call of more `time` than the reader reads.

## The code

- `mock/Cargo.lock`: kolli at its trunk.
- `mock/crates/homma-engine/Cargo.toml`: the reader's own crate gone.
- `mock/crates/homma-api/src/agent_hooks.rs`: the field.
- `mock/crates/homma-org/src/seats/commands.rs`, and every file of `mock/crates/homma-engine/src` and `tests` that reads a count or a truth value of kolli: the new types.

## The record

- `mock/test-history/`: the run's record.
