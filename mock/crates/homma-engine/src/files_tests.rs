//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The shared lock: held while its holder lives, and free once it is gone,
//! however it went.

use std::path::Path;
use std::time::{Duration, Instant};

use super::Lock;

const SHORT: Duration = Duration::from_millis(50);

/// The file in a child's working directory that makes the test below the
/// holder there, and the lock and the word it gives, both beside it.
const HOLD: &str = "hold-the-lock-until-killed";
const LOCK: &str = "x.lock";
const TAKEN: &str = "taken";

/// One test in two parts, as `homma_fixture::alone`'s own: started alone in a
/// child whose directory holds [`HOLD`], it takes the lock there, says so and
/// waits to be killed; otherwise it starts that child, finds the lock held,
/// kills the child and takes the lock at once.
#[test]
fn a_lock_whose_holder_was_killed_is_taken_at_once() {
    if Path::new(HOLD).exists() {
        let _held = Lock::take(LOCK.into(), SHORT, "child").expect("the child takes the lock");
        std::fs::write(TAKEN, "").expect("says so");
        std::thread::sleep(Duration::from_secs(120));
        return;
    }
    let dir = tempfile::tempdir().expect("a directory");
    std::fs::write(dir.path().join(HOLD), "").unwrap();
    let path = dir.path().join(LOCK);
    let mut child = Killed(
        homma_fixture::alone(
            module_path!(),
            "a_lock_whose_holder_was_killed_is_taken_at_once",
        )
        .current_dir(dir.path())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("the child starts"),
    );
    let start = Instant::now();
    while !dir.path().join(TAKEN).exists() {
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
    child.0.kill().expect("killed");
    child.0.wait().expect("reaped");
    assert!(path.exists(), "the file the dead holder leaves");
    Lock::take(path, Duration::ZERO, "a test").expect("taken at once");
}

/// A child killed and reaped however the test ends, so a failing assertion
/// leaves no holder running.
struct Killed(std::process::Child);

impl Drop for Killed {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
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

#[test]
fn a_lock_on_a_directory_not_there_makes_it_first() {
    let dir = tempfile::tempdir().expect("a directory");
    let place = dir.path().join("place");
    let made = std::cell::Cell::new(false);
    let taken = Lock::on_dir(&place, SHORT, "a test", || {
        made.set(true);
        std::fs::create_dir_all(&place).map_err(Into::into)
    });
    if cfg!(unix) {
        assert!(taken.is_ok(), "{:?}", taken.err());
        assert!(made.get() && place.is_dir());
    }
}

/// Off unix there is no lock on a directory: the run is refused, naming the
/// platform, before it makes anything.
#[cfg(not(unix))]
#[test]
fn off_unix_a_lock_on_a_directory_is_refused_before_anything_is_made() {
    let dir = tempfile::tempdir().expect("a directory");
    let place = dir.path().join("place");
    let made = std::cell::Cell::new(false);
    let err = Lock::on_dir(&place, SHORT, "a test", || {
        made.set(true);
        std::fs::create_dir_all(&place).map_err(Into::into)
    })
    .expect_err("refused");
    assert!(format!("{err:#}").contains(std::env::consts::OS), "{err:#}");
    assert!(!made.get() && !place.exists());
}
