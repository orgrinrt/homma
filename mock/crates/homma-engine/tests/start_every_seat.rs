//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A start that binds a seat lacking a step marked `every_seat`: the bind's check of the seat
//! refuses it, naming the seat and the step, and no step runs.

mod support;

use support::seats::text;
use support::start::{at, said};
use support::steps::{marks, ran, step, wait, with_own, with_steps};

/// The step every seat runs.
fn marked() -> (String, String) {
    step(
        "trust",
        &["sh", "-c", "echo trust >> ran"],
        "every_seat = true",
    )
}

#[test]
fn a_start_that_binds_a_seat_lacking_a_step_marked_every_seat_is_refused_naming_both() {
    // Mutation: a check of the seat that does not hold it to the flag lets the bind compose it, and
    // the start exits 0 and runs `a`.
    let d = with_steps(support::start::TABLE, &[marks("a", "")], &[marked()]);
    let out = at(d.path(), "startup");
    // A bind that does not take the seat is a refusal at the bind, which exits 1.
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    let printed = text(&out);
    assert!(
        printed
            .lines()
            .any(|l| l.contains("`trust`") && l.contains("builder")),
        "{printed}"
    );
    let _ = wait(d.path());
    assert!(ran(d.path()).is_empty(), "no step ran: {:?}", ran(d.path()));
    // The control: the seat that runs the step binds and runs both.
    let d = with_own(&[marked(), marks("a", "")]);
    let out = at(d.path(), "startup");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    let mut both = ran(d.path());
    both.sort();
    assert_eq!(both, ["a", "trust"]);
}
