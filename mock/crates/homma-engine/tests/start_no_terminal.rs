//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A run of steps has no terminal: a start run at a terminal, which is the controlling terminal of
//! the start's session, has its steps run in a session of their own, so a program that opens the
//! terminal to ask fails at once and the run goes on.

#![cfg(target_os = "linux")]

mod support;

use std::time::{Duration, Instant};

use support::steps::{marks, outcome, ran, step, wait, with_own};
use support::terminal::begin_controlled;

#[test]
fn a_step_whose_program_reads_the_terminal_fails_at_once_and_the_run_goes_on() {
    // Mutation: a process of the steps that stays in the start's session lets the program open the
    // terminal, where in a group of its own it is stopped at its read and kept there until its
    // limit: the step then fails with the line naming the limit, which the assertions refuse.
    let d = with_own(&[step("a", &["cat", "/dev/tty"], "limit = 20"), marks("b", "after = []")]);
    let began = Instant::now();
    let started = begin_controlled(d.path(), &[], &[]).end();
    assert_eq!(started.code, Some(0), "{}", started.said);
    let waited = wait(d.path());
    assert_eq!(
        waited.status.code(),
        Some(1),
        "{}",
        support::start::said(&waited)
    );
    let (state, kept) = outcome(d.path(), "a").unwrap();
    assert_eq!(state, "failed");
    assert!(
        !kept.iter().any(|l| l.contains("limit")),
        "it failed at once, not at its limit: {kept:?}"
    );
    assert!(
        began.elapsed() < Duration::from_secs(20),
        "{:?}",
        began.elapsed()
    );
    assert_eq!(
        ran(d.path()),
        ["b"],
        "the step that does not wait on it ran"
    );
}
