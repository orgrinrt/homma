# src changelist

The source of the round whose doc changelist brings the pages a reader meets to what the trunk does. The comments the launcher's package ships, and one test, are made to say what is so. No behaviour changes beyond the wording of one refusal, no public signature changes, no version moves, and no `allow`, `expect` or `ignore` is added.

## Changes

`launcher/src/lib.rs`:

- The summary line of the crate documentation reads "the launcher for the homma engine". The last sentence of the paragraph on what lives in the crate, on what the extraction was for, is removed.
- The documentation of `CANONICAL_URL` says the url is handed to `git ls-remote` and `cargo install --git` on machines that have no say in which keys they hold, and that somebody who wants ssh sets `homma_git`. It named whose machine it is not.
- The documentation of the descriptor's check: a literal written out whole has a missing field as a build error, a spread does not, and the line makes the same refusal. It was put as a cost bought back.
- The comment in `engine_dir_holds_the_engine` on `renki::package_name` states why a document read beats a text scan, and does not tell that there was a scan here.

`launcher/src/workspace/mod.rs`:

- The module documentation says the command makes a plain clone of a content repository, knows nothing about identities, and that standing a participant's workspace up from a registry entry is the engine's. It named a throwaway session and a design.

`launcher/src/workspace/git.rs`:

- The module documentation no longer says whose scripts the subprocess replaces. The documentation of the working trunk says a plain clone holds the last release rather than what is being worked on, and names no rules.

`launcher/src/workspace/reap.rs`:

- A worktree is "somebody's checkout", and the worktrees a workspace keeps under `.worktrees/` are "the worktrees it makes". Both named a seat and the workspace's rules. The refusal of `reap` over worktrees says "somebody's checkouts" where it said "somebody's seats", the one wording of a message that changes, and no test names it.

`launcher/tests/descriptor_names_the_tree.rs`:

- The test `the_opt_out_the_readme_names_is_the_one_the_launcher_reads` reads the launcher's readme and asserts that it names, in backticks, the variable the descriptor derives. It asserted the derived name alone and read no readme, so it passed with the sentence gone. The name it checks is the one before, `HOMMA_NO_SELF_UPDATE`.

## Tests that hold the behaviour

- `the_opt_out_the_readme_names_is_the_one_the_launcher_reads`: fails when the launcher's readme stops naming the variable, and when the derived name is not `HOMMA_NO_SELF_UPDATE`.
- `the_readme_names_the_launchers_commands` and `the_readme_examples_are_real`: read the root readme, whose `homma workspace` row is rewritten in the doc changelist. The first parses every form the row writes against the launcher's own parser and runs the `config` verbs, so the added `--branch <name>` and `--force` are parsed as forms; the second runs each command span of the readme against the engine's help.

## A correction to the doc changelist

- The doc changelist, locked, says the launcher readme gives `--engine`'s directory as `mock/crates/homma-engine`. The readme gives it as the directory of the `homma-engine` package, which the launcher names when it is given the top of the repository, since a path with `mock/` in it is no sentence for a stranger on the registry.

## Left, and why

- The crate-level documentation of `homma-store` and a few comments of `homma-store` and `homma-org` speak of a design round and of reviews. The crates are published nowhere and the text is not rustdoc of a published package. It is left, and the crate summaries and designs beside it say what is so.
- The tagline of the readmes and the manifest, which says the tool speaks git itself, is the owner's line and stands. The launcher's `git.rs` runs the `git` executable, and the doc changelist names this as open.

## Not changed

- Every version, every dependency, every lint level and every public signature.
