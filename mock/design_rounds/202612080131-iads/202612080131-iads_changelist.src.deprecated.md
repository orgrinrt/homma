# src changelist

Descends from `202612080131-iads_changelist.doc.lock.md` and the round's one topic,
`202612080131-iads_topic.the-check-on-a-test-s-process-reads-what-it-refuses.md`. No production code
changes; no test is deleted, ignored or weakened. Each case below is committed failing before the
change that makes it pass, and each is named with what it holds.

## CHANGE: the check reads a module alias FROM refusing only `env::` and `panic::` TO following a `use` alias of them
File: `mock/lints/a_test_changes_its_process_only_in_its_own.rs`
- A `use` of the file that gives `std::env` or `std::panic` another name, whole, in a group or by
  `self as`, makes `alias::set_var` and the other four names refused like the path itself.
Verification: `a_module_alias_of_a_write_s_module_is_followed` refuses `use std::env as e;` with
`e::set_var`, `use std::{env as e, panic}` with `e::remove_var`, `use std::env::{self as e}` with
`e::set_current_dir`, and `use std::panic as p;` with `p::take_hook()`; it passes `e::var(..)` read
through the alias, an alias of a module that is none of the two, and an alias the file never uses
for a write.

## CHANGE: the check reads macros FROM its walk of calls and paths, which has none in a token tree TO a read of their tokens
File: `mock/lints/a_test_changes_its_process_only_in_its_own.rs`
- The body of a `macro_rules!` definition and the arguments of an invocation are read token by
  token, skipping string and character literals and comments. A write path, a bound path and a bare
  call of one of the five names are refused there; a name after a dot is not.
Verification: `a_write_inside_a_macro_is_refused_by_its_tokens` refuses a path in a `macro_rules!`
body, in the arguments of `assert!` and of `assert_eq!`, in a macro inside a macro's arguments, a bare
call there, and a path through an alias there; it passes `own.set_var(..)` in the same places, the
same text inside a string literal and inside a comment, and the same macro in production code.

## CHANGE: the check reads a `use` FROM a search of its text TO its tree
File: `mock/lints/a_test_changes_its_process_only_in_its_own.rs`
- A `use` is flattened to its paths, whatever its groups. A glob of `std::env` or `std::panic`, a
  path ending in one of them and a name, and an alias are told apart; the finding of a glob names the
  glob.
Verification: `a_use_group_with_self_or_a_name_and_a_glob_is_refused` refuses `use std::env::{self, *}`,
`use std::env::{var, *}`, `use std::{env::{self, *}, panic}` and `use std::panic::{*}`; it passes
`use std::env::{self, var}`, `use std::env;` and `use std::panic::Location;`. The cases of
`a_renamed_import_a_glob_and_a_bound_path_are_refused` stay as they are.

## CHANGE: the check reads a `cfg` FROM a search of its words TO its predicate
File: `mock/lints/a_test_changes_its_process_only_in_its_own.rs`
- A gate holds `test` where `test` stands in the predicate as an atom with an even number of `not`
  above it. A name-value pair is none. An inner attribute gates what it sits in, a file or a module
  body.
Verification: `a_gate_is_read_as_a_predicate` holds each as test code: `cfg(test)`, `cfg( test )`,
`cfg(all(test, unix))`, `cfg(all(unix, test))`, `cfg(any(test, feature = "x"))`, `cfg(not(not(test)))`,
and `#![cfg(test)]` at the head of a file and of a module body; and none as test code:
`cfg(feature = "test")`, `cfg(not(test))`, `cfg(not(any(test, unix)))`, `cfg(not(all(test, unix)))`,
`cfg(all(not(test), unix))` and `cfg_attr(test, derive(Debug))`. Each is shown with a write in the item
it gates.

## CHANGE: the check reads nothing FROM passing TO a finding at error
File: `mock/lints/a_test_changes_its_process_only_in_its_own.rs`
- A listing of crates that is absent or holds no crate, a file whose text cannot be read, and a file
  the parser gives up on or returns with a syntax error in it that holds the name of a write, are
  each a finding of the check, named by the file or the directory, saying what could not be judged.
- The grammar of the parser fails on code that compiles: a variable named `raw` borrowed as `&raw`
  returns a syntax error, and four files of the tree do so. A syntax error that holds the name of no
  write hides none the check looks for, so it is no finding; a finding for every syntax error would
  refuse those files until a variable is renamed in production code, which this round does not
  touch. The locked design reads wider here ("one that does not parse"), and the check holds to it
  where a write could hide.
Verification: `a_tree_with_no_crate_in_it_is_a_finding` (no `crates` directory, an empty one),
`a_file_that_cannot_be_read_is_a_finding` (a file whose bytes are no text) and
`a_file_that_does_not_parse_is_a_finding` (a test file and a production file with a syntax error
holding a write's name are findings; a test file that borrows `&raw` of a variable and compiles is
not); the existing case that a crate's test code is found on disk stays as the control that a
readable tree gives no such finding. The check run over the tree as it lands gives none.

## CHANGE: a bare call that is a function of the file's own FROM a finding that tells of `own_process` only TO one that also says to rename it
File: `mock/lints/a_test_changes_its_process_only_in_its_own.rs`
- The behaviour stays: a bare call of one of the five names is refused. The message of a finding for a
  bare call names the rename of a function of the file's own as the other way out.
Verification: `a_bare_call_is_refused_and_its_finding_names_the_rename` holds a test file that defines
`fn set_var` and calls it bare, refused, and the message naming both `own_process` and the rename; and
holds that a method call of the same name in the file is not refused.

## CHANGE: `own_process` FROM answering a witness on every call in the child TO answering one a process
File: `mock/crates/homma-fixture/src/lib.rs`, `mock/crates/homma-fixture/src/tests.rs`
- In the child, the call that answers takes a flag held for the process, and a call finding it taken
  fails with a message saying one `OwnProcess` is made a process. The call that starts the child, in
  the test process, is not counted.
Verification: `a_second_own_process_in_the_child_is_refused` takes the witness, then asks again on the
test's own thread and on a thread the test names with its own path, and holds both calls to fail while
the first witness still writes; in the test process it holds that the test, which started its child,
passes only where its child passed. The cases already there stay: a call from a thread named for
another test, for no test, and the control on a thread named for a test that calls it.

## The tree under the stricter check
A search of the tests of `mock/crates` for the five names finds the writes through an `OwnProcess`
and the engine's own install of its panic report in production code, and no other write; so no test
moves under the stricter check. The check run over the tree after the change says so, and the result
is part of the hand-back.

## Checks
`cargo mock test --full` for `homma-fixture` and the lints with their counts, `cargo mock --lint-only
--commit`, `cargo mock`, `cargo check --workspace --all-targets` in `mock/`, `cargo mock check`.
