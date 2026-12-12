//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The law after a step: each program of a step runs in a process group of its own, and a process
//! it leaves holding the step's output is given a second and then ended with the group, so a step
//! with no `limit` still ends.

#![cfg(target_os = "linux")]

mod support;

use std::path::Path;

use support::start::{at, said};
use support::steps::{step, wait, with_own};

/// Whether a process of `pid` is there and not yet a zombie.
fn alive(pid: &str) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/stat"))
        .ok()
        .and_then(|s| s.rsplit(')').next().map(|r| r.trim_start().to_string()))
        .is_some_and(|rest| !rest.starts_with('Z'))
}

/// The process ids a program of a step wrote into `file` under `root`, one a line.
fn written(root: &Path, file: &str) -> Vec<String> {
    std::fs::read_to_string(root.join(file))
        .map(|t| t.split_whitespace().map(str::to_string).collect())
        .unwrap_or_default()
}

/// Ends the process of each id in `file` under `root` when dropped, so a test that fails leaves
/// nothing of what its step started running.
struct Reaper<'a>(&'a Path, &'a str);

impl Drop for Reaper<'_> {
    fn drop(&mut self) {
        for pid in written(self.0, self.1) {
            let _ = std::process::Command::new("kill")
                .args(["-KILL", &pid])
                .status();
        }
    }
}

#[test]
fn a_process_a_step_leaves_holding_its_output_is_ended_with_the_step_s_group() {
    // Mutation: a step run to its exit alone, its output going to a file it may keep open, returns
    // at once with the `sleep` still running, which fails the last assertion; one that waits for
    // the output to close and ends nothing waits the whole five minutes.
    let d = with_own(&[step(
        "a",
        &["sh", "-c", "sleep 300 & echo $! > leftover; exit 0"],
        "",
    )]);
    let _reap = Reaper(d.path(), "leftover");
    let start = at(d.path(), "startup");
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    let began = std::time::Instant::now();
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert!(
        began.elapsed() < std::time::Duration::from_secs(60),
        "the step ended at the law's second, not with its leftover"
    );
    let left = written(d.path(), "leftover");
    assert_eq!(left.len(), 1, "{left:?}");
    assert!(
        !alive(&left[0]),
        "the leftover was ended with the step's group"
    );
}

#[test]
fn a_process_a_step_leaves_that_lets_go_of_its_output_runs_on() {
    // The control: a program that lets go of the step's output is the step's to leave running.
    // Mutation: a law that ends the group at every step's exit ends this one too.
    let d = with_own(&[step(
        "a",
        &[
            "sh",
            "-c",
            "sleep 300 > /dev/null 2>&1 < /dev/null & echo $! > leftover; exit 0",
        ],
        "",
    )]);
    let _reap = Reaper(d.path(), "leftover");
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    let left = written(d.path(), "leftover");
    assert_eq!(left.len(), 1, "{left:?}");
    assert!(alive(&left[0]), "it let go of the output and runs on");
}

#[test]
fn each_program_of_a_step_leads_a_process_group_of_its_own() {
    // Mutation: a program started in the group of the process of the steps has another group's
    // number than its own.
    let d = with_own(&[step(
        "a",
        &["sh", "-c", "echo $$ $(cut -d' ' -f5 /proc/$$/stat) > group"],
        "",
    )]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    let ids = written(d.path(), "group");
    assert_eq!(ids.len(), 2, "{ids:?}");
    assert_eq!(ids[0], ids[1], "the program's group is its own");
}
