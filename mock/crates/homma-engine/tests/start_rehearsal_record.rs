//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What `homma start rehearse` reads of the record's steps: the third area, each step with its
//! outcome, the time it began, its seconds and its check's seconds, and the check rows of the sixth,
//! which a step not run has none of to run again. Every rehearsal here runs over a fixture committed
//! in a temporary directory, with a home of its own.

#![cfg(target_os = "linux")]

mod support;

use std::path::Path;

use support::seats::text;
use support::start::{TABLE, run, said};
use support::steps::{check_row, step, wait, with_steps};

/// A start of the fixture at `root`, and the wait for its steps, which must end with `code`.
fn started(root: &Path, code: i32) {
    let out = run(root, &[], "{\"source\":\"startup\"}", &[(
        "FIXTURE_REGION",
        "north",
    )]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let waited = wait(root);
    assert_eq!(waited.status.code(), Some(code), "{}", said(&waited));
}

/// `homma start rehearse` in the fixture's region.
fn rehearse(root: &Path) -> std::process::Output {
    run(root, &["rehearse"], "", &[("FIXTURE_REGION", "north")])
}

/// The lines `ran` under `root` holds, each written by a program that ran.
fn ran(root: &Path) -> Vec<String> {
    std::fs::read_to_string(root.join("ran"))
        .map(|t| t.lines().map(str::to_string).collect())
        .unwrap_or_default()
}

// Mutation: the check rows of the sixth area chosen from every step the record holds that has begun,
// a step not run among them, which runs the check of `n` and leaves its mark in `ran`.
#[test]
fn not_run_left_alone_a_rehearsal_runs_no_check_of_a_step_not_run() {
    let d = with_steps(
        TABLE,
        &[
            step("f", &["false"], ""),
            check_row("n", &["sh", "-c", "echo n >> ran"], "after = [\"f\"]"),
        ],
        &[],
    );
    started(d.path(), 1);
    assert_eq!(
        ran(d.path()),
        Vec::<String>::new(),
        "the start ran no check of `n`"
    );
    let out = rehearse(d.path());
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert_eq!(
        ran(d.path()),
        Vec::<String>::new(),
        "no check of `n` was run"
    );
    let shown = text(&out);
    let of_n: Vec<&str> = shown.lines().filter(|l| l.contains("`n`")).collect();
    assert_eq!(of_n.len(), 1, "named once: {shown}");
    assert!(of_n[0].starts_with("the step `n` was not run"), "{shown}");
}
