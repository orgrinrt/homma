# src changelist

Descends from `202612071136-kkuw_changelist.doc.lock.md` and the round's one topic,
`202612071136-kkuw_topic.no-test-changes-what-its-binary-shares.md`. Replaces
`202612071136-kkuw_changelist.src.deprecated.md`. No production code changes; no test is deleted,
ignored or weakened, and every moved test keeps its body and its assertions.

## CHANGE: the fixture FROM `own_process(module, name) -> bool` TO `own_process() -> Option<OwnProcess>`
File: `mock/crates/homma-fixture/src/lib.rs`, `mock/crates/homma-fixture/src/tests.rs`
- `own_process` reads the test's path from the name of the current thread, and fails where the
  thread has none. In the child, where the variable holds that path, it writes the mark, its own
  process id in a file the parent named on the child's command, and answers `Some(OwnProcess)`.
  Elsewhere it starts the child with `--exact <path> --test-threads 1`, checks it with `passed`,
  checks the child's output holds `test <path> ... ok`, reads the mark and fails unless it is
  there and names another process than this one, and answers `None`.
- `OwnProcess` has a private field and is not `Send`. Its methods `set_var`, `remove_var`,
  `set_panic_hook` and `take_panic_hook` are the only writes; the `unsafe` blocks are its own.
- `alone` and `passed` stay for the tests that need a child for something else; `alone` and
  `own_process` share one builder of the child's command.
Verification:
- `a_variable_set_in_its_own_process_stays_out_of_the_test_process` asserts in the child that
  the variable naming the test holds this test's path, sets a variable and leaves a file named
  by the parent's process id; in the parent it asserts the variable is absent and the file is
  there. With `own_process` made to answer `Some` always it fails in the test process, and with
  it made to answer `None` and start nothing it fails for want of the file; each mutant is run
  once and put back.
- `a_call_from_a_thread_named_for_another_test_fails`: `own_process` called on a thread named
  for an existing test that never calls it fails for want of the mark, and on one named for no
  test fails as `passed` does.
- `a_test_failing_in_its_own_process_fails_where_it_was_started` stays.

## CHANGE: the variables git hands a hook FROM written by `hand_a_hook_s_variables` TO named by `a_hook_s_variables` and set by the test
File: `mock/crates/homma-core/src/testing.rs`, `mock/crates/homma-core/src/release/git_tests.rs`,
`mock/crates/homma-core/src/release/git_named_tests.rs`, `mock/crates/homma-core/src/release/hygiene_tests.rs`,
`mock/crates/homma-engine/src/cmd/lease/tests.rs`, `mock/crates/homma-engine/src/cmd/util_git_tests.rs`,
`mock/crates/homma-engine/src/cmd/migrate_git_tests.rs`, `mock/crates/homma-engine/src/cmd/search/discover_git_tests.rs`
- `a_hook_s_variables(other)` reads git once, as before, and hands back the eight pairs; it is
  safe and writes nothing. Each test sets them through its `OwnProcess`.
Verification: with the clearing taken out of the reader of git once, the test of a read that
ignores its caller's variables fails in its child and where it was started; the clearing is put
back.

## CHANGE: every other write of a test FROM `std::env` and `std::panic` TO the test's `OwnProcess`
File: `mock/crates/homma-core/src/hooks/run.rs` (`GIT_INDEX_FILE`), `mock/crates/homma-core/src/forge/token_tests.rs`,
`mock/crates/homma-core/src/forge/github_tests.rs`, `mock/crates/homma-core/src/forge/forgejo_tests.rs`,
`mock/crates/homma-engine/src/cmd/verify.rs` (its shorthand goes), `mock/crates/homma-engine/src/panicked_tests.rs`,
`mock/crates/homma-api/tests/the_home_must_be_known.rs`, `mock/crates/homma-core/tests/reads_the_local_config.rs`
- The two binaries of one test move like the rest; `homma-api` takes `homma-fixture` as a
  dev-dependency where it does not yet.

## CHANGE: the lint `a-test-changes-its-process-only-in-its-own`, new
File: `mock/lints/a_test_changes_its_process_only_in_its_own.rs`
- A repository lint at error over `mock/crates/*`: in a file under a crate's `tests/`, a file
  named `tests.rs` or ending in `_tests.rs`, and every module marked `#[cfg(test)]`, a call
  whose path ends in `env::set_var`, `env::remove_var`, `env::set_current_dir`,
  `panic::set_hook` or `panic::take_hook`, or a bare call of one of those names, is refused.
  A method call, `own.set_var(..)`, is not such a call.
- It reads what the locked design says it reads: every item gated on a `cfg` that holds `test`
  (`cfg(test)`, `cfg(all(test, unix))`, not `cfg(not(test))`), whatever comments or attributes
  stand between the gate and the item; and every file a module declaration in test code reaches,
  by `#[path]` or by the module's place, whatever the file is named, to the end of the chain.
- Besides a call by path or bare name it refuses a bound path, `let f = std::env::remove_var::<&str>`,
  and a `use` that brings a write in, renamed or by a glob of `std::env` or `std::panic`.
Verification: its tests show each refused call found in a `tests/` file, a `_tests.rs` file and a
`#[cfg(test)]` module, a method call of an `OwnProcess` and the same call in production code
passing, and the tree as it lands passing. Each widening has its failing case: a renamed import, a
glob and a bound path; a `cfg(all(test, unix))` gate with a doc comment after it and a gated
function; files reached by `#[path]`, by a module's place, through a nested inline module and
through a file reached that way. A raw write put into a test of `cmd/search/tests_fresh.rs`, a file
reached only by a module declaration, is refused, and taken out again.

## Comparison to deprecated changelist

### change: the fixture from `alone` and `passed` to those and `own_process` built on them
Kept, and widened: `own_process` takes no name, answers an `OwnProcess` rather than a boolean,
and holds the child to a mark; its tests now fail under each of the two mutants of the read.

### change: the tests that hand a test the variables of a hook from setting them in the test process to setting them in a process of their own
Kept, with the helper changed: it now names the variables and writes nothing, and each test sets
them through its `OwnProcess`.

### change: the commit hook's index test from setting `git_index_file` in the test process to its own process
Kept: it still runs in its own process, and now sets and removes `GIT_INDEX_FILE` through its
`OwnProcess` instead of `std::env`.

### change: the forge token tests from setting a token variable in the test process to their own process
Kept: they set their variables in the child, now through `OwnProcess`, rather than having them
handed on the child's command, as the design now says; the shorthand in `verify.rs` goes.

### change: the panic report test from replacing the panic hook in the test process to its own process
Kept: it replaces and takes the hook through its `OwnProcess`.

### left as they are
Narrowed: the two binaries of one test now move like the rest; the five tests that call `alone`
and `passed` themselves still stay.

### checks
Kept, with the lint's own tests and `cargo mock --lint-only --commit` over the tree it adds.
Three plain `cargo test` runs in `mock/`, none failing; `cargo mock test`, with the test history it
writes committed; `cargo mock check` with every row.
