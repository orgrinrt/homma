//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A rehearsal killed while a check row's check runs leaves the check's group in the file of the
//! clone's run lock, and the next holder of the lock ends it. The test signals only the rehearsal it
//! started as its own child and the group it reads from the lock's file, as the next holder does; it
//! makes itself the reaper of what the killed rehearsal leaves, so the check's program is its child.

#![cfg(target_os = "linux")]

mod support;

use std::path::Path;

use support::ended::{Groups, reaper};
use support::runs::lock_files;
use support::seats::text;
use support::start::{TABLE, run, said, spawned};
use support::steps::{check_row, wait, with_steps, within};

/// A check row whose check passes at once, and where `wait.c` is there writes `checking.c` and runs
/// on until `go.c` is there or the fixture is gone.
fn waiting_check() -> (String, String) {
    let script = "if [ -e wait.c ]; then touch checking.c; until [ -e go.c ] || [ ! -e .git/HEAD ]; \
                  do sleep 0.05; done; fi; true";
    check_row("c", &["sh", "-c", script], "")
}

/// The number of the group the file of the clone's run lock names, none where it names none.
fn group_named(root: &Path) -> Option<i32> {
    let text = std::fs::read_to_string(&lock_files(root)[3]).ok()?;
    let value: toml::Value = toml::from_str(&text).ok()?;
    let number = value.get("group")?.get("number")?.as_integer()?;
    i32::try_from(number).ok()
}

/// The rehearsal the test started, killed and waited on when the guard is dropped, so a test that
/// fails leaves it not running.
struct Rehearsal(std::process::Child);

impl Drop for Rehearsal {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

// Mutation: a rehearsal that, holding the clone's run lock, does not end the group the file names
// before its first check, which leaves the check of the killed rehearsal running, so its leader is
// not ended by a kill within the bound; or a rehearsal that does not write the check's group into
// the lock's file, which leaves no group to read.
#[test]
fn killed_in_a_check_a_rehearsal_leaves_a_group_the_next_holder_ends() {
    reaper();
    let d = with_steps(TABLE, &[waiting_check()], &[]);
    let root = d.path();
    let mut groups = Groups::default();
    let out = run(root, &[], "{\"source\":\"startup\"}", &[]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(wait(root).status.code(), Some(0));
    // The rehearsal's own check of `c` runs on.
    std::fs::write(root.join("wait.c"), "").unwrap();
    let mut first = Rehearsal(spawned(root, &["rehearse"]));
    assert!(
        within(30, || root.join("checking.c").exists()),
        "the check of the rehearsal runs"
    );
    let mut leader = None;
    assert!(
        within(30, || {
            leader = group_named(root);
            leader.is_some()
        }),
        "the lock's file names the check's group"
    );
    let leader = leader.unwrap();
    groups.keep(leader);
    // The rehearsal killed in its check; the check runs on in its group.
    first.0.kill().unwrap();
    first.0.wait().unwrap();
    assert!(
        support::ended::answers(leader),
        "the check runs on after the kill"
    );
    // The next holder of the lock: a rehearsal whose own check passes at once.
    std::fs::remove_file(root.join("wait.c")).unwrap();
    let next = run(root, &["rehearse"], "", &[]);
    let status = groups
        .waited(leader, 10)
        .expect("the next holder ended the check's group");
    assert_eq!(status.terminating_signal(), Some(9), "{status:?}");
    assert!(
        text(&next).contains("step `c` ran, and the step's group")
            && text(&next).contains("was ended"),
        "{}",
        said(&next)
    );
}
