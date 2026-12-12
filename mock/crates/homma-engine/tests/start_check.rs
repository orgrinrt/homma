//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A step's check: run before the step's run and again after it, found as the run is found, its
//! exit read as current or not, and its output in the step's file under a line naming it.

mod support;

use std::path::Path;

use support::start::{at, program, record, run, said};
use support::steps::{held, outcome, ran, step, step_output, wait, with_own};

/// A step whose check is `check` and whose run is `body`, both handed to `sh -c`.
fn checked(id: &str, check: &str, body: &str) -> (String, String) {
    step(
        id,
        &["sh", "-c", body],
        &format!("check = [\"sh\", \"-c\", {check:?}]"),
    )
}

/// A step that installs a file `thing-<id>`, which its check reads, and says so on a line of `ran`.
fn thing(id: &str) -> (String, String) {
    checked(
        id,
        &format!("[ -e thing-{id} ]"),
        &format!("echo run-{id} >> ran; touch thing-{id}"),
    )
}

/// The record's entry of the step `id`.
fn entry(root: &Path, id: &str) -> toml::Value {
    record(root)
        .and_then(|r| r.get("steps").and_then(|s| s.as_array().cloned()))
        .and_then(|steps| {
            steps
                .into_iter()
                .find(|s| s.get("id").and_then(|i| i.as_str()) == Some(id))
        })
        .unwrap_or_else(|| panic!("the record names no step `{id}`"))
}

/// Whether the record holds the step `id` as current.
fn current(root: &Path, id: &str) -> bool {
    entry(root, id)
        .get("current")
        .and_then(toml::Value::as_bool)
        .unwrap_or(false)
}

/// A start of the source `startup` and the wait for its steps, each ending as it should.
fn started(root: &Path) {
    let start = at(root, "startup");
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    let waited = wait(root);
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
}

#[test]
fn a_step_whose_check_passes_is_recorded_current_and_its_run_is_not_made() {
    // Mutation: a step that runs whatever its check says leaves `run-a` in `ran`, and one that
    // does not record the check's pass leaves `current` unset.
    let d = with_own(&[thing("a")]);
    std::fs::write(d.path().join("thing-a"), "").unwrap();
    started(d.path());
    assert!(
        ran(d.path()).is_empty(),
        "no run was made: {:?}",
        ran(d.path())
    );
    assert_eq!(outcome(d.path(), "a").unwrap().0, "passed");
    assert!(current(d.path(), "a"), "recorded current");
    assert!(
        entry(d.path(), "a")
            .get("check_seconds")
            .is_some_and(toml::Value::is_float),
        "the check's seconds are kept: {:?}",
        entry(d.path(), "a")
    );
}

#[test]
fn a_step_whose_check_fails_runs_and_checks_again_and_passes_where_the_check_then_passes() {
    // Mutation: a step that does not run its check after the run writes one line of `checks`, not
    // two; one that runs nothing where the check fails leaves `run-a` missing.
    let d = with_own(&[checked(
        "a",
        "echo c >> checks; [ -e thing-a ]",
        "echo run-a >> ran; touch thing-a",
    )]);
    started(d.path());
    assert_eq!(ran(d.path()), ["run-a"]);
    let checks = std::fs::read_to_string(d.path().join("checks")).unwrap();
    assert_eq!(
        checks.lines().count(),
        2,
        "the check ran before the run and after it: {checks:?}"
    );
    assert_eq!(outcome(d.path(), "a").unwrap().0, "passed");
    assert!(!current(d.path(), "a"), "it was installed, not current");
    assert!(d.path().join("thing-a").exists());
}

#[test]
fn a_check_that_exits_two_stops_nothing_and_the_run_is_made() {
    // Mutation: a check's exit 2 read as the step's stop makes no run, records `a` stopped and
    // leaves `b` unrun, the wait exiting 2.
    let d = with_own(&[
        checked("a", "echo c >> checks; exit 2", "echo run-a >> ran"),
        step("b", &["sh", "-c", "echo run-b >> ran"], ""),
    ]);
    let start = at(d.path(), "startup");
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    let waited = wait(d.path());
    assert_eq!(
        ran(d.path()),
        ["run-a", "run-b"],
        "the run was made and the start went on"
    );
    let checks = std::fs::read_to_string(d.path().join("checks")).unwrap();
    assert_eq!(checks.lines().count(), 2, "{checks:?}");
    let (state, kept) = outcome(d.path(), "a").unwrap();
    assert_eq!(state, "failed", "{kept:?}");
    assert_eq!(waited.status.code(), Some(1), "{}", said(&waited));
}

#[test]
fn a_step_whose_check_still_fails_after_its_run_fails_with_the_checks_last_lines_and_a_line_saying_so()
 {
    // Mutation: a step that passes on its run's exit alone is recorded passed here, since the run
    // exits 0 and puts nothing in place.
    let d = with_own(&[checked(
        "a",
        "echo the-thing-is-missing >&2; [ -e thing-a ]",
        "echo run-a >> ran",
    )]);
    let start = at(d.path(), "startup");
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(1), "{}", said(&waited));
    let (state, kept) = outcome(d.path(), "a").unwrap();
    assert_eq!(state, "failed");
    assert!(
        kept.iter().any(|l| l.contains("the-thing-is-missing")),
        "the check's lines: {kept:?}"
    );
    let last = kept.last().unwrap();
    assert!(
        last.contains("`a`") && last.contains("did not pass after the run"),
        "{kept:?}"
    );
    assert_eq!(ran(d.path()), ["run-a"], "the run was made once");
}

#[test]
fn a_check_whose_first_item_is_not_found_is_a_check_that_fails() {
    // Mutation: a check that cannot start read as a pass makes no run, so `run-a` is missing; one
    // read as an error stops the start instead of failing the step.
    let d = with_own(&[step(
        "a",
        &["sh", "-c", "echo run-a >> ran"],
        "check = [\"a-program-no-path-holds\"]",
    )]);
    let start = at(d.path(), "startup");
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(1), "{}", said(&waited));
    assert_eq!(
        ran(d.path()),
        ["run-a"],
        "the run is made where the check is not found"
    );
    let (state, kept) = outcome(d.path(), "a").unwrap();
    assert_eq!(
        state, "failed",
        "and the check after it is not found either: {kept:?}"
    );
}

#[test]
fn a_run_that_fails_or_stops_is_read_as_before_and_the_check_is_not_run_again() {
    // Mutation: a check run again after a failed or stopped run adds a second line to `checks`.
    for (code, state) in [(1, "failed"), (2, "stopped")] {
        let d = with_own(&[checked(
            "a",
            "echo c >> checks; false",
            &format!("echo run-a >> ran; exit {code}"),
        )]);
        let start = at(d.path(), "startup");
        assert_eq!(start.status.code(), Some(0), "{}", said(&start));
        let waited = wait(d.path());
        assert_eq!(
            waited.status.code(),
            Some(if code == 2 { 2 } else { 1 }),
            "{}",
            said(&waited)
        );
        assert_eq!(outcome(d.path(), "a").unwrap().0, state);
        let checks = std::fs::read_to_string(d.path().join("checks")).unwrap();
        assert_eq!(checks.lines().count(), 1, "exit {code}: {checks:?}");
    }
}

#[test]
fn a_step_with_no_check_runs_as_before_at_every_start_that_selects_it() {
    // Mutation: a step with no check treated as one whose check passes runs once, not twice.
    let d = with_own(&[step("a", &["sh", "-c", "echo run-a >> ran"], "")]);
    started(d.path());
    started(d.path());
    assert_eq!(ran(d.path()), ["run-a", "run-a"]);
    assert!(!current(d.path(), "a"));
    assert!(entry(d.path(), "a").get("check_seconds").is_none());
}

#[test]
fn the_file_of_a_step_holds_the_check_the_run_and_the_check_after_it_each_under_a_line() {
    // Mutation: a check run with its output dropped, or lines with no header, fail the order.
    let d = with_own(&[checked(
        "a",
        "echo checking; [ -e thing-a ]",
        "echo running; touch thing-a",
    )]);
    started(d.path());
    let file = step_output(d.path(), "a");
    let lines: Vec<&str> = file.lines().collect();
    let at = |what: &str, from: usize| {
        lines[from ..]
            .iter()
            .position(|l| *l == what)
            .map(|p| p + from)
            .unwrap_or_else(|| panic!("`{what}` after line {from}: {file:?}"))
    };
    let first = at("# the check of the step `a`", 0);
    let first_out = at("checking", first);
    let run = at("# the run of the step `a`", first_out);
    let run_out = at("running", run);
    let after = at("# the check of the step `a` after its run", run_out);
    at("checking", after);
}

/// A program `name` in a directory of its own, which says on a line of `said` under `root` which
/// directory it is from, then exits as `exit` says.
fn probe(dir: &Path, name: &str, root: &Path, exit: &str) {
    std::fs::create_dir_all(dir).unwrap();
    let path = dir.join(name);
    let from = dir.file_name().unwrap().to_string_lossy().into_owned();
    std::fs::write(
        &path,
        format!(
            "#!/bin/sh\necho {from} >> {}/said\n{exit}\n",
            root.display()
        ),
    )
    .unwrap();
    let mut mode = std::fs::metadata(&path).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut mode, 0o755);
    std::fs::set_permissions(&path, mode).unwrap();
}

#[test]
fn of_two_programs_of_one_name_on_the_path_the_check_runs_the_first() {
    // Mutation: a check found by a lookup of homma's own, or by the last entry of the path, says
    // `second` on a line of `said`.
    let d = with_own(&[step(
        "a",
        &["sh", "-c", "echo run-a >> ran"],
        "check = [\"probe\"]",
    )]);
    let bins = tempfile::tempdir().unwrap();
    probe(&bins.path().join("first"), "probe", d.path(), "exit 0");
    probe(&bins.path().join("second"), "probe", d.path(), "exit 1");
    let path = format!(
        "{}:{}:{}",
        bins.path().join("first").display(),
        bins.path().join("second").display(),
        std::env::var("PATH").unwrap()
    );
    let start = run(d.path(), &[], "{\"source\":\"startup\"}", &[(
        "PATH", &path,
    )]);
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    let said_by = std::fs::read_to_string(d.path().join("said")).unwrap();
    assert_eq!(
        said_by.lines().collect::<Vec<_>>(),
        ["first"],
        "{said_by:?}"
    );
    assert!(
        ran(d.path()).is_empty(),
        "the first said current: {:?}",
        ran(d.path())
    );
}

#[test]
fn a_check_with_a_relative_path_runs_from_the_root_and_an_absolute_one_as_it_is() {
    // Mutation: a relative path looked up on the path, or an absolute one joined to the root, is
    // not found, so the step runs and `ran` is not empty.
    let other = tempfile::tempdir().unwrap();
    probe(other.path(), "outside", other.path(), "exit 0");
    let absolute = other.path().join("outside");
    let d = with_own(&[
        step(
            "a",
            &["sh", "-c", "echo run-a >> ran"],
            "check = [\"tools/current.sh\"]",
        ),
        step(
            "b",
            &["sh", "-c", "echo run-b >> ran"],
            &format!("check = [{:?}]", absolute.display().to_string()),
        ),
    ]);
    program(d.path(), "tools/current.sh", "exit 0");
    started(d.path());
    assert!(
        ran(d.path()).is_empty(),
        "both checks passed: {:?}",
        ran(d.path())
    );
    assert!(current(d.path(), "a") && current(d.path(), "b"));
}

#[test]
fn a_second_start_makes_no_run_and_the_record_names_each_step_current() {
    // Mutation: a start that runs every step again leaves `ran` at six lines.
    let d = with_own(&[thing("a"), thing("b"), thing("c")]);
    started(d.path());
    assert_eq!(ran(d.path()).len(), 3);
    started(d.path());
    assert_eq!(ran(d.path()).len(), 3, "the second start made no run");
    for id in ["a", "b", "c"] {
        assert!(current(d.path(), id), "{id} is current");
    }
}

#[test]
fn each_thing_a_step_installs_taken_away_alone_is_installed_again_by_that_step_alone() {
    // Mutation: a start that runs every step, or none, leaves `ran` other than the one step.
    let d = with_own(&[thing("a"), thing("b"), thing("c")]);
    started(d.path());
    for id in ["a", "b", "c"] {
        std::fs::remove_file(d.path().join(format!("thing-{id}"))).unwrap();
        std::fs::remove_file(d.path().join("ran")).unwrap();
        started(d.path());
        assert_eq!(
            ran(d.path()),
            [format!("run-{id}")],
            "only the step of {id} runs"
        );
        for other in ["a", "b", "c"] {
            assert_eq!(current(d.path(), other), other != id, "{id}: {other}");
            assert_eq!(outcome(d.path(), other).unwrap().0, "passed");
        }
    }
}

#[test]
fn each_thing_a_step_cannot_install_fails_that_step_by_its_id_and_the_rest_run() {
    // Mutation: a start that stops at the first failure leaves `c` unrun, and a step that cannot
    // install and passes leaves `held` silent on `b`.
    for broken in ["a", "b", "c"] {
        let rows: Vec<(String, String)> = ["a", "b", "c"]
            .iter()
            .map(|id| {
                if *id == broken {
                    checked(
                        id,
                        &format!("[ -e thing-{id} ]"),
                        &format!("echo run-{id} >> ran"),
                    )
                } else {
                    thing(id)
                }
            })
            .collect();
        let d = with_own(&rows);
        let start = at(d.path(), "startup");
        assert_eq!(start.status.code(), Some(0), "{}", said(&start));
        let waited = wait(d.path());
        assert_eq!(waited.status.code(), Some(1), "{broken}: {}", said(&waited));
        for id in ["a", "b", "c"] {
            let state = outcome(d.path(), id).unwrap().0;
            assert_eq!(
                state,
                if id == broken { "failed" } else { "passed" },
                "{broken}: {id}"
            );
        }
        assert_eq!(ran(d.path()).len(), 3, "{broken}: the rest run");
        let held = held(d.path());
        let said_held = said(&held);
        assert!(
            said_held.contains(&format!("`{broken}`")),
            "{broken}: {said_held}"
        );
    }
}
