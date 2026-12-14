//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A step's `miss`: a failed step of `report` is recorded reported and counts as passed, `held`
//! passes, `wait` says its line and exits 0, the steps after it run; a step of `stop`, or with no
//! `miss`, holds; a run of a `report` step that exits 2 still stops the start.

#![cfg(target_os = "linux")]

mod support;

use support::start::{at, said};
use support::steps::{check_row, held, marks, outcome, ran, step, wait, with_own};

/// A step that writes `why` and exits 1, with `fields` after its run.
fn fails(id: &str, fields: &str) -> (String, String) {
    step(id, &["sh", "-c", "echo why; exit 1"], fields)
}

/// A start and the wait for its steps, which end with `code`.
fn started(root: &std::path::Path, code: i32) -> String {
    let start = at(root, "startup");
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    let waited = wait(root);
    assert_eq!(waited.status.code(), Some(code), "{}", said(&waited));
    said(&waited)
}

#[test]
fn step_miss_report_records_a_failed_step_reported_and_the_steps_after_it_run() {
    // Mutation: a failed step of `report` recorded failed leaves `wait` at exit 1 and `held`
    // holding; one recorded passed fails the outcome word; one that counts as failed for `after`
    // leaves `b` not run, and no line in `ran`; one that keeps no lines fails the kept line.
    let d = with_own(&[fails("a", "miss = \"report\""), marks("b", "after = [\"a\"]")]);
    let said_wait = started(d.path(), 0);
    let (state, kept) = outcome(d.path(), "a").unwrap();
    assert_eq!(state, "reported");
    assert!(kept.iter().any(|l| l == "why"), "{kept:?}");
    assert_eq!(ran(d.path()), ["b"], "the step after it ran");
    assert_eq!(outcome(d.path(), "b").unwrap().0, "passed");
    // `wait` says the reported step's line.
    assert!(
        said_wait.contains("`a`") && said_wait.contains("`report`") && said_wait.contains("why"),
        "{said_wait}"
    );
    // `held` passes: silent with exit 0.
    let held = held(d.path());
    assert_eq!(held.status.code(), Some(0), "{}", said(&held));
}

#[test]
fn step_miss_stop_and_a_step_with_no_miss_hold_the_calls_where_they_fail() {
    // Mutation: a step with no `miss` read as `report` leaves `wait` at exit 0; `stop` read as
    // `report` the same; a step that fails and does not hold leaves `held` at exit 0.
    for fields in ["miss = \"stop\"", ""] {
        let d = with_own(&[fails("a", fields)]);
        started(d.path(), 1);
        assert_eq!(outcome(d.path(), "a").unwrap().0, "failed", "{fields}");
        let held = held(d.path());
        assert_ne!(held.status.code(), Some(0), "{fields}: {}", said(&held));
        assert!(said(&held).contains("`a`"), "{fields}: {}", said(&held));
    }
}

#[test]
fn step_miss_report_run_that_exits_2_stops_the_start_whatever_the_row_says() {
    // Mutation: a run of a `report` step that exits 2 read as a failure to report leaves the start
    // not stopped, `wait` at exit 0, and `b` run.
    let d = with_own(&[
        step("a", &["sh", "-c", "echo halt; exit 2"], "miss = \"report\""),
        marks("b", "after = [\"a\"]"),
    ]);
    started(d.path(), 2);
    assert_eq!(outcome(d.path(), "a").unwrap().0, "stopped");
    assert!(ran(d.path()).is_empty(), "no step after it ran");
    let held = held(d.path());
    assert_ne!(held.status.code(), Some(0), "{}", said(&held));
}

#[test]
fn step_miss_report_check_row_whose_check_exits_2_is_reported_and_does_not_stop() {
    // Mutation: a check's exit 2 read as a stop of the start, as a run's is, leaves `wait` at
    // exit 2 and the step stopped.
    let d = with_own(&[
        check_row("a", &["sh", "-c", "echo odd; exit 2"], "miss = \"report\""),
        marks("b", "after = [\"a\"]"),
    ]);
    started(d.path(), 0);
    assert_eq!(outcome(d.path(), "a").unwrap().0, "reported");
    assert_eq!(ran(d.path()), ["b"]);
}
