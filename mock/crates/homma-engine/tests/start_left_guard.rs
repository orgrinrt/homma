//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The guard that ends what a step's program left when a test ends: it gives the signal only to a
//! number that is still the process written beside its start time, never to a number whose process
//! has ended and which the system may have given to another. What it would signal is recorded here
//! and nothing is signalled.

#![cfg(target_os = "linux")]

mod support;

use std::path::Path;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use support::left::{Left, left, noted, still_written};

/// A process of this test's own, ended and waited on when the test ends.
struct Own(Child);

impl Drop for Own {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// The one line of `file` under `root`, waited for at most ten seconds.
fn the_line(root: &Path, file: &str) -> Left {
    let until = Instant::now() + Duration::from_secs(10);
    while Instant::now() < until {
        if let [line] = &left(root, file)[..] {
            return line.clone();
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("a line was written into `{file}`");
}

#[test]
fn the_guard_gives_nothing_to_a_number_that_is_no_longer_the_process_written() {
    // Mutation: a guard that gives every number written, its start time not compared, gives the
    // stand-in's number written with the ended process's start time too, and `given` holds the
    // stand-in twice.
    let d = tempfile::tempdir().unwrap();
    let root = d.path();
    // A process that writes its line and ends, waited on here: its number is free for any process.
    let gone = Command::new("sh")
        .args(["-c", &noted("$$", "gone")])
        .current_dir(root)
        .status()
        .unwrap();
    assert!(gone.success());
    let gone = the_line(root, "gone");
    // The start times of the two processes are told apart by a clock tick between them.
    std::thread::sleep(Duration::from_millis(50));
    // The stand-in for another process of the machine: this test's own, writing its line and
    // running on, so nothing outside the test is ever a number given.
    let stand_in = Own(Command::new("sh")
        .args(["-c", &format!("{} exec sleep 30", noted("$$", "own"))])
        .current_dir(root)
        .spawn()
        .unwrap());
    let held = the_line(root, "own");
    assert_eq!(held.pid, stand_in.0.id().to_string());
    assert_ne!(held.started, gone.started);
    // The stand-in's number written with the start time of the process that ended, as a number a
    // step wrote and the system then gave to another would read; the ended process's own line; and
    // the stand-in's own line.
    let lines = format!(
        "{} {}\n{} {}\n{} {}\n",
        held.pid, gone.started, gone.pid, gone.started, held.pid, held.started
    );
    std::fs::write(root.join("written"), lines).unwrap();
    let mut given = Vec::new();
    still_written(root, "written", |_, line| given.push(line.clone()));
    drop(stand_in);
    assert_eq!(given, vec![held], "only the process still written is given");
}
