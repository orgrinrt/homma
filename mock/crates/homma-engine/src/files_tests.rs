//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The shared lock: held while its holder lives, and free once it is gone,
//! however it went.

use std::time::{Duration, Instant};

use super::Lock;

const SHORT: Duration = Duration::from_millis(50);

/// Where the child below takes the lock, when this binary is started as one.
const CHILD_LOCK: &str = "HOMMA_FILES_TEST_CHILD_LOCK";

/// Not a test of its own: started as a child process by the test after it,
/// it takes the lock it is named, says so, and waits to be killed.
#[test]
fn a_child_that_holds_the_lock_until_it_is_killed() {
    let Some(path) = std::env::var_os(CHILD_LOCK) else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let _held = Lock::take(path.clone(), SHORT, "child").expect("the child takes the lock");
    std::fs::write(path.with_extension("taken"), "").expect("says so");
    std::thread::sleep(Duration::from_secs(120));
}

#[test]
fn a_lock_whose_holder_was_killed_is_taken_at_once() {
    let dir = tempfile::tempdir().expect("a directory");
    let path = dir.path().join("x.lock");
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "files::tests::a_child_that_holds_the_lock_until_it_is_killed",
            "--nocapture",
        ])
        .env(CHILD_LOCK, &path)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("the child starts");
    let start = Instant::now();
    while !path.with_extension("taken").exists() {
        assert!(
            start.elapsed() < Duration::from_secs(30),
            "the child never took it"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    // Held by a live process: refused.
    let err = Lock::take(path.clone(), SHORT, "a test").expect_err("held by the child");
    assert!(format!("{err:#}").contains("is held"), "{err:#}");
    // Killed, as a hook's timeout or a stopped machine kills it: nothing of it
    // is left to remove, the file stays, and the lock is free at once.
    child.kill().expect("killed");
    child.wait().expect("reaped");
    assert!(path.exists(), "the file the dead holder leaves");
    Lock::take(path, Duration::ZERO, "a test").expect("taken at once");
}

#[test]
fn a_lock_file_left_behind_by_nobody_holding_it_is_free() {
    let dir = tempfile::tempdir().expect("a directory");
    let path = dir.path().join("x.lock");
    std::fs::write(&path, "").unwrap();
    Lock::take(path.clone(), Duration::ZERO, "a test").expect("free");
    assert!(path.exists(), "the file is never removed");
}

#[test]
fn a_lock_held_in_this_process_refuses_another_taker_until_it_is_dropped() {
    let dir = tempfile::tempdir().expect("a directory");
    let path = dir.path().join("x.lock");
    let held = Lock::take(path.clone(), SHORT, "a test").expect("taken");
    let err = Lock::take(path.clone(), SHORT, "`a test`").expect_err("held");
    let said = format!("{err:#}");
    assert!(
        said.contains("x.lock") && said.contains("is held") && said.contains("`a test`"),
        "{said}"
    );
    drop(held);
    Lock::take(path, SHORT, "a test").expect("free once dropped");
}
