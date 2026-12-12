//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A step's `limit`: given whole to each program of the step, its check and its run, and past it
//! the program's group is ended with every process it started and the step fails naming the limit.

#![cfg(target_os = "linux")]

mod support;

use std::time::{Duration, Instant};

use support::left::{Reaper, alive, left, noted};
use support::start::{at, said};
use support::steps::{outcome, ran, step, wait, with_own};

/// A program that writes a line, starts two more that run for five minutes, writing their numbers
/// and start times into `leftover`, and runs on itself.
fn hangs() -> String {
    let note = noted("$!", "leftover");
    format!("echo begun; sleep 300 & {note} sleep 300 & {note} sleep 300")
}

/// Every process the program left is ended, and a line of the step names the limit.
fn ended_and_named(root: &std::path::Path, id: &str) {
    let left = left(root, "leftover");
    assert_eq!(left.len(), 2, "{left:?}");
    for process in &left {
        assert!(
            !alive(process),
            "the process {} was ended with the step's group",
            process.pid
        );
    }
    let (state, kept) = outcome(root, id).unwrap();
    assert_eq!(state, "failed");
    assert!(
        kept.iter().any(|l| l.contains("begun")),
        "what the program wrote is kept: {kept:?}"
    );
    assert!(
        kept.iter()
            .any(|l| l.contains(&format!("`{id}`")) && l.contains("`limit` of 1 s")),
        "a line names the step and its limit: {kept:?}"
    );
}

#[test]
fn a_run_past_its_limit_is_ended_with_every_program_it_started_and_the_step_fails_naming_it() {
    // Mutation: a run given no limit waits the whole five minutes, which the bound below fails;
    // one ended without its group leaves the two `sleep` processes alive.
    let d = with_own(&[step("a", &["sh", "-c", &hangs()], "limit = 1")]);
    let _reap = Reaper(d.path(), "leftover");
    let start = at(d.path(), "startup");
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    let began = Instant::now();
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(1), "{}", said(&waited));
    assert!(
        began.elapsed() < Duration::from_secs(60),
        "ended at its limit"
    );
    ended_and_named(d.path(), "a");
}

#[test]
fn a_check_past_its_limit_is_ended_with_every_program_it_started_and_the_step_fails_naming_it() {
    // Mutation: a check given no limit waits the whole five minutes; a check ended and read as an
    // exit that is not 0 makes the run, which leaves a line in `ran`.
    let d = with_own(&[step(
        "a",
        &["sh", "-c", "echo run-a >> ran"],
        &format!("limit = 1\ncheck = [\"sh\", \"-c\", {:?}]", hangs()),
    )]);
    let _reap = Reaper(d.path(), "leftover");
    let start = at(d.path(), "startup");
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    let began = Instant::now();
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(1), "{}", said(&waited));
    assert!(
        began.elapsed() < Duration::from_secs(60),
        "ended at its limit"
    );
    ended_and_named(d.path(), "a");
    assert!(
        ran(d.path()).is_empty(),
        "a check past its limit makes no run"
    );
}

#[test]
fn a_step_under_its_limit_passes_and_the_limit_is_given_whole_to_each_program() {
    // Mutation: a limit shared by the programs of a step, three seconds over a check, a run and a
    // check of two seconds each, ends the run or the second check.
    let d = with_own(&[step(
        "a",
        &["sh", "-c", "sleep 2; echo run-a >> ran; touch thing"],
        "limit = 3\ncheck = [\"sh\", \"-c\", \"sleep 2; [ -e thing ]\"]",
    )]);
    let start = at(d.path(), "startup");
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert_eq!(outcome(d.path(), "a").unwrap().0, "passed");
    assert_eq!(ran(d.path()), ["run-a"]);
}
