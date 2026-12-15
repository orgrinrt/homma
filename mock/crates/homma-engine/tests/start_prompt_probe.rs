//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `held` and `wait` beside a prompt that binds or releases steps: the prompt holds the tree's start
//! lock while it does, so its part is never read as passed and its steps never as a run that
//! ended, and it hands them on as a start does.

mod support;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use support::runs::passed;
use support::seats::text;
use support::start::{PROMPT_TABLE, asks, at, program, prompt, said, without_a_role};
use support::steps::{held, marks, ran, wait, with_steps, within};

/// The line of a run whose process ended before its steps.
const ENDED: &str = "ended before them";

/// The fixture under the prompt table whose host's version is printed by a program that waits for
/// `own-go` under the root, with `a` in the first part and `b` waiting on a prompt.
fn fixture() -> tempfile::TempDir {
    let table = format!("{PROMPT_TABLE}host_version = [\"scripts/host-version\"]\n");
    let d = with_steps(&table, &[marks("a", ""), marks("b", "prompt = true")], &[]);
    let root = d.path().to_string_lossy().into_owned();
    program(
        d.path(),
        "scripts/host-version",
        &format!("until [ -e '{root}/own-go' ]; do sleep 0.02; done; echo 1.0.0"),
    );
    d
}

#[test]
fn a_prompt_that_binds_is_read_as_a_start_s_own_part_until_it_has_handed_its_steps_on() {
    // Mutation: a prompt that takes no start lock leaves `held` reading the record it began
    // afresh, which holds no step yet, as passed while its part 3 runs.
    let d = fixture();
    let root = d.path();
    without_a_role(root);
    std::fs::write(root.join("own-go"), "").unwrap();
    passed(&at(root, "startup"));
    passed(&wait(root));
    std::fs::remove_file(root.join("own-go")).unwrap();
    let path = root.to_path_buf();
    let binding = std::thread::spawn(move || prompt(&path, "role: builder"));
    let mut answers = Vec::new();
    let seen = within(30, || {
        let out = held(root);
        let own = text(&out).contains("own part runs");
        answers.push(said(&out));
        own
    });
    std::fs::write(root.join("own-go"), "").unwrap();
    passed(&binding.join().unwrap());
    assert!(
        seen,
        "the prompt's bind is held as a start's own part: {answers:?}"
    );
    passed(&wait(root));
    assert_eq!(
        ran(root),
        ["a", "b"],
        "the prompt that bound is the accepted one, so both parts ran"
    );
}

/// `verb` run over and over beside the test until `stop`, each answer that says a run ended kept.
fn prober(
    root: PathBuf,
    verb: fn(&Path) -> std::process::Output,
    stop: Arc<AtomicBool>,
) -> std::thread::JoinHandle<Vec<String>> {
    std::thread::spawn(move || {
        let mut seen = Vec::new();
        while !stop.load(Ordering::Relaxed) {
            let out = verb(&root);
            if text(&out).contains(ENDED) {
                seen.push(said(&out));
            }
        }
        seen
    })
}

#[test]
fn held_and_wait_in_a_loop_beside_prompts_that_release_steps_never_read_a_live_run_as_ended() {
    // Only probes made over and over meet the moments a prompt hands its steps on, so the test is
    // bounded by its count of rounds. Mutation: a prompt that releases its steps and hands nothing
    // on leaves them owed with no process, which the probes and the last `wait` read as ended.
    let d = fixture();
    let root = d.path();
    asks(root, &["ticket"]);
    std::fs::write(root.join("own-go"), "").unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let probes = [
        prober(root.to_path_buf(), held, Arc::clone(&stop)),
        prober(root.to_path_buf(), wait, Arc::clone(&stop)),
    ];
    for round in 0 .. 6 {
        let out = at(root, "startup");
        assert_eq!(out.status.code(), Some(0), "{round}: {}", said(&out));
        let out = prompt(root, &format!("ticket: t-{round}"));
        assert_eq!(out.status.code(), Some(0), "{round}: {}", said(&out));
    }
    let waited = wait(root);
    stop.store(true, Ordering::Relaxed);
    let seen: Vec<String> = probes.into_iter().flat_map(|p| p.join().unwrap()).collect();
    assert!(seen.is_empty(), "a live run read as ended: {seen:?}");
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert_eq!(held(root).status.code(), Some(0));
    // A start that binds begins the record afresh, so a second part released by a prompt and not
    // yet run when the next start binds waits on that start's prompt; the last one runs.
    assert_eq!(
        support::steps::outcome(root, "b").map(|o| o.0).as_deref(),
        Some("passed"),
        "the last prompt's second part ran: {:?}",
        ran(root)
    );
    assert_eq!(ran(root).last().map(String::as_str), Some("b"));
}
