# src changelist

Descends from `202612080131-iads_changelist.doc.lock.md` and the round's two topics,
`202612080131-iads_topic.the-check-on-a-test-s-process-reads-what-it-refuses.md` and
`202612080131-iads_topic.what-the-check-says-of-a-file-it-cannot-parse-and-of-a-spelling.md`.
Replaces `202612080131-iads_changelist.src.deprecated.md`. No production code changes; no test is
deleted, ignored or weakened, but one line of a test that could not fail goes, with the constant only
it used. Each case below is committed failing before the change that makes it pass.

## CHANGE: the check reads a spelling FROM the text of a path in one file TO its identifiers across the crate
File: `mock/lints/a_test_changes_its_process_only_in_its_own.rs`
- A path is read by its identifier segments, so a comment inside it is no part of a name, and a raw
  identifier (`r#set_var`) is read as the name it spells, as a path and as a bare call.
- The names a `use` gives to `std::env` and `std::panic` are collected over every file of a crate,
  from its `use` declarations and from the tokens of its macros, and resolved to a fixed point: a
  `use` that renames such a name gives the module a name too. A path through any of them is refused.
Verification: `a_spelling_of_a_path_is_read_by_its_identifiers` refuses `std::env::r#set_var(..)`, a
bare `r#set_var(..)`, `std::env:: /* c */ set_var(..)`, and the same inside the arguments of `assert!`;
`an_alias_of_an_alias_and_one_from_another_file_are_followed` refuses `use std::env as e; use e as f;`
with `f::set_var`, and an alias given in one file of a crate and used in a test file of it, by
`crate_findings`; it passes a read through such an alias and a crate with no alias at all.

## CHANGE: a bare call FROM a plain identifier before its parentheses TO any call of the name
File: `mock/lints/a_test_changes_its_process_only_in_its_own.rs`
- A call whose function is the name with a turbofish, or the name in parentheses, is a bare call, in
  code and in the tokens of a macro. A name after `fn` in a macro's tokens is a definition and no call.
Verification: `a_bare_call_is_read_with_a_turbofish_or_in_parentheses` refuses `set_var::<&str, &str>(..)`
and `(set_var)(..)` in code and in the arguments of `assert_eq!`, and passes a method call with a
turbofish; `a_function_defined_in_a_macro_body_is_no_call` passes `fn set_var(_: &str) {}` inside a
`macro_rules!` body and refuses a call of it there.

## CHANGE: a macro body FROM read for writes only TO read for the names a `use` gives, too
File: `mock/lints/a_test_changes_its_process_only_in_its_own.rs`
- An `X as Y` in the tokens of a macro that stands between a `use` and its `;` gives the name `Y` to
  the module `X` as a `use` does, and the names are collected with the rest. An `as` anywhere else
  is a cast and gives no name.
Verification: `an_alias_declared_in_a_macro_body_is_followed` refuses a write through `use std::env as e;`
declared inside a `macro_rules!` body; `an_as_that_is_no_import_gives_no_name` passes a test whose
`Cfg::set_var(1)` shares a name with a cast `env as Cfg` in a macro's tokens in another file.

## CHANGE: a name FROM standing for one module TO standing for every module it was given
File: `mock/lints/a_test_changes_its_process_only_in_its_own.rs`
- Two imports that give one name to `std::env` and to `std::panic`, in one file or across the files of
  a crate, make the name stand for both, and a write of either through it is refused.
Verification: `a_name_given_to_both_modules_refuses_a_write_of_either` refuses a write through a name
given to the other module in another file, in both directions, and through a name given to both
in two modules of one file; it passes a read through the shared name.

## CHANGE: a bare call in macro tokens FROM one parenthesis and any path after the name TO any run of them and a turbofish only
File: `mock/lints/a_test_changes_its_process_only_in_its_own.rs`
- In a macro's tokens a bare call is the name, a turbofish that closes, any number of closing
  parentheses, and its arguments; a name followed by another path, or bound with a turbofish and not
  called, is none. In code, a comment inside the parentheses of the function is skipped.
Verification: `a_bare_call_in_more_parentheses_or_with_a_comment_in_them_is_refused` refuses `((set_var))(..)`
and `((set_hook))(..)` in the arguments of `assert!` and `assert_eq!` and `(/* c */ set_var)(..)` in code;
`a_name_followed_by_a_path_in_a_macro_is_no_call` passes `apply(set_var::<&str, &str>)` and
`set_hook::Kind::A` in the arguments of `assert!`, and refuses the turbofish call there.

## CHANGE: a renamed import FROM refused for a path through `std::env` and `std::panic` only TO refused for a write's name through any module
File: `mock/lints/a_test_changes_its_process_only_in_its_own.rs`
- A `use` that gives another name to a write's name is refused whatever module it comes through.
Verification: `a_renamed_import_of_a_write_s_name_through_another_module_is_refused` refuses
`use super::set_var as put;` and `use crate::util::{take_hook as th, var};`, and passes `use super::var as v;`
and `use super::helper;`.

## CHANGE: an import in a macro body FROM read as `X as Y` only TO read in every spelling
File: `mock/lints/a_test_changes_its_process_only_in_its_own.rs`
- Between a `use` and its `;` in a macro's tokens: a `self as Y` takes the module of the `{..}` group
  it is in, so `use std::env::{self as e};` names `e`; a write's name followed by `as` is a renamed
  import and is refused, whatever module it comes through; and a glob of `std::env`, of `std::panic`
  or of a name given to one of them is refused, alone or in a group, the module of a group being
  the name before its `{`.
Verification: `an_import_inside_a_macro_body_is_read_in_every_spelling` refuses `use std::env::{self as e};`
with a write through `e`, the same in a group among others, `use super::set_var as put;`, a renamed
`take_hook` in a group, `use std::env::*;`, `use std::env::{var, *};` and `use std::panic::{self, *};`;
it passes a read through `e`, `use std::env::{self};`, a rename of `var`, a glob of `std::path` alone
and in a group, and a group of names with no glob.

## CHANGE: a bare call in macro tokens FROM closing every parenthesis after the name TO closing the groups before it
File: `mock/lints/a_test_changes_its_process_only_in_its_own.rs`
- A parenthesis before the name opens a group unless the token before it is a name, a closing
  bracket or a `!`; only as many parentheses after the name are closed as groups were opened, so a name
  that is the argument of a call, whose result is called, is no bare call.
Verification: `a_call_of_a_function_s_result_in_macro_tokens_is_no_bare_call` passes
`pick(set_var)("A", "1")` and `pick(set_hook)(f)` in the arguments of `assert!` and `assert_eq!` and in
code, and still refuses `((set_var))(..)` and `((set_hook))(..)` in macro tokens and `(set_var)(..)`.

## CHANGE: a renamed import of a write's name FROM a finding with no hint TO one that says to rename the function
File: `mock/lints/a_test_changes_its_process_only_in_its_own.rs`
- The finding of a renamed import of a write's name carries the hint the finding of a bare call
  carries: where it is a function of the file's own, rename it.
Verification: `a_renamed_import_of_a_write_s_name_says_to_rename_the_function` reads the message of
`use helpers::set_var as put;` for `own_process` and for the hint, and that of a write by its path for
`own_process` and no hint.

## CHANGE: a syntax error FROM a finding where its region holds a write's name TO one where it holds a word the check reads
File: `mock/lints/a_test_changes_its_process_only_in_its_own.rs`
- A syntax error whose region holds, as a word, a write's name or one of `env`, `panic`, `cfg`, `mod`
  and `use` is a finding; one that holds none is not. A file the parser returns nothing for and a file
  that cannot be read as text stay findings.
Verification: `a_syntax_error_holding_a_word_the_check_reads_is_a_finding` refuses a broken file for each
of the five names and of the five words; `a_syntax_error_of_the_borrow_of_raw_is_no_finding` passes
the shapes of the four files of the tree whose only fault is a borrow of a variable named `raw`. The
check run over the tree gives no finding.

## CHANGE: the witness's rustdoc FROM claiming the one thread of the test TO what the template says
File: `mock/crates/homma-fixture/src/lib.rs`, `mock/crates/homma-fixture/src/tests.rs`
- The rustdoc of `OwnProcess` says it is made once a process and stays on the thread it was made on,
  and no more.
- The two lines of `a_second_own_process_in_the_child_is_refused` that set a variable through the
  held witness and read it back cannot fail by any break of the one-witness rule, and go, with the
  constant only they used; the witness is held to the end of the test by a `drop`. The refusals on the
  test's own thread and on a named thread stay.
Verification: with the flag never set, the test with its remaining body still fails, at its first
sub-case, and it passes with the flag; the run of each is part of the checks.

## Comparison to deprecated changelist

### change: the check reads a module alias from refusing only `env::` and `panic::` to following a `use` alias of them
Kept, and widened: the names are collected over every file of a crate and resolved through each other,
and the tokens of a macro give names too.

### change: the check reads macros from its walk of calls and paths, which has none in a token tree to a read of their tokens
Kept, and widened: a `macro_rules!` body and the arguments of `assert!` and `assert_eq!` are read for a
turbofish or parenthesised call, a comment inside a path and a raw identifier, and a definition after
`fn` is no call.

### change: the check reads a `use` from a search of its text to its tree
Kept as it is.

### change: the check reads a `cfg` from a search of its words to its predicate
Kept as it is.

### change: the check reads nothing from passing to a finding at error
Changed: a syntax error is a finding where its region holds a word the check reads, not only a write's
name, because an alias, a glob, a gate or a module declaration holds no write's name and could pass
unread inside one.

### change: a bare call that is a function of the file's own from a finding that tells of `own_process` only to one that also says to rename it
Kept, and widened to a call with a turbofish or in parentheses.

### change: `own_process` from answering a witness on every call in the child to answering one a process
Kept; the rustdoc of `OwnProcess` is brought to what the template says, and the test's tautological lines
go.

### the tree under the stricter check
Kept: no test of the tree moves under the stricter check, and the four files whose only fault is the
borrow of a variable named `raw` stay unrefused, production code untouched.

### checks
Kept, with the lints' own tests, `cargo mock test --full` for `homma-fixture`, `cargo mock
--lint-only --commit`, `cargo mock`, `cargo check --workspace --all-targets` in `mock/`, and `cargo mock
check`.
