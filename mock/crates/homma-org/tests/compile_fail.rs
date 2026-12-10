//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Cases that must not compile, each beside a control that does.
//!
//! A composed seat is a value only the check makes. Each way of making one
//! without it, a constructor called from outside, a `Default`, a `Deserialize`
//! and a `From` of a text, is a case here, so a later impl that opens one of
//! them fails this test rather than passing every other. So are a class list
//! made outside the load and a role target of a bare list, which could be
//! empty. So are a key's levels, a row's place, a row's id, a printed line and
//! a writable key, each made from a text, by default or by a read of any text,
//! a guard entry made from a text or added as bare levels of text, and a
//! printed sentence or mark made from a text. A key's levels are built by the
//! read of a row, of a guarded entry, of the vendor's list and of the write
//! record, each from a file and never from a text; and a guarded list's line,
//! a user hook registration and the blessing's words, the three `changes`
//! alone takes, only by the read of their committed source.

#[test]
fn a_composed_seat_a_role_target_and_a_class_list_are_made_only_by_their_checks() {
    let t = trybuild::TestCases::new();
    t.pass("tests/compile_pass/the_check_makes_a_composed_seat.rs");
    t.pass("tests/compile_pass/the_load_gives_a_role_target_and_a_class_list.rs");
    t.pass("tests/compile_pass/a_row_read_gives_the_names_a_line_is_built_from.rs");
    t.pass("tests/compile_pass/the_guard_gives_a_writable_key.rs");
    t.pass("tests/compile_pass/the_config_read_adds_guard_entries.rs");
    t.pass("tests/compile_pass/a_line_takes_homma_s_own_sentences_and_marks.rs");
    t.pass("tests/compile_pass/the_rows_give_a_denial_s_reason_and_allowed_form_to_a_line.rs");
    t.compile_fail("tests/compile_fail/*.rs");
}

#[test]
fn a_writable_key_of_one_route_is_not_taken_where_another_route_s_is() {
    let t = trybuild::TestCases::new();
    t.pass("tests/compile_pass/routes/each_route_s_key_is_taken_where_its_route_is.rs");
    t.compile_fail("tests/compile_fail/routes/*.rs");
}

#[test]
fn the_set_a_place_is_given_is_built_only_by_the_reads_of_this_crate() {
    let t = trybuild::TestCases::new();
    t.pass("tests/compile_pass/given/the_layout_gives_a_place_its_set.rs");
    t.compile_fail("tests/compile_fail/given/*.rs");
}

#[test]
fn a_key_s_levels_are_built_by_every_read_of_a_key_and_by_nothing_else() {
    let t = trybuild::TestCases::new();
    t.pass("tests/compile_pass/levels/every_read_of_a_key_gives_its_levels.rs");
    t.compile_fail("tests/compile_fail/levels/*.rs");
}

#[test]
fn a_wrapper_s_registration_is_built_only_by_the_read_of_the_wrappers_homma_wrote() {
    let t = trybuild::TestCases::new();
    t.pass("tests/compile_pass/wrappers/the_read_of_the_wrappers_gives_the_regen_s_set.rs");
    t.compile_fail("tests/compile_fail/wrappers/*.rs");
}

// Fails if the row form of a denial row is public again with its `of`, or the read of the recorded
// rows from forms a caller hands in is: a case then compiles that writes a loaded row's text out,
// or that takes a denial's reason and allowed form from a loaded set.
#[test]
fn a_denial_s_text_leaves_a_loaded_set_only_through_the_binding_record() {
    let t = trybuild::TestCases::new();
    t.pass("tests/compile_pass/denials/the_record_s_write_and_read_give_a_denial_s_text.rs");
    t.compile_fail("tests/compile_fail/denials/*.rs");
}

// Fails if `RecordedCalls::of` or `RecordedList::of_seat` takes the items of a seat again, instead of
// the composed seat: a case then compiles that hands them items made outside composition.
#[test]
fn the_recorded_lists_and_calls_are_built_only_from_a_composed_seat() {
    let t = trybuild::TestCases::new();
    t.pass("tests/compile_pass/recorded/a_composed_seat_gives_the_recorded_lists_and_calls.rs");
    t.compile_fail("tests/compile_fail/recorded/*.rs");
}

// Fails if `ReachedPlace` gains a public field or a public constructor: the case builds a place by
// hand and compiles. Also fails if the writer's place is the enum of `homma-api` again, since the
// second case then compiles.
#[test]
fn a_place_built_outside_the_layout_does_not_compile() {
    let t = trybuild::TestCases::new();
    t.pass("tests/compile_pass/places/the_layout_and_the_regen_give_the_writer_its_places.rs");
    t.compile_fail("tests/compile_fail/places/a_place_built_outside_the_layout.rs");
    t.compile_fail(
        "tests/compile_fail/places/a_reachable_place_handed_where_the_writer_takes_one_of_the_layout.rs",
    );
}

// Fails if `SharedFile` gains a public field or a public constructor: the case builds the shared
// file by hand and compiles.
#[test]
fn a_shared_file_built_outside_the_regen_does_not_compile() {
    let t = trybuild::TestCases::new();
    t.pass("tests/compile_pass/places/the_layout_and_the_regen_give_the_writer_its_places.rs");
    t.compile_fail("tests/compile_fail/places/a_shared_file_built_outside_the_regen.rs");
}

#[test]
fn what_changes_alone_takes_is_built_only_by_the_read_of_its_committed_source() {
    let t = trybuild::TestCases::new();
    t.pass("tests/compile_pass/committed/each_is_taken_from_its_read.rs");
    t.compile_fail("tests/compile_fail/committed/*.rs");
}
