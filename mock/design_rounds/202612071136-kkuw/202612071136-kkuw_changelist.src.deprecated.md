# src changelist

Descends from `202612071136-kkuw_changelist.doc.lock.md` and the round's one topic,
`202612071136-kkuw_topic.no-test-changes-what-its-binary-shares.md`. No production code changes;
no test is deleted, ignored or weakened. Each moved test gains one call at its head and keeps its
body and its assertions.

## CHANGE: the fixture FROM `alone` and `passed` TO those and `own_process` built on them
File: `mock/crates/homma-fixture/src/lib.rs`, `mock/crates/homma-fixture/src/tests.rs`
Verification: `a_variable_set_in_its_own_process_stays_out_of_the_test_process` sets a variable
in its child and finds it absent in the parent; its failing control,
`a_test_failing_in_its_own_process_fails_where_it_was_started`, shows a test failing in its child
failing the test that started it.

## CHANGE: the tests that hand a test the variables of a hook FROM setting them in the test process TO setting them in a process of their own
File: `mock/crates/homma-core/src/testing.rs` (the note on `hand_a_hook_s_variables` only),
`mock/crates/homma-core/src/release/git_tests.rs`, `mock/crates/homma-core/src/release/git_named_tests.rs`,
`mock/crates/homma-core/src/release/hygiene_tests.rs`, `mock/crates/homma-engine/src/cmd/lease/tests.rs`,
`mock/crates/homma-engine/src/cmd/util_git_tests.rs`, `mock/crates/homma-engine/src/cmd/migrate_git_tests.rs`,
`mock/crates/homma-engine/src/cmd/search/discover_git_tests.rs`
Tests: `a_read_naming_its_repository_by_its_directory_gives_the_same_with_another_s_variables_set`;
the five of `git_named_tests.rs`; `the_rows_read_the_repository_named_whatever_a_hook_was_handed`;
`a_lease_is_read_from_the_clone_named_whatever_a_hook_was_handed`;
`the_clone_and_the_git_directory_are_asked_of_the_repository_named`;
`the_mirror_pushed_is_the_repository_named`; `a_member_s_git_directory_is_asked_of_the_member_named`.
Verification: with the clearing taken out of the reader of git once (`named` handing
`run_clearing` no variables), the first of them fails in its child and fails where it was started;
the clearing is put back.

## CHANGE: the commit hook's index test FROM setting `GIT_INDEX_FILE` in the test process TO its own process
File: `mock/crates/homma-core/src/hooks/run.rs`
Test: `a_commit_hook_matches_the_staged_paths_of_the_index_the_commit_is_made_from`.

## CHANGE: the forge token tests FROM setting a token variable in the test process TO their own process
File: `mock/crates/homma-core/src/forge/token_tests.rs`, `mock/crates/homma-core/src/forge/github_tests.rs`,
`mock/crates/homma-core/src/forge/forgejo_tests.rs`, `mock/crates/homma-engine/src/cmd/verify.rs`
Tests: `the_variable_wins_over_the_command`, `an_empty_variable_is_not_a_credential_and_falls_through`,
`a_registry_resolves_the_same_way_a_forge_does`; `new_reads_token_from_env` in each of the two
clients; the ten tests of `verify.rs` that set or remove a token variable.

## CHANGE: the panic report test FROM replacing the panic hook in the test process TO its own process
File: `mock/crates/homma-engine/src/panicked_tests.rs`
Test: `a_panic_prints_its_location_and_a_fixed_sentence_and_never_its_payload`.

## Left as they are
`homma-api/tests/the_home_must_be_known.rs` and `homma-core/tests/reads_the_local_config.rs`,
each the only test of its binary; the five tests that call `alone` and `passed` themselves, as the
doc changelist names them.

## Checks
Three plain `cargo test` runs in `mock/`, none failing; `cargo mock test`, with the test history it
writes committed; `cargo mock --lint-only --commit`; `cargo mock check`.
