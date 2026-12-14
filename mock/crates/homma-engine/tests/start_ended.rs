//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A run whose process ended, and a start stopped by a step's exit 2: `held` and `wait` on a run
//! ended after each step in turn, a start that keeps the binding running only what its source
//! selects and saying the run ended, and a start that binds running the plan again.

#![cfg(target_os = "linux")]

mod support;

use std::path::Path;
use std::time::{Duration, Instant};

use support::ended::{kill, kill_group, pids, reaper, runs_on};
use support::runs::{begun, sequence};
use support::seats::text;
use support::start::{TABLE, at, said};
use support::steps::{held, marks, ran, step, wait, with_steps};

/// The three steps the run is ended at.
const STEPS: [&str; 3] = ["a", "b", "c"];

/// The fixture: `a`, `b` and `c` at every start that binds, each running on until its `go` file is
/// there, and `r`, at `resume` alone, writing its id.
fn fixture() -> tempfile::TempDir {
    let mut rows: Vec<(String, String)> = STEPS.iter().map(|id| runs_on(id, "", "")).collect();
    rows.push(marks("r", "when = [\"resume\"]"));
    with_steps(TABLE, &rows, &[])
}

fn go(root: &Path, id: &str) {
    std::fs::write(root.join(format!("go.{id}")), "").unwrap();
}

#[test]
fn a_run_ended_after_each_step_holds_waits_at_once_and_runs_again_at_a_start_that_binds() {
    // Mutations: a `held` or `wait` that reads a running mark or waits for the step reads the ended
    // run as live, and `wait` never returns; a start that keeps the binding and leaves the owed steps
    // to its process runs the steps after the one the run ended at, which the begun marks show; a
    // start that binds and keeps the owed steps' outcomes runs nothing again.
    reaper();
    for (at_step, k) in STEPS.iter().enumerate() {
        let d = fixture();
        let root = d.path();
        for earlier in &STEPS[.. at_step] {
            go(root, earlier);
        }
        let out = at(root, "startup");
        assert_eq!(out.status.code(), Some(0), "{}", said(&out));
        let (leader, runner) = pids(root, k);
        // The process of the steps and the step's group, ended from outside.
        kill(runner);
        kill_group(leader);
        let ended = format!("ended before them at `{k}`");
        let probe = held(root);
        assert_eq!(probe.status.code(), Some(2), "{}", said(&probe));
        assert!(text(&probe).contains(&ended), "at {k}: {}", said(&probe));
        assert!(
            text(&probe)
                .trim_end()
                .ends_with(&format!("`homma start --dir {}`", root.display())),
            "{}",
            said(&probe)
        );
        let began = Instant::now();
        let waited = wait(root);
        assert_eq!(waited.status.code(), Some(2), "at {k}: {}", said(&waited));
        assert!(
            began.elapsed() < Duration::from_secs(10),
            "`wait` exits at once"
        );
        assert!(text(&waited).contains(&ended), "{}", said(&waited));
        let before = begun(&sequence(root));
        // A start that keeps the binding runs `r` alone and says the run ended; the steps stay owed.
        let resumed = at(root, "resume");
        assert_eq!(resumed.status.code(), Some(0), "{}", said(&resumed));
        assert!(text(&resumed).contains(&ended), "{}", said(&resumed));
        assert!(
            text(&resumed).contains("runs them again"),
            "{}",
            said(&resumed)
        );
        let waited = wait(root);
        assert_eq!(waited.status.code(), Some(2), "at {k}: {}", said(&waited));
        assert!(text(&waited).contains(&ended), "{}", said(&waited));
        assert_eq!(ran(root), vec!["r".to_string()], "at {k}");
        assert_eq!(begun(&sequence(root)), before, "at {k}: no owed step ran");
        assert_eq!(held(root).status.code(), Some(2), "the steps stay owed");
        // A start that binds runs the plan again from its first step. These steps have no check, so
        // each runs again; one with a check finds its thing there, as the next test shows.
        for id in STEPS {
            go(root, id);
        }
        let out = at(root, "startup");
        assert_eq!(out.status.code(), Some(0), "{}", said(&out));
        let waited = wait(root);
        assert_eq!(waited.status.code(), Some(0), "at {k}: {}", said(&waited));
        let again = begun(&sequence(root))[before.len() ..].to_vec();
        assert_eq!(again, STEPS.map(str::to_string).to_vec(), "at {k}");
        assert_eq!(held(root).status.code(), Some(0));
    }
}

#[test]
fn after_an_ended_run_a_step_whose_check_finds_its_thing_there_makes_no_run() {
    // Mutation: a start that binds and runs each step whatever its check says writes `begin:a` and
    // `begin:b` again, so the marks of the second run are not `c` alone.
    reaper();
    let rows: Vec<(String, String)> = STEPS
        .iter()
        .map(|id| {
            runs_on(
                id,
                "",
                &format!("check = [\"sh\", \"-c\", \"[ -e ran.{id} ]\"]"),
            )
        })
        .collect();
    let d = with_steps(TABLE, &rows, &[]);
    let root = d.path();
    go(root, "a");
    assert_eq!(at(root, "startup").status.code(), Some(0));
    let (leader, runner) = pids(root, "b");
    kill(runner);
    kill_group(leader);
    let waited = wait(root);
    assert_eq!(waited.status.code(), Some(2), "{}", said(&waited));
    let before = begun(&sequence(root)).len();
    for id in ["b", "c"] {
        go(root, id);
    }
    assert_eq!(at(root, "startup").status.code(), Some(0));
    let waited = wait(root);
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    let again = begun(&sequence(root))[before ..].to_vec();
    assert_eq!(
        again,
        vec!["c".to_string()],
        "a and b found their thing there"
    );
    assert_eq!(held(root).status.code(), Some(0));
}

#[test]
fn a_stop_stays_across_a_start_that_keeps_the_binding_and_one_that_binds_runs_the_plan_again() {
    // Mutations: a start that keeps the binding and clears the stop runs `b` and `r`; a start that
    // binds and keeps the stop runs nothing and `wait` exits 2.
    let d = with_steps(
        TABLE,
        &[
            step(
                "a",
                &[
                    "sh",
                    "-c",
                    "[ -e a-once ] || { touch a-once; echo stopping here; exit 2; }; echo a >> ran",
                ],
                "",
            ),
            marks("b", ""),
            marks("r", "when = [\"resume\"]"),
        ],
        &[],
    );
    let root = d.path();
    assert_eq!(at(root, "startup").status.code(), Some(0));
    let waited = wait(root);
    assert_eq!(waited.status.code(), Some(2), "{}", said(&waited));
    assert!(text(&waited).contains("stopping here"), "{}", said(&waited));
    assert_eq!(at(root, "resume").status.code(), Some(0));
    let waited = wait(root);
    assert_eq!(waited.status.code(), Some(2), "{}", said(&waited));
    assert!(ran(root).is_empty(), "{:?}", ran(root));
    assert_eq!(at(root, "startup").status.code(), Some(0));
    let waited = wait(root);
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert_eq!(ran(root), vec!["a".to_string(), "b".to_string()]);
}
