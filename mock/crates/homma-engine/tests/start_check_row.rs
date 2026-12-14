//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A check row: a step with a `check` and no `run`, whose check runs once and whose exit 0 passes
//! it current and any other exit, or a first item not found, fails it with nothing run after.

#![cfg(target_os = "linux")]

mod support;

use support::start::{at, record, said};
use support::steps::{check_row, held, marks, outcome, ran, wait, with_own};

/// The check row `id` whose check is `body` handed to `sh -c`.
fn row(id: &str, body: &str, fields: &str) -> (String, String) {
    check_row(id, &["sh", "-c", body], fields)
}

/// Whether the record holds the step `id` as current.
fn is_current(root: &std::path::Path, id: &str) -> bool {
    record(root)
        .and_then(|r| r.get("steps").and_then(|s| s.as_array().cloned()))
        .and_then(|steps| {
            steps
                .into_iter()
                .find(|s| s.get("id").and_then(|i| i.as_str()) == Some(id))
        })
        .and_then(|s| s.get("current").and_then(toml::Value::as_bool))
        .unwrap_or(false)
}

/// A start of the source `startup` and the wait for its steps, which end with `code`.
fn started(root: &std::path::Path, code: i32) {
    let start = at(root, "startup");
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    let waited = wait(root);
    assert_eq!(waited.status.code(), Some(code), "{}", said(&waited));
}

#[test]
fn a_check_row_whose_check_exits_0_passes_current_and_its_check_runs_once() {
    // Mutation: a check row run as a step with a check runs the check again after a run it has
    // not, which leaves two lines in `checks`; one not recorded current leaves `current` unset;
    // one read as a step with no program fails at the load.
    let d = with_own(&[row("a", "echo c >> checks; true", "")]);
    started(d.path(), 0);
    let checks = std::fs::read_to_string(d.path().join("checks")).unwrap();
    assert_eq!(checks.lines().count(), 1, "the check ran once: {checks:?}");
    assert_eq!(outcome(d.path(), "a").unwrap().0, "passed");
    assert!(is_current(d.path(), "a"), "recorded current");
    let held = held(d.path());
    assert_eq!(held.status.code(), Some(0), "{}", said(&held));
}

#[test]
fn a_check_row_whose_check_exits_otherwise_fails_with_its_last_lines_and_nothing_runs_after() {
    // Mutation: a check row that makes a run it has none of, or checks again after, leaves two
    // lines in `checks`; one that keeps no lines fails the assertion on what is kept; one that
    // passes a check that exits 1 fails the state; a step after it that waits on it and runs
    // anyway leaves a line in `ran`.
    let d = with_own(&[
        row("a", "echo c >> checks; echo one; echo two; exit 1", ""),
        marks("b", "after = [\"a\"]"),
    ]);
    started(d.path(), 1);
    let checks = std::fs::read_to_string(d.path().join("checks")).unwrap();
    assert_eq!(checks.lines().count(), 1, "nothing ran after: {checks:?}");
    let (state, kept) = outcome(d.path(), "a").unwrap();
    assert_eq!(state, "failed");
    assert!(
        kept.iter().any(|l| l == "one") && kept.iter().any(|l| l == "two"),
        "the check's last lines are kept: {kept:?}"
    );
    assert!(!is_current(d.path(), "a"));
    assert!(ran(d.path()).is_empty(), "the step after it was not run");
    assert_eq!(outcome(d.path(), "b").unwrap().0, "not-run");
    // `held` names the row by its id, as it names a step that failed.
    let held = held(d.path());
    assert!(said(&held).contains("`a`"), "{}", said(&held));
}

#[test]
fn a_check_row_whose_first_item_is_not_found_fails_it() {
    // Mutation: a program not found read as an exit 0 passes the row.
    let d = with_own(&[check_row("a", &["no-such-program-of-the-fixture"], "")]);
    started(d.path(), 1);
    let (state, kept) = outcome(d.path(), "a").unwrap();
    assert_eq!(state, "failed");
    assert!(
        kept.iter().any(|l| l.contains("could not be run")),
        "{kept:?}"
    );
    let held = held(d.path());
    assert!(said(&held).contains("`a`"), "{}", said(&held));
}

#[test]
fn a_check_row_is_ordered_by_after_and_run_as_a_step_is() {
    // Mutation: a check row run before the step it waits on finds no `ran` and fails; one that
    // ignores `after` runs in the order of the ids, `a` before `z`.
    let d = with_own(&[marks("z", ""), row("a", "[ -e ran ]", "after = [\"z\"]")]);
    started(d.path(), 0);
    assert_eq!(ran(d.path()), ["z"]);
    assert_eq!(outcome(d.path(), "a").unwrap().0, "passed");
    assert_eq!(outcome(d.path(), "z").unwrap().0, "passed");
}
