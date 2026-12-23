# src changelist

The source of `202612231056-ksaa_changelist.doc.lock.md`, one part, its tests first.

## The tests

- `mock/crates/homma-engine/tests/save_beside_a_session.rs`: another session's commit from below the top under `diff.relative`, one that holds another version of a path that did not change, a file and an ignored submodule, one with a file in conflict beside, and a commit sent to another branch from below the top.
- `mock/crates/homma-engine/tests/save_over_settings.rs`: a file a hook stages outside the directory of the call under `diff.relative`.

## The code

- `mock/crates/homma-core/src/release/git/paths.rs`: what differs between two trees at paths, no submodule left out; what is staged, read from the top.
- `mock/crates/homma-core/src/save.rs`: what was staged held against the branch by that difference being empty.
- `mock/crates/homma-engine/src/cmd/runs/diffing.rs`, `mock/crates/homma-engine/src/cmd/runs/waiting.rs`: a flag without a value read as the trunk's argument reader gives it.

## The record

- `mock/test-history/`: the run's record.
