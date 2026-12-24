# src changelist

The source of `202612231731-jazq_changelist.doc.lock.md`. Tests first, each seen failing.

## Part 1: what is put back

- `mock/crates/homma-core/src/release/git/paths.rs`, `set_index`: an entry that differs from the tree and from the file replaced, not refused.
- `mock/crates/homma-core/src/release/as_found.rs`: the files git is told to pass over held and put back; a refusal that says what moved not said again beside what is left.

## Part 2: what is refused

- `mock/crates/homma-core/src/release/leads.rs`: new, where a path leads through its links, and whether git can commit what is there.
- `mock/crates/homma-core/src/release/bump.rs`: the refusal before the first write asked of the file at the end of each link; the bump read again after each command.
- `mock/crates/homma-core/src/release/locks.rs`: whether a lock still holds the version moved from.
- `mock/crates/homma-core/src/release/run_error.rs`: a command that ended well and left the bump wrong.
- `mock/crates/homma-core/src/release/mod.rs`: the new module.

## Part 3: what the command inherits

- `mock/crates/homma-core/src/release/pre_release.rs`: the command run with git's variables and the run's credentials taken out.
- `mock/crates/homma-core/src/release/git.rs`, `git/vars.rs`: the list of git's variables read by the release.
- `mock/crates/homma-core/src/release/built_build.rs`: the words of the contract that clears variables, which both now use.
- `mock/crates/homma-core/src/forge/token.rs`: every variable a workspace manifest names a token in.
- `mock/crates/homma-core/src/release/run.rs`, `mock/crates/homma-engine/src/cmd/release/mod.rs`: those variables handed to the run.

## Part 4: tests

- `mock/crates/homma-core/src/release/run_bump_tests.rs`: the commit hook's path set by the shared helper.
- `mock/crates/homma-core/src/release/run_bump_again_tests.rs`: new, a commit hook and commands that edit what was staged, links that lead out of what git commits, what a command inherits, and what one that ends well leaves.
- `mock/crates/homma-core/src/release/run_bump_refusal_tests.rs`: what a command writes into a passed-over file and an ignored one.
- `mock/crates/homma-core/src/release/run_tests.rs`: the setup names no credential.
- `mock/crates/homma-core/src/forge/token_tests.rs`: the variables a manifest names.

## Part 5: the record

- `mock/test-history/`: what the runs record.
