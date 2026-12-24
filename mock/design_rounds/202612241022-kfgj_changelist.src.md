# src changelist

The source of the round of the topic `what-a-command-changed-is-staged-as-git-lists-it`. Each new test is seen failing over the source first.

## CHANGE: `mock/crates/homma-core/src/release/bump.rs`

- `written`: the step's own files staged by force and what the command changed as git lists it; what was there before asked once more of that list.

## CHANGE: `mock/crates/homma-core/src/release/git.rs`

- `stage_forced`, NEW, out of `commit_paths`, which calls it.

## CHANGE: `mock/crates/homma-core/src/release/run_bump_saved_tests.rs`

- A key in a directory in the place of a tracked file, and a file in a repository that lost its git directory.
