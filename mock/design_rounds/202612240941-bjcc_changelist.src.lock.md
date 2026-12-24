# src changelist

The source of the round of the topic `a-text-is-on-the-disk-before-anything-goes`. Each new test is seen failing over the source it is about first, or by a planted fault where the source did right already.

## CHANGE: `mock/crates/homma-core/src/release/as_found.rs`

- `AsFound::read`: refuses a clone git could not read whole; a lock beside held by its path in the clone.
- `AsFound::put_back`: the directories that are there, then every text beside, then what is taken away. The two passes over the held paths become one.
- `AsFound::left_open`: a repository that was there before and is new to git refuses.
- `AsFound::unless`: what was taken away goes with the refusal.

## CHANGE: `mock/crates/homma-core/src/release/as_found/held.rs`

- `Held::save`, NEW: the text beside, or what is put back nowhere known. `Held::put_at` takes the text from there.
- `Modes::open_dirs`: those that are there alone. `Modes::make_dirs`, NEW, the others.

## CHANGE: `mock/crates/homma-core/src/release/as_found/before.rs`

- `Before`: NEW, the names a text beside never takes, where each text is, what was taken away and whether the disk gave no time for one. `Before::made_beside`: a name too long cut.
- The words of a moved file.

## CHANGE: `mock/crates/homma-core/src/release/run_error.rs`

- `ReleaseError::NotAsFound`: NEW, what was taken away, said also where all else is as it was. `ReleaseError::Unopened`, NEW.

## CHANGE: `mock/crates/homma-core/src/release/git/status.rs`, `mock/crates/homma-core/src/release/git/paths.rs`, `mock/crates/homma-core/src/release/git.rs`

- The calls that ask what changed and those over paths ask by git's defaults for what of a file it compares. `unopened`, NEW: the directory git's warning names.

## CHANGE: the tests of the release

- `run_bump_saved_tests.rs`, NEW. Those of a text beside in `run_bump_moved_tests.rs`, `run_bump_names_tests.rs` and `held_at_tests.rs` as the design has it now.
