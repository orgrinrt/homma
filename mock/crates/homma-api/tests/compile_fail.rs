//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Cases that must not compile.
//!
//! `harness-the-type-system.md`: when the right fix makes a case
//! unrepresentable, the case does not vanish from the suite, it becomes a
//! compile-fail test asserting that it stays unrepresentable. Otherwise a later
//! loosening of a bound silently restores the illegal state and every remaining
//! test still passes, because none of them names it.

#[test]
fn an_answer_of_a_set_family_does_not_compile_and_one_of_a_keyed_family_does() {
    let t = trybuild::TestCases::new();
    t.pass("tests/compile_pass/an_answer_of_a_keyed_family.rs");
    t.compile_fail("tests/compile_fail/composition/an_answer_of_a_set_family.rs");
}

#[test]
fn the_place_writer_takes_a_reachable_place_and_not_a_persons() {
    let t = trybuild::TestCases::new();
    t.pass("tests/compile_pass/a_reachable_place_handed_to_the_writer.rs");
    t.compile_fail("tests/compile_fail/places/a_persons_place_handed_to_the_writer.rs");
}

#[test]
fn the_place_writer_takes_the_shared_file_for_its_sweep_and_not_as_a_place() {
    let t = trybuild::TestCases::new();
    t.pass("tests/compile_pass/the_shared_file_handed_to_the_writer_s_sweep.rs");
    t.compile_fail(
        "tests/compile_fail/places/the_shared_file_handed_where_a_reachable_place_is_taken.rs",
    );
}

#[test]
fn a_relative_path_cannot_reach_the_git_contract() {
    trybuild::TestCases::new().compile_fail("tests/compile_fail/*.rs");
}
