//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma pin` answers whatever another launcher is doing: a status asks it, and hooks ask the
//! status. Held over the built launcher, so a release of the library that takes a lock on the way
//! of the query fails here.
//!
//! What it does wait on is the `rustc` it asks, which is why a status bounds it.

#[path = "support/moved.rs"]
mod moved;
#[path = "support/placed.rs"]
mod placed;

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Output, Stdio};
use std::time::{Duration, Instant};

use moved::{HEAD, Moved, REACHED};
use placed::{REV, said};

/// How long is waited for what is to come. Only a failure takes it.
const PATIENCE: Duration = Duration::from_secs(20);

/// Whether `there` came to hold within [`PATIENCE`].
fn comes(mut there: impl FnMut() -> bool) -> bool {
    let start = Instant::now();
    while !there() {
        if start.elapsed() > PATIENCE {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    true
}

/// A launcher started here, ended with the test.
struct Started(Child);

impl Started {
    fn new(moved: &Moved, args: &[&str]) -> Started {
        let mut launcher = moved.launcher(args);
        launcher.stdout(Stdio::piped()).stderr(Stdio::piped());
        Started(launcher.spawn().unwrap())
    }

    fn runs(&mut self) -> bool {
        self.0.try_wait().unwrap().is_none()
    }

    /// The first line on standard error that `is` holds of; `None` where the launcher ends first.
    fn says(&mut self, is: impl Fn(&str) -> bool) -> Option<String> {
        let lines = BufReader::new(self.0.stderr.take().unwrap()).lines();
        lines.map_while(Result::ok).find(|line| is(line))
    }

    /// What it answered, where it ends within [`PATIENCE`].
    fn ends(mut self) -> Option<Output> {
        comes(|| !self.runs()).then(|| {
            let mut out = Output {
                status: self.0.wait().unwrap(),
                stdout: Vec::new(),
                stderr: Vec::new(),
            };
            let (stdout, stderr) = (self.0.stdout.take(), self.0.stderr.take());
            std::io::copy(&mut stdout.unwrap(), &mut out.stdout).unwrap();
            std::io::copy(&mut stderr.unwrap(), &mut out.stderr).unwrap();
            out
        })
    }
}

impl Drop for Started {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[track_caller]
fn assert_answers(moved: &Moved) {
    let out = Started::new(moved, &["pin"])
        .ends()
        .expect("the query waited");
    assert!(out.status.success(), "{}", said(&out));
    let text = String::from_utf8_lossy(&out.stdout);
    let commit = format!("commit={REV}");
    assert!(text.lines().any(|l| l == commit), "{}", said(&out));
}

/// The query while the launcher run with `args` builds the engine of `commit`, a second one of the
/// same waiting for it.
#[track_caller]
fn assert_answers_while_built(moved: &Moved, args: &[&str], commit: &str) {
    File::create(moved.0.path("hold-cargo")).unwrap();
    let mut builds = Started::new(moved, args);
    assert!(
        comes(|| moved.0.path("at-cargo").exists() || !builds.runs()) && builds.runs(),
        "no build is under way"
    );
    let calls = std::fs::read_to_string(moved.0.path("calls")).unwrap();
    assert!(
        calls
            .lines()
            .any(|l| l.starts_with("cargo install") && l.contains(commit)),
        "{calls}"
    );
    // The control: another launcher does wait for this build.
    let mut waits = Started::new(moved, args);
    let said = waits.says(|l| l.contains("waiting for it") || l.contains("building the engine"));
    assert!(
        said.as_ref().is_some_and(|l| l.contains("waiting for it")),
        "{said:?}"
    );
    assert_answers(moved);
    assert!(builds.runs() && waits.runs());
}

/// Every lock file under `dir`.
fn locks(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let at = entry.unwrap().path();
        if at.is_dir() {
            found.extend(locks(&at));
        } else if at.extension().is_some_and(|e| e == "lock") {
            found.push(at);
        }
    }
    found
}

// Mutation that fails it: a launcher that takes the lock of a build to answer the query, or has the
// newer engine first.
#[test]
fn the_query_answers_while_an_update_builds_the_newer_engine() {
    let moved = Moved::new();
    assert_answers_while_built(&moved, &["pin", "update"], HEAD);
}

// Mutation that fails it: a launcher that has the engine of the lock before it answers.
#[test]
fn the_query_answers_while_the_engine_of_the_lock_is_first_built() {
    let moved = Moved::new();
    // With no row of a built file the engine is to be built.
    std::fs::remove_file(moved.0.path("repo/homma.local.toml")).unwrap();
    assert_answers_while_built(&moved, &["status"], REV);
}

// Mutation that fails it: a launcher that takes any lock it keeps to answer the query.
#[test]
fn the_query_answers_with_every_lock_of_a_run_held() {
    let moved = Moved::new();
    let ran = Started::new(&moved, &["status"]).ends().unwrap();
    assert!(
        String::from_utf8_lossy(&ran.stdout).contains(REACHED),
        "{}",
        said(&ran)
    );
    let mut kept = locks(&moved.0.path("cache"));
    kept.extend(locks(&moved.0.path("state")));
    let held: Vec<File> = kept.iter().map(|at| File::open(at).unwrap()).collect();
    for lock in &held {
        lock.try_lock().unwrap();
    }
    assert_answers(&moved);
    // The control: a run does wait on one of them.
    let mut run = Started::new(&moved, &["status"]);
    std::thread::sleep(Duration::from_millis(500));
    assert!(run.runs(), "no run waits on any of {kept:?}");
    drop(held);
    let ran = run.ends().expect("the run waited on what is let go");
    assert!(ran.status.success(), "{}", said(&ran));
}

// Mutation that fails it: a stand-in that does not hold, with which the query ends at once.
#[test]
fn the_query_waits_on_the_compiler_it_asks() {
    let moved = Moved::new();
    let hold = moved.0.path("hold-rustc");
    File::create(&hold).unwrap();
    let mut query = Started::new(&moved, &["pin"]);
    assert!(comes(|| moved.0.path("at-rustc").exists()));
    std::thread::sleep(Duration::from_millis(500));
    assert!(query.runs(), "the query ended before its compiler did");
    std::fs::remove_file(&hold).unwrap();
    let out = query.ends().unwrap();
    assert!(out.status.success(), "{}", said(&out));
}
