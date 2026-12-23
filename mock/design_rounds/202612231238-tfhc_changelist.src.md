# Source changelist: how an engine moves, and who says so

**Date:** 2026-12-23
**Phase:** IMPL

The source of `202612231238-tfhc_changelist.doc.lock.md`, one part, its tests first.

## The tests

- `mock/crates/homma-engine/tests/status_says_an_engine_is_behind.rs`: the status through the built binary, a stand-in for the launcher on the path that records its calls.
- `launcher/tests/a_query_runs_the_engine_in_hand.rs`: the built launcher over a branch pin with its lock, stand-ins for git and cargo, and `launcher/tests/support/placed.rs`, whose commit it reads. It holds what the launcher library gives already, so it passes from the start.

## The code

- `mock/crates/homma-core/src/engine_behind.rs`, `mock/crates/homma-core/src/lib.rs`: the lock held against what the engine was told, the launcher asked, its lines read.
- `mock/crates/homma-core/src/engine_pin/mod.rs`: the name of the commit's variable beside the url's.
- `mock/crates/homma-engine/src/cmd/status.rs`, `mock/crates/homma-engine/src/cmd/status/only.rs`: `behind` on the workspace's lines and in the document.

## The record

- `mock/test-history/`: the run's record.
