//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The file of a step's output: written as the step runs and readable before it ends, the lines of
//! a clone the step needs in it, made new at the step's next run, and named by `homma start show`.

mod support;

use support::repos::{fixture, gone, repository, table};
use support::start::{at, said};
use support::steps::{show, step, step_file, step_output, wait, with_own, within};

#[test]
fn the_file_of_a_step_is_written_as_it_runs_and_readable_before_the_step_ends() {
    // Mutation: the output kept in memory or a file of its own until the step ends leaves no
    // `early` in the file while the step still waits for `go`.
    let d = with_own(&[step(
        "a",
        &[
            "sh",
            "-c",
            "echo early; echo also >&2; until [ -e go ] || [ ! -e .git/HEAD ]; do sleep 0.02; done; \
             echo late",
        ],
        "",
    )]);
    let start = at(d.path(), "startup");
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    let seen = within(30, || step_output(d.path(), "a").contains("early"));
    let before = step_output(d.path(), "a");
    std::fs::write(d.path().join("go"), "").unwrap();
    let waited = wait(d.path());
    assert!(
        seen,
        "the file holds what the step wrote while it runs: {before:?}"
    );
    assert!(before.contains("also"), "its errors too: {before:?}");
    assert!(!before.contains("late"), "{before:?}");
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    let after = step_output(d.path(), "a");
    assert!(
        after.contains("early") && after.contains("late"),
        "{after:?}"
    );
}

#[test]
fn the_file_of_a_step_is_made_new_at_its_next_run() {
    // Mutation: a file opened to append holds two `once` lines after the second run.
    let d = with_own(&[step("a", &["sh", "-c", "echo once"], "")]);
    for _ in 0 .. 2 {
        assert_eq!(at(d.path(), "startup").status.code(), Some(0));
        assert_eq!(wait(d.path()).status.code(), Some(0));
    }
    let held = step_output(d.path(), "a");
    assert_eq!(held.lines().filter(|l| *l == "once").count(), 1, "{held:?}");
}

#[test]
fn show_names_the_file_of_each_step_beside_the_record_in_the_tree_s_git_directory() {
    // Mutation: `show` that prints the record alone names no file.
    let d = with_own(&[step("a", &["true"], ""), step("b", &["true"], "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    let shown = show(d.path());
    let printed = String::from_utf8_lossy(&shown.stdout).into_owned();
    toml::from_str::<toml::Value>(&printed).expect("the comment lines leave the record readable");
    let record_dir = d.path().join(".git/homma").canonicalize().unwrap();
    for id in ["a", "b"] {
        let file = step_file(d.path(), id).unwrap_or_else(|| panic!("{id}: {printed}"));
        assert!(file.is_file(), "{id}: {}", file.display());
        assert_eq!(
            file.parent().unwrap().canonicalize().unwrap(),
            record_dir,
            "{id}: beside the start record"
        );
    }
}

#[test]
fn the_lines_of_a_clone_a_step_needs_go_to_that_step_s_file() {
    // Mutation: a clone whose lines are dropped leaves git's line out of the step's file.
    let a = step("a", &["true"], "repositories = [\"lib\"]");
    let d = fixture(
        &table(),
        &format!("{}{}", repository("lib", &gone(), Some("lib")), a.1),
        &[("launching", "steps = [\"a\"]\nreads = [\"lib\"]")],
    );
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(1), "{}", said(&waited));
    let held = step_output(d.path(), "a");
    assert!(
        held.lines()
            .any(|l| l.contains("a-remote-that-is-not-there")),
        "git's lines of the clone: {held:?}"
    );
}
