//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Runs of the steps ended from outside, as a person, the host or the system would end them: a step
//! that says its own process numbers, the process of the steps killed, the step's group killed, and
//! the guard that ends what a test started when it ends.
//!
//! The test process makes itself the reaper of the processes its runs leave, so the process of the
//! steps, which outlives the start that began it, and a step's program, which outlives the process
//! of the steps a test killed, are this process's children and are waited on here; a process left
//! with no parent to wait on it would otherwise keep its number. Every process and group a test
//! signals is one a step of its own fixture named.

use std::path::Path;
use std::time::{Duration, Instant};

use rustix::process::{Pid, Signal, WaitOptions, WaitStatus};

use super::steps::step;

/// This process made the reaper of every process its descendants leave with no parent. Any
/// argument that is not none sets it.
pub fn reaper() {
    rustix::process::set_child_subreaper(Pid::from_raw(1)).expect("the test process reaps");
}

/// A step that, at its first run, writes `begin:<id>` on a line of `marks`, its own number and the
/// number of the process of the steps into `pids.<id>`, starts `extra` and then runs on until a
/// file `go.<id>` is there or the fixture is gone, and writes `end:<id>`; at a later run it writes
/// its marks and ends at once.
pub fn runs_on(id: &str, extra: &str, fields: &str) -> (String, String) {
    let script = format!(
        "echo begin:{id} >> marks; if [ ! -e ran.{id} ]; then touch ran.{id}; {extra} echo $$ \
         $PPID > pids.{id}.new; mv pids.{id}.new pids.{id}; until [ -e go.{id} ] || [ ! -e \
         .git/HEAD ]; do sleep 0.05; done; fi; echo end:{id} >> marks"
    );
    step(id, &["sh", "-c", &script], fields)
}

/// The number of the step `id`'s program, which leads its group, and of the process of the steps
/// that ran it, as the step wrote them, waited for at most thirty seconds.
pub fn pids(root: &Path, id: &str) -> (i32, i32) {
    let file = root.join(format!("pids.{id}"));
    let until = Instant::now() + Duration::from_secs(30);
    while Instant::now() < until {
        if let Ok(text) = std::fs::read_to_string(&file) {
            let numbers: Vec<i32> = text
                .split_whitespace()
                .filter_map(|n| n.parse().ok())
                .collect();
            if let [leader, runner] = numbers[..] {
                return (leader, runner);
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("the step `{id}` wrote its numbers");
}

fn pid(number: i32) -> Pid {
    Pid::from_raw(number).expect("a process number above zero")
}

/// The process `number` of the fixture killed and, where it is this process's child, waited on.
pub fn kill(number: i32) {
    let _ = rustix::process::kill_process(pid(number), Signal::KILL);
    let _ = rustix::process::waitpid(Some(pid(number)), WaitOptions::empty());
}

/// The group `number` of the fixture killed, its leader waited on where it is this process's child.
pub fn kill_group(number: i32) {
    let _ = rustix::process::kill_process_group(pid(number), Signal::KILL);
    let _ = rustix::process::waitpid(Some(pid(number)), WaitOptions::empty());
}

/// Whether the group `number` of the fixture still answers, by the signal the system checks and does
/// not send.
pub fn answers(number: i32) -> bool {
    rustix::process::test_kill_process_group(pid(number)).is_ok()
}

/// How the process `number`, this process's child, ended, waited for at most `secs` seconds; none
/// where it has not ended by then.
pub fn ended_within(number: i32, secs: u64) -> Option<WaitStatus> {
    let until = Instant::now() + Duration::from_secs(secs);
    while Instant::now() < until {
        match rustix::process::waitpid(Some(pid(number)), WaitOptions::NOHANG) {
            Ok(Some((_, status))) => return Some(status),
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(e) => panic!("the process {number} is no child of the test: {e}"),
        }
    }
    None
}

/// The groups a test's fixture started and has not yet ended, each killed when the guard is
/// dropped, so a test that fails leaves nothing of them running. A group leaves the guard as the
/// test ends it, since once its leader is waited on its number may be another's.
#[derive(Default)]
pub struct Groups(Vec<i32>);

impl Groups {
    /// The group `number` kept until the test ends it.
    pub fn keep(&mut self, number: i32) {
        self.0.push(number);
    }

    /// The group `number` taken out of the guard, its leader waited on by the test.
    pub fn reaped(&mut self, number: i32) {
        self.0.retain(|n| *n != number);
    }

    /// How the leader of the group `number`, this process's child, ended, waited for at most `secs`
    /// seconds; the group leaves the guard the moment its leader is waited on, before anything is
    /// asserted of how it ended. None where it has not ended by then, the group still kept.
    pub fn waited(&mut self, number: i32, secs: u64) -> Option<WaitStatus> {
        let status = ended_within(number, secs);
        if status.is_some() {
            self.reaped(number);
        }
        status
    }

    /// The group `number` ended by the test and taken out of the guard.
    pub fn end(&mut self, number: i32) {
        self.0.retain(|n| *n != number);
        kill_group(number);
    }
}

impl Drop for Groups {
    fn drop(&mut self) {
        for number in std::mem::take(&mut self.0) {
            kill_group(number);
        }
    }
}
