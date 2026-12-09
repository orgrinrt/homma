//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start plan`: the order a seat's start runs, written nothing, and the record of a start
//! naming its steps in that order.

mod support;

use support::seats::text;
use support::start::{TABLE, at, said};
use support::steps::{marks, named, plan, planned, step, wait, with_own, with_steps};

/// `b`, `c`, and `a` after `c`: the plan is `b`, `c`, `a`.
fn rows() -> Vec<(String, String)> {
    vec![marks("a", "after = [\"c\"]"), marks("b", ""), marks("c", "")]
}

#[test]
fn a_plan_with_a_seat_s_name_prints_its_steps_one_id_a_line_in_the_plan_s_order() {
    let d = with_own(&rows());
    let out = plan(d.path(), Some("builder_seat"));
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(planned(&out), ["b", "c", "a"]);
}

#[test]
fn a_plan_with_a_role_s_name_plans_the_seat_the_role_gives() {
    let d = with_own(&rows());
    assert_eq!(planned(&plan(d.path(), Some("builder"))), ["b", "c", "a"]);
}

#[test]
fn a_plan_with_no_name_plans_the_bound_seat() {
    let d = with_steps(TABLE, &rows(), &[marks("r", "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(planned(&plan(d.path(), None)), ["b", "c", "a"]);
    // The control: the other seat's plan is its own.
    assert_eq!(planned(&plan(d.path(), Some("reviewer"))), ["r"]);
}

#[test]
fn a_plan_with_no_name_and_no_binding_says_so_in_one_line() {
    let d = with_own(&rows());
    let out = plan(d.path(), None);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert_eq!(text(&out).lines().count(), 1, "{}", said(&out));
    assert!(
        planned(&out)[0].contains("no seat is bound"),
        "{}",
        said(&out)
    );
}

#[test]
fn a_plan_of_a_name_no_row_answers_is_refused_naming_it() {
    let d = with_own(&rows());
    let out = plan(d.path(), Some("nobody_at_all"));
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert!(text(&out).contains("nobody_at_all"), "{}", said(&out));
}

#[test]
fn a_plan_writes_nothing() {
    let d = with_own(&rows());
    let out = plan(d.path(), Some("builder_seat"));
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(
        !d.path().join(".git/homma").exists(),
        "no record of any kind is written"
    );
    assert!(!d.path().join("ran").exists(), "no step ran");
}

#[test]
fn the_plan_is_one_order_for_every_order_of_the_rows() {
    let reversed: Vec<(String, String)> = rows().into_iter().rev().collect();
    let d = with_own(&reversed);
    assert_eq!(planned(&plan(d.path(), Some("builder_seat"))), [
        "b", "c", "a"
    ]);
}

#[test]
fn the_record_of_a_start_names_its_steps_in_the_plan_s_order() {
    let d = with_own(&rows());
    let out = at(d.path(), "startup");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    let planned = planned(&plan(d.path(), None));
    assert_eq!(named(d.path()), planned);
    assert_eq!(planned, ["b", "c", "a"]);
}

#[test]
fn a_step_marked_prompt_lies_after_the_steps_that_wait_on_nothing_in_plan_and_record() {
    let own = vec![
        step("a", &["true"], "prompt = true"),
        step("b", &["true"], "after = [\"a\"]"),
        step("c", &["true"], ""),
        step("d", &["true"], ""),
    ];
    let d = with_own(&own);
    assert_eq!(planned(&plan(d.path(), Some("builder_seat"))), [
        "c", "d", "a", "b"
    ]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(named(d.path()), ["c", "d", "a", "b"]);
}
