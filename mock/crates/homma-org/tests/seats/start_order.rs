//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The order of a seat's steps: two parts, the least id first within each.

use homma_org::seats::{ComposedSeat, PlannedStep, SeatOf};

use super::start_check::{checked, class, repo, seat, step};

/// The ids of the plan of the seat `of`, in order.
fn plan_of(seats: &[ComposedSeat], of: &str) -> Vec<String> {
    seats
        .iter()
        .find(|s| s.of() == &SeatOf::Seat(of.to_string()))
        .unwrap_or_else(|| panic!("the seat `{of}` is composed"))
        .plan()
        .iter()
        .map(|p| p.id.clone())
        .collect()
}

/// The whole plan of the seat `of`.
fn whole_plan(seats: &[ComposedSeat], of: &str) -> Vec<PlannedStep> {
    seats
        .iter()
        .find(|s| s.of() == &SeatOf::Seat(of.to_string()))
        .unwrap()
        .plan()
        .to_vec()
}

/// Whether each step of the plan of `of` waits on the prompt, in the plan's order.
fn waits(seats: &[ComposedSeat], of: &str) -> Vec<(String, bool)> {
    seats
        .iter()
        .find(|s| s.of() == &SeatOf::Seat(of.to_string()))
        .unwrap()
        .plan()
        .iter()
        .map(|p| (p.id.clone(), p.waits_on_prompt))
        .collect()
}

#[test]
fn b_c_and_a_after_c_plan_b_c_a() {
    let rows = [
        step("a", "after = [\"c\"]"),
        step("b", ""),
        step("c", ""),
        class("k", "steps = [\"a\", \"b\", \"c\"]"),
        seat("s", &["k"]),
    ]
    .concat();
    let seats = checked(&rows, None).unwrap();
    assert_eq!(plan_of(&seats, "s"), ["b", "c", "a"]);
}

#[test]
fn ids_are_compared_as_bytes() {
    let rows = [
        step("ab", ""),
        step("a_x", ""),
        step("a1", ""),
        step("a", ""),
        class("k", "steps = [\"ab\", \"a_x\", \"a1\", \"a\"]"),
        seat("s", &["k"]),
    ]
    .concat();
    // After the shared `a`, `1` is 0x31, `_` is 0x5f and `b` is 0x62.
    assert_eq!(plan_of(&checked(&rows, None).unwrap(), "s"), [
        "a", "a1", "a_x", "ab"
    ]);
}

#[test]
fn the_plan_is_one_order_for_every_order_of_classes_and_rows() {
    let steps = [
        step("e", "after = [\"b\"]"),
        step("b", ""),
        step("d", "after = [\"b\", \"c\"]"),
        step("c", ""),
        step("a", "after = [\"d\"]"),
    ];
    let classes = |order: &[&str]| -> Vec<String> {
        order
            .iter()
            .map(|c| {
                match *c {
                    "one" => class("one", "steps = [\"e\", \"b\"]"),
                    "two" => class("two", "steps = [\"d\", \"c\", \"b\"]"),
                    _ => class("three", "steps = [\"a\"]"),
                }
            })
            .collect()
    };
    // Every order of the step rows (120) with the class rows and the seat's own list of classes as
    // they are first written, then every order of the class rows (6) with every order of the
    // seat's list (6) over the step rows as first written. The full product, 4320 compositions,
    // takes over a minute, and the three orders are read apart: the step rows and the class rows
    // are rows of kinds the load keys by id, and the seat's list is the one list among them, so
    // what one order can change in the plan it changes without the others, which is what the 156
    // compositions cover.
    let rows_orders = permutations(&[0, 1, 2, 3, 4]);
    let class_orders = permutations(&["one", "two", "three"]);
    let written = [0, 1, 2, 3, 4];
    let first_classes = ["one", "two", "three"];
    let mut cases: Vec<(Vec<usize>, Vec<&str>, Vec<&str>)> = Vec::new();
    for rows_order in &rows_orders {
        cases.push((
            rows_order.clone(),
            first_classes.to_vec(),
            first_classes.to_vec(),
        ));
    }
    for class_order in &class_orders {
        for listed in &class_orders {
            cases.push((written.to_vec(), class_order.clone(), listed.clone()));
        }
    }
    assert_eq!(cases.len(), 156);
    let mut first: Option<Vec<PlannedStep>> = None;
    for (rows_order, class_order, listed) in &cases {
        let mut text: String = rows_order.iter().map(|i| steps[*i].clone()).collect();
        text.push_str(&classes(class_order).concat());
        text.push_str(&seat("s", listed));
        let seats = checked(&text, None).unwrap();
        let which = format!(
            "step rows {rows_order:?}, class rows {class_order:?}, seat's classes {listed:?}"
        );
        assert_eq!(plan_of(&seats, "s"), ["b", "c", "d", "a", "e"], "{which}");
        // The whole plan is one: each step's program, its edges, its part and the classes that
        // give it, not its ids alone.
        let whole = whole_plan(&seats, "s");
        assert_eq!(
            &whole,
            first.get_or_insert_with(|| whole.clone()),
            "{which}"
        );
    }
}

/// Every order of `items`.
fn permutations<T: Clone>(items: &[T]) -> Vec<Vec<T>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    let mut all = Vec::new();
    for at in 0 .. items.len() {
        let mut rest = items.to_vec();
        let first = rest.remove(at);
        for mut order in permutations(&rest) {
            order.insert(0, first.clone());
            all.push(order);
        }
    }
    all
}

#[test]
fn every_order_is_enumerated_once() {
    let all = permutations(&[1, 2, 3, 4]);
    assert_eq!(all.len(), 24);
    let mut seen = all.clone();
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 24, "no order is made twice");
}

#[test]
fn the_prompt_marks_one_boundary_c_d_a_b() {
    let rows = [
        step("a", "prompt = true"),
        step("b", "after = [\"a\"]"),
        step("c", ""),
        step("d", ""),
        class("k", "steps = [\"a\", \"b\", \"c\", \"d\"]"),
        seat("s", &["k"]),
    ]
    .concat();
    let seats = checked(&rows, None).unwrap();
    assert_eq!(plan_of(&seats, "s"), ["c", "d", "a", "b"]);
    assert_eq!(waits(&seats, "s"), [
        ("c".to_string(), false),
        ("d".to_string(), false),
        ("a".to_string(), true),
        ("b".to_string(), true),
    ]);
}

#[test]
fn a_step_after_a_step_that_waits_waits_through_another() {
    let rows = [
        step("a", "prompt = true"),
        step("b", "after = [\"a\"]"),
        step("c", "after = [\"b\"]"),
        step("d", ""),
        class("k", "steps = [\"a\", \"b\", \"c\", \"d\"]"),
        seat("s", &["k"]),
    ]
    .concat();
    let seats = checked(&rows, None).unwrap();
    assert_eq!(plan_of(&seats, "s"), ["d", "a", "b", "c"]);
}

#[test]
fn a_step_that_waits_may_wait_after_one_of_the_first_part() {
    let rows = [
        step("z", ""),
        step("a", "prompt = true\nafter = [\"z\"]"),
        class("k", "steps = [\"a\", \"z\"]"),
        seat("s", &["k"]),
    ]
    .concat();
    assert_eq!(plan_of(&checked(&rows, None).unwrap(), "s"), ["z", "a"]);
}

/// A seat with a step `g` needing a repository and a step `h` that needs none, with the seat's class
/// giving the prompt fields `fields` and the clone's directory present or not.
fn clone_plan(fields: &str, clone_present: bool) -> Vec<(String, bool)> {
    let rows = [
        repo("notes", "git@example.invalid:glade/notes.git", ""),
        step("g", "repositories = [\"notes\"]"),
        step("h", ""),
        class(
            "k",
            &format!("steps = [\"g\", \"h\"]\nreads = [\"notes\"]\n{fields}"),
        ),
        seat("s", &["k"]),
    ]
    .concat();
    let d = tempfile::tempdir().unwrap();
    super::put(d.path(), "registry/rows.toml", &rows);
    if clone_present {
        std::fs::create_dir_all(d.path().join("notes/.git")).unwrap();
    }
    let loaded =
        homma_org::seats::load(&homma_org::seats::Content::new(d.path(), Vec::new()).sources(None))
            .unwrap();
    let ws =
        homma_api::Workspace::parse("content_repo = \"git@example.invalid:s/c.git\"\n").unwrap();
    let seats = homma_org::seats::check(&loaded, &ws, &[]).unwrap();
    waits(&seats, "s")
}

#[test]
fn a_step_with_repositories_lies_in_the_second_part_in_a_seat_giving_a_prompt_field() {
    let plan = clone_plan("prompt_fields = [\"task\"]", false);
    assert_eq!(plan, [("h".to_string(), false), ("g".to_string(), true)]);
}

#[test]
fn a_step_with_repositories_lies_in_the_first_part_in_a_seat_giving_none() {
    let plan = clone_plan("", false);
    assert_eq!(plan, [("g".to_string(), false), ("h".to_string(), false)]);
}

#[test]
fn a_clone_that_stands_changes_neither_part_nor_order() {
    for fields in ["", "prompt_fields = [\"task\"]"] {
        assert_eq!(
            clone_plan(fields, true),
            clone_plan(fields, false),
            "{fields}"
        );
    }
}

#[test]
fn a_step_after_a_cloning_step_of_a_seat_giving_a_prompt_field_waits_through_it() {
    let rows = [
        repo("notes", "git@example.invalid:glade/notes.git", ""),
        step("g", "repositories = [\"notes\"]"),
        step("n", "after = [\"g\"]"),
        step("h", ""),
        class(
            "k",
            "steps = [\"g\", \"h\", \"n\"]\nreads = [\"notes\"]\nprompt_fields = [\"task\"]",
        ),
        seat("s", &["k"]),
    ]
    .concat();
    let seats = checked(&rows, None).unwrap();
    assert_eq!(plan_of(&seats, "s"), ["h", "g", "n"]);
}
