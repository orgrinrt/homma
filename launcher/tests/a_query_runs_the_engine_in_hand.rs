//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What homma's design says of an engine whose pin moves on, held over the built launcher: a query
//! runs the engine of the lock while the branch has a newer head, and a head that does not build
//! leaves the lock and that engine.
//!
//! The launcher library gives it, and the library's own suite has its cases. This holds that the
//! release homma requires has them, with scripts standing in for git and for cargo, so nothing is
//! built and no network is asked.

#[path = "support/moved.rs"]
mod moved;
#[path = "support/placed.rs"]
mod placed;

use std::process::Output;

use moved::{HEAD, Moved, REACHED};
use placed::{REV, said};

impl Moved {
    fn run(&self, args: &[&str]) -> Output {
        self.launcher(args).output().unwrap()
    }

    fn lock(&self) -> String {
        std::fs::read_to_string(self.0.path("repo/homma.lock")).unwrap()
    }

    /// How often cargo was asked to install.
    fn builds(&self) -> usize {
        std::fs::read_to_string(self.0.path("calls"))
            .unwrap_or_default()
            .lines()
            .filter(|l| l.starts_with("cargo install"))
            .count()
    }
}

#[track_caller]
fn assert_reached(out: &Output) {
    assert!(out.status.success(), "{}", said(out));
    assert!(
        String::from_utf8_lossy(&out.stdout).contains(REACHED),
        "{}",
        said(out)
    );
}

// Mutation that fails it: a launcher that resolves the branch where its lock is there, which builds
// the head.
#[test]
fn a_query_runs_the_engine_of_the_lock_and_builds_nothing_while_the_branch_moves_on() {
    let moved = Moved::new();
    let out = moved.run(&["status"]);
    assert_reached(&out);
    let err = String::from_utf8_lossy(&out.stderr);
    let told: Vec<&str> = err.lines().filter(|l| l.contains(HEAD)).collect();
    assert_eq!(told.len(), 1, "{}", said(&out));
    assert!(told[0].contains("homma pin update"), "{}", said(&out));
    assert_eq!(moved.builds(), 0);
    assert!(moved.lock().contains(REV), "{}", moved.lock());
}

// Mutation that fails it: the lock written before the engine of the new head is had.
#[test]
fn a_head_that_does_not_build_leaves_the_lock_and_the_engine_before_it() {
    let moved = Moved::new();
    let before = moved.lock();
    let out = moved.run(&["pin", "update"]);
    assert!(!out.status.success(), "{}", said(&out));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains(HEAD),
        "{}",
        said(&out)
    );
    let built = moved.builds();
    assert!(
        built > 0,
        "cargo was not asked, so no build was refused: {}\n{}",
        said(&out),
        std::fs::read_to_string(moved.0.path("calls")).unwrap()
    );
    assert_eq!(moved.lock(), before);
    assert_reached(&moved.run(&["status"]));
    assert_eq!(moved.builds(), built, "the query built");
}
