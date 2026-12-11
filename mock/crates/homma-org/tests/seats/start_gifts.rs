//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a seat's classes give of a start: steps, repositories read and pushed, and prompt fields,
//! each added up as a set with no denying side.

use homma_org::seats::{Access, ComposedSeat, SeatOf};

use super::start_check::{checked, class, repo, seat, step};

fn one<'s>(seats: &'s [ComposedSeat], id: &str) -> &'s ComposedSeat {
    seats
        .iter()
        .find(|s| s.of() == &SeatOf::Seat(id.to_string()))
        .unwrap_or_else(|| panic!("the seat `{id}` is composed"))
}

/// Rows of three classes giving overlapping gifts, the seat `s` holding them in the order `order`.
fn rows(order: &[&str]) -> String {
    [
        repo("notes", "git@example.invalid:glade/notes.git", ""),
        repo("tools", "git@example.invalid:glade/tools.git", ""),
        step("a", ""),
        step("b", ""),
        step("c", ""),
        class(
            "one",
            "steps = [\"a\", \"b\"]\nreads = [\"notes\"]\nprompt_fields = [\"task\"]",
        ),
        class(
            "two",
            "steps = [\"b\", \"c\"]\npushes = [\"tools\"]\nprompt_fields = [\"branch\", \"task\"]",
        ),
        class("three", "reads = [\"tools\"]"),
        seat("s", order),
    ]
    .concat()
}

#[test]
fn a_seat_s_start_gifts_are_the_union_of_its_classes_for_every_order() {
    let mut seen = Vec::new();
    for order in [["one", "two", "three"], ["three", "two", "one"], ["two", "one", "three"]] {
        let seats = checked(&rows(&order), None).unwrap();
        let s = one(&seats, "s");
        let plan: Vec<&str> = s.plan().iter().map(|p| p.id.as_str()).collect();
        assert_eq!(plan, ["a", "b", "c"], "{order:?}");
        assert_eq!(s.prompt_fields(), ["branch", "task"], "{order:?}");
        let needs: Vec<(String, Access)> = s.needs().into_iter().collect();
        assert_eq!(needs, [
            ("notes".to_string(), Access::Read),
            ("tools".to_string(), Access::Push),
        ]);
        seen.push(serde_json::to_string(s).unwrap());
    }
    assert!(seen.iter().all(|s| *s == seen[0]), "{seen:?}");
}

#[test]
fn a_step_given_by_two_classes_names_both_givers() {
    let seats = checked(&rows(&["one", "two"]), None).unwrap();
    let b = one(&seats, "s")
        .plan()
        .iter()
        .find(|p| p.id == "b")
        .unwrap();
    assert_eq!(b.given_by, ["one", "two"]);
}

#[test]
fn a_repository_one_class_reads_and_another_pushes_to_is_pushed() {
    // `three` reads `tools`, `two` pushes to it, whatever the order of the classes.
    for order in [["two", "three", "one"], ["three", "two", "one"]] {
        let seats = checked(&rows(&order), None).unwrap();
        assert_eq!(one(&seats, "s").needs()["tools"], Access::Push, "{order:?}");
    }
    // The control: with the pushing class left out, the same repository is read.
    let seats = checked(&rows(&["one", "three"]), None).unwrap();
    assert_eq!(one(&seats, "s").needs()["tools"], Access::Read);
}

#[test]
fn a_seat_whose_classes_give_nothing_of_a_start_holds_none_of_it_and_the_record_says_so() {
    let rows = [class("plain", ""), seat("s", &["plain"])].concat();
    let seats = checked(&rows, None).unwrap();
    let s = one(&seats, "s");
    assert!(s.plan().is_empty() && s.prompt_fields().is_empty() && s.needs().is_empty());
    // The record of such a seat names each of the start's keys, empty, so that a record lacking one
    // is told from it: the read of the record refuses a record that lacks a key.
    let text = serde_json::to_string(s).unwrap();
    for key in ["plan", "prompt_fields", "reads", "pushes", "repository_rows"] {
        assert!(text.contains(&format!("\"{key}\":[]")), "`{key}` in {text}");
    }
}
