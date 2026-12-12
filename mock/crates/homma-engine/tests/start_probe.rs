//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `held` and `wait` beside a start: a start's own part is never read as passed, a live run is
//! never read as ended, and no start leaves its steps with no process.

mod support;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use support::runs::passed;
use support::seats::text;
use support::start::{TABLE, at, program, said};
use support::steps::{held, marks, ran, step, wait, with_steps, within};

/// The line of a run whose process ended before its steps.
const ENDED: &str = "ended before them";

/// The fixture whose host's version is printed by a program that waits for `own-go` under the
/// root, so a test holds a start inside its own part, with two quick steps.
fn fixture() -> tempfile::TempDir {
    let table = format!("{TABLE}host_version = [\"scripts/host-version\"]\n");
    let d = with_steps(
        &table,
        &[
            step("a", &["sh", "-c", "sleep 0.1; echo a >> ran"], ""),
            marks("b", "when = [\"startup\", \"resume\"]"),
        ],
        &[],
    );
    let root = d.path().to_string_lossy().into_owned();
    program(
        d.path(),
        "scripts/host-version",
        &format!("until [ -e '{root}/own-go' ]; do sleep 0.02; done; echo 1.0.0"),
    );
    d
}

/// `verb` run over and over beside the test until `stop`, each line that says a run ended kept.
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
fn held_reads_a_start_s_own_part_as_held_and_wait_waits_for_it() {
    // Mutation: a start that takes no start lock leaves `held` answering the record of the start
    // before it, passed, while this one's own part runs.
    let d = fixture();
    let root = d.path();
    std::fs::write(root.join("own-go"), "").unwrap();
    passed(&at(root, "startup"));
    passed(&wait(root));
    std::fs::remove_file(root.join("own-go")).unwrap();
    let path = root.to_path_buf();
    let start = std::thread::spawn(move || at(&path, "resume"));
    let seen = within(30, || text(&held(root)).contains("own part runs"));
    let path = root.to_path_buf();
    let waiting = std::thread::spawn(move || wait(&path));
    let early = within(1, || waiting.is_finished());
    std::fs::write(root.join("own-go"), "").unwrap();
    passed(&start.join().unwrap());
    let waited = waiting.join().unwrap();
    assert!(seen, "held names the start's own part");
    assert!(
        !early,
        "wait waits while the own part runs: {}",
        said(&waited)
    );
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert_eq!(ran(root), ["a", "b", "b"]);
}

#[test]
fn held_and_wait_in_a_loop_beside_starts_never_read_a_live_run_as_ended() {
    // Only probes run over and over can meet the moments a start hands its steps on, so the test
    // is bounded by its count of starts. Mutation: a process of the steps that lets the tree's run
    // lock go before its last step leaves its steps owed with the three locks free, which the
    // probes read as a run that ended. Not met by this loop in twelve starts, and so not held by
    // it: a start that lets the start lock go just before it takes the queue lock, and a `held`
    // that reads the record once, before the locks; each opens a window of a few hundred
    // microseconds that a probe of its own process seldom meets.
    let d = fixture();
    let root = d.path();
    std::fs::write(root.join("own-go"), "").unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let probes = [
        prober(root.to_path_buf(), held, Arc::clone(&stop)),
        prober(root.to_path_buf(), held, Arc::clone(&stop)),
        prober(root.to_path_buf(), wait, Arc::clone(&stop)),
    ];
    for round in 0 .. 12 {
        let source = if round % 3 == 0 { "startup" } else { "resume" };
        let out = at(root, source);
        assert_eq!(out.status.code(), Some(0), "{round}: {}", said(&out));
    }
    let waited = wait(root);
    stop.store(true, Ordering::Relaxed);
    let seen: Vec<String> = probes.into_iter().flat_map(|p| p.join().unwrap()).collect();
    assert!(seen.is_empty(), "a live run read as ended: {seen:?}");
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert_eq!(held(root).status.code(), Some(0));
    assert!(
        ran(root).iter().filter(|r| *r == "b").count() >= 4,
        "the steps ran: {:?}",
        ran(root)
    );
}
