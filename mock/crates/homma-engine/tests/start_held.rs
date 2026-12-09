//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start held`: whether the session's calls are held until its start has passed, answered
//! from the record alone, silent with exit 0 or one line with exit 2.

mod support;

use std::path::Path;

use support::seats::{put, text};
use support::start::{TABLE, at, by_hand, record_path, run, said, without_a_role};
use support::steps::{held, marks, ran, step, wait, waits_for_go, with_own};

/// `held` printed nothing and exited 0.
fn passes(root: &Path, what: &str) {
    let out = held(root);
    assert_eq!(out.status.code(), Some(0), "{what}: {}", said(&out));
    assert_eq!(text(&out), "", "{what}: nothing is printed");
}

/// `held` printed one line holding every word of `words` and exited 2.
fn holds(root: &Path, what: &str, words: &[&str]) {
    let out = held(root);
    assert_eq!(out.status.code(), Some(2), "{what}: {}", said(&out));
    let said = text(&out);
    assert_eq!(said.lines().count(), 1, "{what}: one line: {said}");
    for w in words {
        assert!(said.contains(w), "{what}: `{w}` in {said}");
    }
}

#[test]
fn the_calls_pass_for_a_passed_start() {
    let d = with_own(&[marks("a", "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    passes(d.path(), "a passed start");
}

#[test]
fn the_calls_pass_for_a_start_that_bound_nothing_and_refused_nothing() {
    let d = with_own(&[marks("a", "")]);
    without_a_role(d.path());
    assert_eq!(by_hand(d.path()).status.code(), Some(0));
    passes(d.path(), "a session with no binding");
}

#[test]
fn the_calls_are_held_while_the_steps_run() {
    let d = with_own(&[waits_for_go("a", "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    holds(d.path(), "steps run", &["homma start wait"]);
    std::fs::write(d.path().join("go"), "").unwrap();
    assert_eq!(wait(d.path()).status.code(), Some(0));
    passes(d.path(), "the steps ended");
    assert_eq!(ran(d.path()), ["go"]);
}

#[test]
fn the_calls_are_held_while_steps_wait_on_a_prompt_and_the_line_names_the_verb() {
    let d = with_own(&[marks("a", ""), marks("b", "prompt = true")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(3));
    holds(d.path(), "a prompt is waited for", &[
        "homma start prompt --text",
    ]);
}

#[test]
fn the_calls_are_held_for_a_failed_step_naming_it() {
    let d = with_own(&[step("a_broken", &["sh", "-c", "exit 1"], "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(1));
    holds(d.path(), "a step failed", &["a_broken"]);
}

#[test]
fn the_calls_are_held_for_a_stopped_start_with_the_line_it_stopped_on() {
    let d = with_own(&[step("a", &["sh", "-c", "echo halt here; exit 2"], "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(2));
    holds(d.path(), "the start stopped", &["halt here"]);
}

#[test]
fn the_calls_are_held_for_a_stopping_miss_of_the_surface() {
    let d = with_own(&[marks("a", "")]);
    let out = run(d.path(), &[], "{\"source\":\"startup\"}", &[(
        "FIXTURE_TOKEN",
        support::start::UNSET,
    )]);
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    holds(d.path(), "a stopping miss", &["FIXTURE_TOKEN"]);
    assert!(ran(d.path()).is_empty());
}

#[test]
fn the_calls_are_held_for_a_refused_config_payload_and_bind_and_no_step_runs() {
    type Refuse = fn(&Path) -> std::process::Output;
    let cases: [(&str, Refuse); 3] = [
        ("a layer that does not read", |root| {
            put(root, "homma.local.toml", "[session\n");
            at(root, "startup")
        }),
        ("a payload that is no object", |root| {
            run(root, &[], "[1]", &[])
        }),
        ("a row file off the head", |root| {
            let file = root.join("registry/classes.toml");
            let mut rows = std::fs::read_to_string(&file).unwrap();
            rows.push_str("\n# an edit not committed\n");
            std::fs::write(file, rows).unwrap();
            at(root, "startup")
        }),
    ];
    for (what, refuse) in cases {
        let d = with_own(&[marks("a", "")]);
        assert_eq!(refuse(d.path()).status.code(), Some(1), "{what}");
        holds(d.path(), what, &["refused"]);
        assert!(ran(d.path()).is_empty(), "{what}: no step ran");
    }
}

#[test]
fn the_calls_are_held_where_there_is_no_record_since_none_means_no_start_ran() {
    let d = with_own(&[marks("a", "")]);
    assert!(!record_path(d.path()).exists());
    holds(d.path(), "no record", &["no start"]);
}

#[test]
fn a_failure_stays_held_across_a_start_that_keeps_the_binding_and_a_start_that_binds_ends_it() {
    let d = with_own(&[
        step("a", &["sh", "-c", "[ -e fixed ]"], "when = [\"startup\"]"),
        marks("b", "when = [\"resume\"]"),
    ]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(1));
    holds(d.path(), "after the failure", &["`a`"]);
    assert_eq!(at(d.path(), "resume").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(1));
    holds(d.path(), "after a start that keeps the binding", &["`a`"]);
    std::fs::write(d.path().join("fixed"), "").unwrap();
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    passes(d.path(), "after a start that binds");
}

#[test]
fn held_reads_nothing_but_the_record() {
    let d = with_own(&[marks("a", "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    // The rows, the binding record and the surface are gone; the record answers alone.
    std::fs::remove_dir_all(d.path().join("registry")).unwrap();
    std::fs::remove_file(d.path().join(".git/homma/seat.toml")).unwrap();
    passes(d.path(), "the record alone");
    // The control: a record with steps waiting on a prompt, the rows and the binding gone too.
    let d = with_own(&[marks("b", "prompt = true")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(3));
    std::fs::remove_dir_all(d.path().join("registry")).unwrap();
    std::fs::remove_file(d.path().join(".git/homma/seat.toml")).unwrap();
    holds(d.path(), "a record that waits on a prompt", &[
        "homma start prompt --text",
    ]);
}

#[test]
fn the_start_that_is_given_a_table_with_no_steps_passes() {
    let d = support::start::content(TABLE, "");
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    passes(d.path(), "a seat that gives no step");
}
