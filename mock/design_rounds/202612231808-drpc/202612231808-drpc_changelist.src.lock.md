# src changelist

The source of `202612231808-drpc_changelist.doc.lock.md`. No source moves, and nothing under `mock/crates/` differs before this round and after it.

## What stands in place of one line

In "Part 4: tests" of `202612231731-jazq_changelist.src.lock.md`, the line of `mock/crates/homma-core/src/release/run_bump_tests.rs` says that the commit hook's path is set by the shared helper. It is not. What that round holds of the file is:

- `mock/crates/homma-core/src/release/run_bump_tests.rs`: the module of `run_bump_again_tests.rs` declared. `commit_hook` as it was: it writes the hook under `.git/hooks` of the scratch repository and points that repository's own setting for the directory of hooks there, with a `git config` of its own.

Every other line of that changelist stands.
