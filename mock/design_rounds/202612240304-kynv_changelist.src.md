# src changelist

The source of the round of the topics `what-a-refused-bump-and-a-push-still-leave-unsaid`, `a-save-never-pushed-a-submodule-and-cargo-rewrites-an-agreed-lock`, `what-lies-in-the-place-of-a-file-may-be-somebody-s` and `a-file-is-the-step-s-by-when-it-was-made`. Each new test is seen failing over the source before it, or over the fault it names where it pins what holds already.

## CHANGE: `mock/crates/homma-core/src/release/lines.rs`

- `own_commits`: FROM every lock under the member's directory TO one with a manifest beside it in the commit that changed it.

## CHANGE: `mock/crates/homma-core/src/release/as_found.rs`

- `AsFound::read`: refuses where something is under way. The modes of the tracked files and the directories, the submodules nobody had changed, and when the step began are read with the rest.
- `left_open`, for `begun`: what the step left that no commit of it can be made over, a file that was there before and is new to git among it.
- `put_back`: every thing begun is forgotten; nothing is taken away or written over that was there before; git writes over a directory only where a submodule is tracked; the modes last. What is left of a squash or a stash is named.

## NEW: `mock/crates/homma-core/src/release/as_found/held.rs`

- `Held` and what puts it at its place again, out of `as_found.rs`: the same file written where it lies, any other made anew for its owner alone; a repository of its own with the commit it was at.
- `Before`: which files were there before the step, by when each was made, none of which it takes away; and the text of a file one lies on, written beside.
- `Modes`: the directories opened so that what was in them can be put back, and each mode given again.

## CHANGE: `mock/crates/homma-core/src/release/bump.rs`

- `written`: a revert left under way goes through; a file in conflict refuses.
- `undone`: a line and a lock said to name the version before, and no longer to name it again.

## CHANGE: `mock/crates/homma-core/src/release/locks.rs`

- `Locks::undone`: FROM the names a lock held at the version before TO how it names every package taken by path, compared with the update asked again, where the lock is not as its update left it.

## CHANGE: `mock/crates/homma-core/src/release/run.rs`, `mock/crates/homma-core/src/release/run_error.rs`

- `release`: asks what is under way with the remote.
- `ReleaseError::UnderWay`, NEW.

## CHANGE: `mock/crates/homma-core/src/release/git/merged.rs`

- `all_under_way`, NEW, for the step; `under_way`, the first of it, for the save and the run, as before.
- `unended`, NEW: a bisect and the message of a squash. `stashes`, NEW.
- `forget_begun`: a mailbox and a bisect too.

## CHANGE: `mock/crates/homma-core/src/release/git/destination.rs`

- `PushedTo::named`: a mirror refused beside two addresses, the words of the second saying what to do.
- `Submodules`, NEW: what a push does about them, checked by the setting git reads last or passed over. `PushedTo::push` takes it.

## CHANGE: `mock/crates/homma-core/src/release/git/pushed.rs`

- `takes_one_ref`: the refusal is where the remote is read. `opening`: submodules by `Submodules`.

## CHANGE: `mock/crates/homma-core/src/release/git.rs`

- What `destination` and `merged` gain is given again.

## CHANGE: `mock/crates/homma-core/src/swap.rs`, `mock/crates/homma-core/src/save.rs`

- The swap's push passes submodules over; the save's checks them.

## CHANGE: `mock/crates/homma-core/src/testing.rs`

- `git_at`, `git` and `git_command`, NEW: a test's git, which answers for the repository it is started in alone. `starts_git_itself`, NEW: the lines of the files of a directory that start one otherwise.

## CHANGE: `mock/crates/homma-engine/src/cmd/release/mod.rs`, `mock/crates/homma-engine/src/cmd/save.rs`

- `badges_cmd`: the remote asked before the branch is written.
- The save's words over a remote it cannot push to, which are no longer of two addresses alone.

## CHANGE: the tests of the release, the swap, the lease and the save

- `run_bump_begun_tests.rs`, NEW: something under way before the run and the step; a revert that goes through; a file in conflict; several things begun; a mailbox and a bisect forgotten, a squash and a stash named.
- `run_bump_back_tests.rs`, NEW: the modes of a clean file and a directory; what lies in the place of a file or its directory; a file that was there before moved there or to another name, and refusing a bump that ends well; a file made under the number of a deleted one; a link of the disk to another file; a repository whose git directory went, or that lies on a tracked file; a root lock behind a link; a submodule moved again or gone; an entry whose file went.
- `run_bump_left_tests.rs`, `run_bump_again_tests.rs`: a line written on purpose; a copy taken by the command, with its lock; a lock without the package or at another version, and one whose update cannot be made.
- `run_bump_tests.rs`: a directory's mode among what stood.
- `held_at_tests.rs`, NEW: a file and a directory are their owner's alone while they are put back.
- `lines_lock_tests.rs`: a lock with no manifest beside it.
- `git_pushed_tests.rs`: both settings in each order; what git's check passes; a deletion refused.
- `run_push_tests.rs`: a whole run into a submodule that is refused.
- `homma-core/src/swap/tests.rs`: a swap under each setting of submodules, and over a mirror.
- `homma-engine/tests/save_over_settings.rs`, `save_beside_others.rs`: a save under each, and over a mirror.
- `homma-engine/tests/release_command.rs`: the badges verb over a mirror moves nothing.
- Every file of theirs that starts git: through the helper. `homma-core/src/testing_tests.rs`, NEW, and a test of `release_command.rs` hold that.

## Comparison to deprecated changelist

The one before it named `held.rs` beside `as_found.rs`, had the save push submodules as the person's settings have it, a lock asked about only at the version moved from, and nothing of what may lie in the place of a file. Its other lines are as they were, each now under the file it is of.

### CHANGE: `mock/crates/homma-core/src/release/lines.rs`

As it was.

### CHANGE: `mock/crates/homma-core/src/release/as_found.rs`

New: the submodules, and what was there before. `AsFound::read` refuses as it did there, and `AsFound::begun` is gone, `left_open` in its place.

### NEW: `mock/crates/homma-core/src/release/held.rs`

Under `as_found/`, `Held` with `Before` and `Modes`.

### CHANGE: `mock/crates/homma-core/src/release/bump.rs`

As it was.

### CHANGE: `mock/crates/homma-core/src/release/locks.rs`

New: `Locks::undone` compares every version, and not the one moved from alone.

### CHANGE: `mock/crates/homma-core/src/release/run_error.rs`

`ReleaseError::UnderWay` as it was, with `run.rs`, which asks at the start of a run.

### CHANGE: `mock/crates/homma-core/src/release/git/merged.rs`

New: a mailbox and a bisect forgotten.

### CHANGE: `mock/crates/homma-core/src/release/git/destination.rs`

`PushedTo::named` as it was. New: `Submodules`, which `PushedTo::push` takes, and by which the save checks and the swap passes over.

### CHANGE: `mock/crates/homma-core/src/release/git/pushed.rs`

The last of the two settings is read in `destination.rs`.

### CHANGE: `mock/crates/homma-core/src/release/git.rs`

As it was.

### CHANGE: `mock/crates/homma-core/src/swap.rs`, `mock/crates/homma-core/src/save.rs`

The save checks submodules and leaves them to no setting.

### CHANGE: `mock/crates/homma-core/src/testing.rs`

As it was.

### CHANGE: `mock/crates/homma-engine/src/cmd/release/mod.rs`

New: the save's words, in `cmd/save.rs`.

### CHANGE: the tests of the release, the swap, the lease and the save

New: the tests of what the third topic says, and each file by its name.
