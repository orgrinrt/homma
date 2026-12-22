# src changelist

The source of `202612221502-myvz_changelist.doc.lock.md`. The new tests first, each seen failing.

## Part 1: the tests

- `mock/crates/homma-core/src/testing.rs`: `signed_commit`, a commit with a signature no program made, in a repository set to show signatures through a program that always answers.
- `mock/crates/homma-core/src/release/git_tests.rs`, `git.rs` and `texts_tests.rs`: the helper of that name leaves, and its two tests take the one above.
- `mock/crates/homma-core/src/milestone/tests/steps.rs`: a milestone frozen on a signed commit records the commit's date and nothing else.
- `launcher/tests/the_workspace_command_runs_where_there_is_no_workspace.rs`: one signed commit on no remote is one commit.

## Part 2: the source

- `mock/crates/homma-core/src/release/git.rs`: `named` gives a `show` the option it gives a `log`.
- `launcher/src/workspace/git.rs`: `unpushed` gives it.

## Part 3: what a reading found beside it

- `mock/crates/homma-engine/src/cmd/capture/tests/copy.rs`: the take right after one let go waits as a run does.
- `mock/crates/homma-org/src/configs/tags.rs`: a comment wrapped as the rest of the file is.

## Part 4: the record

- `mock/test-history/`: what the runs record.
