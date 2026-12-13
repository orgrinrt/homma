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

/// The line of the step `id` among `shown`, the only one that begins with its name.
fn line_of<'a>(shown: &'a str, id: &str) -> &'a str {
    let lines: Vec<&str> = shown
        .lines()
        .filter(|l| l.starts_with(&format!("the step `{id}` ")))
        .collect();
    assert_eq!(lines.len(), 1, "one line of `{id}`: {shown}");
    lines[0]
}

/// The field `key` of the step `id` in the record at `root`.
fn field(root: &Path, id: &str, key: &str) -> Option<toml::Value> {
    support::start::record(root)?
        .get("steps")?
        .as_array()?
        .iter()
        .find(|s| s.get("id").and_then(|i| i.as_str()) == Some(id))?
        .get(key)
        .cloned()
}

// Mutation: the third area naming only the steps that failed, were reported or were not run, which
// leaves no line of `a` or `c`; a line without the time begun, the seconds or the check's seconds;
// a passed step named as a fault, which turns the exit of a passed start to 1.
#[test]
fn third_area_says_each_step_its_outcome_time_begun_seconds_and_checks_seconds() {
    let d = with_steps(
        TABLE,
        &[step("a", &["true"], ""), check_row("c", &["true"], "")],
        &[],
    );
    started(d.path(), 0);
    let out = rehearse(d.path());
    assert_eq!(
        out.status.code(),
        Some(0),
        "a passed start names no fault: {}",
        said(&out)
    );
    let shown = text(&out);
    for id in ["a", "c"] {
        let line = line_of(&shown, id);
        let began = field(d.path(), id, "began").and_then(|v| v.as_str().map(str::to_string));
        let began = began.expect("the record holds when the step began");
        let seconds = field(d.path(), id, "seconds")
            .and_then(|v| v.as_float())
            .unwrap();
        assert!(line.contains(" passed"), "{line}");
        assert!(line.contains(&format!("began {began}")), "{line}");
        assert!(line.contains(&format!(", {seconds:.1} s, ")), "{line}");
    }
    let check = field(d.path(), "c", "check_seconds")
        .and_then(|v| v.as_float())
        .expect("a check row's check ran");
    assert!(
        line_of(&shown, "c").ends_with(&format!("its check {check:.1} s")),
        "{shown}"
    );
    assert!(line_of(&shown, "a").ends_with("no check run"), "{shown}");
}

// Mutation: a step that exited 2 named with a word that is none of the faults the third area names,
// `stopped the start`, which fails the words; or named as no fault, which leaves the exit at 0 were
// it alone, and leaves `failed` out of its line here.
#[test]
fn third_area_names_a_step_that_stopped_the_start_failed() {
    let d = with_steps(TABLE, &[step("s", &["sh", "-c", "exit 2"], "")], &[]);
    started(d.path(), 2);
    let out = rehearse(d.path());
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    let shown = text(&out);
    assert!(
        line_of(&shown, "s").starts_with("the step `s` failed: began "),
        "{shown}"
    );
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
