# src changelist

The source of the round `what-the-last-round-of-the-release-said-and-did-not-hold`. Each new test is seen failing over the source before it, or over the fault it names where it pins what holds already.

## CHANGE: `mock/crates/homma-core/src/release/git.rs`

- `push`, `delete_branch`, `is_pushed` and the reading of a refused line move to `git/pushed.rs`, and `StatusEntry`, `status_entries`, `untracked` and `modified` to `git/status.rs`, given again under the names they had. The file was over the bound of a source file.
- `fetch_tag_object`'s own words: FROM the object brought as the remote answers it TO the tag fetched by its name and the object the remote answered looked for.

## CREATE: `mock/crates/homma-core/src/release/git/pushed.rs`

- `push` and `delete_branch`: FROM a push that takes along the tags a person's settings add TO `--no-follow-tags` on both.

## CREATE: `mock/crates/homma-core/src/release/git/status.rs`

- What moved from `git.rs`, unchanged.

## CREATE: `mock/crates/homma-core/src/release/git_pushed_tests.rs`

- NEW `a_push_takes_no_tag_the_settings_add_and_none_of_its_refusals`: a remote that refuses every tag and takes the branch.
- NEW `a_branch_deleted_takes_no_tag_along`.
- NEW `a_hook_that_prints_the_words_of_a_refusal_is_no_refusal_and_is_heard`: a hook of the clone that prints them on standard output, as a person sees them and as a row of a table.

## CHANGE: `mock/crates/homma-core/src/release/history.rs`

- `retarget`: FROM `--cleanup=whitespace` TO `--cleanup=verbatim` over the message with one newline at its end.

## CHANGE: `mock/crates/homma-core/src/release/history_tests.rs`

- The tests of `orphans` and `retarget` move to a file of their own. The file was over the bound.

## CREATE: `mock/crates/homma-core/src/release/history_retag_tests.rs`

- What moved from `history_tests.rs`, the tag object a test writes and its text read back given a function each.
- NEW `a_moved_tag_keeps_the_white_space_inside_its_message`.

## CHANGE: `mock/crates/homma-core/src/swap/tests.rs`

- NEW `a_write_that_was_built_on_has_moved`.

## CHANGE: `mock/crates/homma-engine/src/cmd/lease/tests.rs`

- NEW `a_branch_that_moves_under_every_try_is_said_to_and_nothing_is_said_of_the_write`.
- NEW `a_write_that_was_built_on_is_written_anew_by_a_take_and_not_by_a_release`.

## CHANGE: `mock/crates/homma-engine/src/cli/release/auth.rs`

- The help of `--no-browser` and its comment: FROM a mint page's url TO a page's.
