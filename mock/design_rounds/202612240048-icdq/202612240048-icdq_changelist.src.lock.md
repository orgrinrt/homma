# src changelist

The source of the round `where-a-release-pushes-and-what-its-bump-puts-back`. Each new test is seen failing over the source before it, or over the fault it names where it pins what holds already.

## CHANGE: `mock/crates/homma-core/src/release/git/pushed.rs`

- `Pushed`, NEW: what a push sends and where, both by whole names, made of a branch, a tag, or a commit and a branch.
- `push`: FROM a refspec as text TO a `Pushed`. A remote with two push addresses or set as a mirror is refused by it, and it says what git does about submodules, never to push them.
- `refuses_a_ref`: FROM any refs TO those that were pushed.
- `delete_branch`: the same refusals and the same word about submodules.
- `takes_one_ref`, NEW: the refusal of a remote, asked by itself.

## CHANGE: `mock/crates/homma-core/src/release/git.rs`

- `GitError::Unpushable`, NEW. What `pushed`, `paths` and `merged` gain is given again.

## CHANGE: `mock/crates/homma-core/src/release/git/destination.rs`

- `flag`, NEW: a setting read as on or off, on the read `setting` has.

## CHANGE: `mock/crates/homma-core/src/release/git/paths.rs`

- `intend_to_add`, NEW.

## CHANGE: `mock/crates/homma-core/src/release/git/merged.rs`

- `forget_begun`, NEW: a merge, a pick or a revert under way forgotten, the tree and the index left.

## CHANGE: `mock/crates/homma-core/src/release/landing.rs`

- `push_bump`: each push by a `Pushed`.

## CHANGE: `mock/crates/homma-core/src/release/run.rs`

- The release line's push and the badges' by a `Pushed`; `release` asks the remote before anything moves.

## CHANGE: `mock/crates/homma-core/src/release/resume.rs`

- `finish` asks the remote before anything moves.

## CHANGE: `mock/crates/homma-core/src/release/writes.rs`

- `ByClient::tag`: the push by a `Pushed`.

## CHANGE: `mock/crates/homma-core/src/release/as_found.rs`

- `Held::Bytes` holds the mode too and puts it back.
- An entry meant to be added is made again, and what the step began and did not end is forgotten.
- `begun`, NEW: what is under way that was not.

## CHANGE: `mock/crates/homma-core/src/release/bump.rs`

- After a command: what it left under way, and the lines that name the version, are asked with the rest.
- A path that cannot be followed is refused by its name.

## CHANGE: `mock/crates/homma-core/src/release/locks.rs`

- `Locks`, NEW, holds what every read of a lock is asked with. A lock is held to the packages it named at both versions once updated, and to holding packages at all.

## CHANGE: `mock/crates/homma-core/src/release/leads.rs`

- `end`: a directory, and a file into a directory that is not there, are reasons no commit can hold it.

## CHANGE: `mock/crates/homma-core/src/release/lines.rs`

- `own_commits`: a lock under the member's directory counts by what it changes, on the reader the root lock has.

## CHANGE: `mock/crates/homma-core/src/release/run_error.rs`

- `NotCommittable`'s reason holds text made at run time too.

## CHANGE: `mock/crates/homma-core/src/release/run_tests.rs`

- The fixture's git answers for the fixture whatever variables of git the tests were started with. The new test files are named.

## CREATE: `mock/crates/homma-core/src/release/run_push_tests.rs`

- NEW, over a whole run: settings that send a bare name elsewhere, a remote with two push addresses, a mirror, a submodule nobody pushed, and the refusal of a branch told from the line of another ref.

## CREATE: `mock/crates/homma-core/src/release/run_bump_left_tests.rs`

- NEW: the mode of a file, an entry meant to be added, a merge and a pick under way, a version line put back, a lock emptied, a lock with a copy put back, a changelog that leads nowhere, a link git ignores, a package that never publishes and has a command.

## CREATE: `mock/crates/homma-core/src/release/lines_lock_tests.rs`

- NEW: a nested lock under a member's directory, moved by the repo's bump and changed for the member.

## CHANGE: `mock/crates/homma-core/src/release/git_pushed_tests.rs`

- The pushes by a `Pushed`; NEW: a line of another ref is no refusal.

## CHANGE: `mock/crates/homma-core/src/release/git_tests.rs`

- The pushes by a `Pushed`.

## CHANGE: `mock/crates/homma-core/src/release/lines_tests.rs`

- The repository after a release is lent to the new test file.

## CHANGE: `mock/crates/homma-core/src/release/run_bump_tests.rs`

- The new test file is named, and what stood before a step is read with the mode of each file.

## CHANGE: `mock/crates/homma-core/src/release/run_bump_again_tests.rs`

- The test of an entry meant to be added moves to the new file, FROM one that is named as lost TO one that is there.
- What the new file builds on is lent to it.

## CHANGE: `mock/crates/homma-core/src/release/run_bump_refusal_tests.rs`

- The reason beside a name that could not be put back is asserted, and the test of a link writes to what the link names.

## CHANGE: `mock/crates/homma-engine/src/cmd/release/mod.rs`

- The badges verb's push by a `Pushed`.

## CHANGE: `mock/crates/homma-engine/src/cmd/lease/tests.rs`

- NEW: a renewal over a write that was built on. The script and the read of the log it shares with the take and the release are given names.

## CREATE: `mock/crates/homma-engine/tests/release_command.rs`

- NEW: the command of a repository, run by the binary, is not handed the variable its workspace manifest names a token in.
