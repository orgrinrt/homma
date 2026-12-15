//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A start that binds while a step of the run before it runs: that step's outcome is not written
//! into the record the bind began afresh, which holds it pending and runs it again.

mod support;

use support::runs::passed;
use support::start::{at, said};
use support::steps::{outcome, ran, step, wait, with_own, within};

#[test]
fn a_step_taken_under_the_run_before_a_bind_leaves_no_outcome_in_the_new_record() {
    // The step fails the first time, once `go` is there, and passes every time after. Mutation: a
    // process that writes the outcome whatever the run count writes the first run's failure into
    // the new record, and `wait` exits 1.
    let d = with_own(&[step(
        "a",
        &[
            "sh",
            "-c",
            "if [ -e once ]; then echo again >> ran; exit 0; fi; touch once; echo first >> ran; \
             until [ -e go ] || [ ! -e .git/HEAD ]; do sleep 0.02; done; exit 1",
        ],
        "",
    )]);
    let root = d.path();
    passed(&at(root, "startup"));
    assert!(
        within(30, || ran(root) == ["first"]),
        "the first run of `a` began: {:?}",
        ran(root)
    );
    passed(&at(root, "startup"));
    std::fs::write(root.join("go"), "").unwrap();
    let waited = wait(root);
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert_eq!(ran(root), ["first", "again"], "the step ran again");
    assert_eq!(outcome(root, "a").map(|o| o.0).as_deref(), Some("passed"));
}
