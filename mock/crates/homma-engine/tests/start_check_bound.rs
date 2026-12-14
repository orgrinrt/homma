//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The bound of a check: the step's `limit` where it has one and `[start] check_seconds` where not,
//! past which the check's group is ended and the step fails, its line naming what bound it. A run
//! with no `limit` keeps none.

#![cfg(target_os = "linux")]

mod support;

use std::path::Path;
use std::time::{Duration, Instant};

use support::left::{Reaper, alive, left, noted};
use support::start::{TABLE, at, said};
use support::steps::{outcome, ran, step, wait, with_steps};

/// A program that writes a line, starts two more that run for five minutes, writing their numbers
/// and start times into `leftover`, and runs on itself.
fn hangs() -> String {
    let note = noted("$!", "leftover");
    format!("echo begun; sleep 300 & {note} sleep 300 & {note} sleep 300")
}

/// The table of the tests with `[start] check_seconds` of one second.
fn bounded() -> String {
    format!("{TABLE}check_seconds = 1\n")
}

/// The fixture over the table `table` with the one step `row`.
fn with(table: &str, row: (String, String)) -> tempfile::TempDir {
    with_steps(table, &[row], &[])
}

/// A start and the wait for it, which ends with `code` and well before the five minutes of the
/// program that hangs.
fn started(root: &Path, code: i32) {
    let start = at(root, "startup");
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    let began = Instant::now();
    let waited = wait(root);
    assert_eq!(waited.status.code(), Some(code), "{}", said(&waited));
    assert!(
        began.elapsed() < Duration::from_secs(60),
        "ended at its bound"
    );
}

/// Every process the program left is ended.
fn all_ended(root: &Path) {
    let left = left(root, "leftover");
    assert_eq!(left.len(), 2, "{left:?}");
    for process in &left {
        assert!(
            !alive(process),
            "the process {} was ended with the check's group",
            process.pid
        );
    }
}

#[test]
fn check_bound_ends_a_check_with_no_limit_with_its_group_and_fails_naming_the_key() {
    // Mutation: a check given no bound waits the whole five minutes, which the bound in `started`
    // fails; one ended without its group leaves the two `sleep` processes alive; a line that
    // names the `limit` of a step that has none, or no key, fails the assertion on the line.
    let d = with(
        &bounded(),
        step(
            "a",
            &["sh", "-c", "echo run-a >> ran"],
            &format!("check = [\"sh\", \"-c\", {:?}]", hangs()),
        ),
    );
    let _reap = Reaper(d.path(), "leftover");
    started(d.path(), 1);
    all_ended(d.path());
    let (state, kept) = outcome(d.path(), "a").unwrap();
    assert_eq!(state, "failed");
    assert!(
        kept.iter().any(|l| l.contains("begun")),
        "what the check wrote is kept: {kept:?}"
    );
    assert!(
        kept.iter()
            .any(|l| l.contains("`a`") && l.contains("`[start] check_seconds`")),
        "a line names the step and the key: {kept:?}"
    );
    assert!(
        !kept.iter().any(|l| l.contains("`limit`")),
        "the step has no limit to name: {kept:?}"
    );
    assert!(
        ran(d.path()).is_empty(),
        "a check past its bound makes no run"
    );
}

#[test]
fn check_bound_ends_the_one_check_of_a_step_with_no_run_and_the_step_fails() {
    // Mutation: a check row whose check is given no bound waits the whole five minutes.
    let d = with(
        &bounded(),
        support::steps::check_row("a", &["sh", "-c", &hangs()], ""),
    );
    let _reap = Reaper(d.path(), "leftover");
    started(d.path(), 1);
    all_ended(d.path());
    let (state, kept) = outcome(d.path(), "a").unwrap();
    assert_eq!(state, "failed");
    assert!(
        kept.iter().any(|l| l.contains("`[start] check_seconds`")),
        "{kept:?}"
    );
}

#[test]
fn check_bound_ends_the_check_after_the_run_as_it_ends_the_check_before_it() {
    // Mutation: a second check given no bound waits the whole five minutes; one that is not read
    // as failing the step passes it.
    let after_run = format!("if [ -e thing ]; then {}; else exit 1; fi", hangs());
    let d = with(
        &bounded(),
        step(
            "a",
            &["sh", "-c", "echo run-a >> ran; touch thing"],
            &format!("check = [\"sh\", \"-c\", {after_run:?}]"),
        ),
    );
    let _reap = Reaper(d.path(), "leftover");
    started(d.path(), 1);
    all_ended(d.path());
    assert_eq!(ran(d.path()), ["run-a"], "the run was made once");
    let (state, kept) = outcome(d.path(), "a").unwrap();
    assert_eq!(state, "failed");
    assert!(
        kept.iter().any(|l| l.contains("`[start] check_seconds`")),
        "{kept:?}"
    );
}

#[test]
fn check_bound_is_the_limit_where_the_row_gives_one_and_the_line_names_the_limit() {
    // Mutation: a check bounded by the key where the row gives a limit ends at one second, which
    // fails the first control; one bounded by the key and not the limit names the key.
    let slow = step(
        "a",
        &["sh", "-c", "echo run-a >> ran"],
        "limit = 4\ncheck = [\"sh\", \"-c\", \"sleep 2\"]",
    );
    let d = with(&bounded(), slow);
    started(d.path(), 0);
    // The check outlasted the key and was not ended: it ran to its exit 0 and passed current.
    assert_eq!(outcome(d.path(), "a").unwrap().0, "passed");
    assert!(ran(d.path()).is_empty());
    // A check that hangs under a limit of one second is ended at it, and the line names the limit
    // and not the key.
    let hung = with(
        &bounded(),
        step(
            "a",
            &["sh", "-c", "echo run-a >> ran"],
            &format!("limit = 1\ncheck = [\"sh\", \"-c\", {:?}]", hangs()),
        ),
    );
    let _reap = Reaper(hung.path(), "leftover");
    started(hung.path(), 1);
    let (_, kept) = outcome(hung.path(), "a").unwrap();
    assert!(
        kept.iter().any(|l| l.contains("`limit` of 1 s")),
        "{kept:?}"
    );
    assert!(
        !kept.iter().any(|l| l.contains("`[start] check_seconds`")),
        "{kept:?}"
    );
}

#[test]
fn check_bound_keeps_no_limit_on_a_run_with_none() {
    // Mutation: a run bounded by the key ends at one second and fails, and leaves no `thing`.
    let d = with(
        &bounded(),
        step(
            "a",
            &["sh", "-c", "sleep 2; echo run-a >> ran; touch thing"],
            "check = [\"sh\", \"-c\", \"[ -e thing ]\"]",
        ),
    );
    started(d.path(), 0);
    assert_eq!(ran(d.path()), ["run-a"]);
    assert_eq!(outcome(d.path(), "a").unwrap().0, "passed");
}
