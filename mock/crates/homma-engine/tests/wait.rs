//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma wait` by the built engine, on locks, processes and files of the test's own.

#![cfg(unix)]

mod support;

use std::os::unix::process::CommandExt as _;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use support::minimal_config_toml;

/// `homma wait` with `args`, called in `here`.
fn wait(here: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(assert_cmd::cargo::cargo_bin("homma-engine"));
    command.current_dir(here).arg("wait").args(args);
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    command
}

/// A run's exit, what it printed on each stream, and how long it took.
struct Ran {
    code: Option<i32>,
    out:  String,
    err:  String,
    took: Duration,
}

fn ended(child: Child, since: Instant) -> Ran {
    let out = child.wait_with_output().unwrap();
    Ran {
        code: out.status.code(),
        out:  String::from_utf8(out.stdout).unwrap(),
        err:  String::from_utf8(out.stderr).unwrap(),
        took: since.elapsed(),
    }
}

fn run(here: &Path, args: &[&str]) -> Ran {
    let since = Instant::now();
    ended(wait(here, args).spawn().unwrap(), since)
}

/// That `ran` ended by the thing it waited on, with one line that begins as `says`, not before
/// `least` and long before its limit.
fn came(ran: &Ran, says: &str, least: Duration) {
    assert_eq!((ran.code, ran.err.as_str()), (Some(0), ""), "{}", ran.out);
    assert!(ran.out.starts_with(says), "{}", ran.out);
    assert_eq!(ran.out.lines().count(), 1, "{}", ran.out);
    assert!(ran.took >= least, "{:?}", ran.took);
    assert!(ran.took < Duration::from_secs(20), "{:?}", ran.took);
}

/// A manifest at `here` with `table` under `[wait]`.
fn manifest(here: &Path, table: &str) {
    let text = format!("{}\n[wait]\n{table}\n", minimal_config_toml());
    std::fs::write(here.join("homma.toml"), text).unwrap();
}

const A_WHILE: Duration = Duration::from_millis(700);

// Mutation that fails it: a wait that ends while the lock is held, or whose look the other takes for
// a holder at the end.
#[test]
fn two_waits_queued_on_a_lock_both_end_when_it_is_let_go() {
    let dir = tempfile::tempdir().unwrap();
    let held = std::fs::File::create(dir.path().join("lock")).unwrap();
    held.lock().unwrap();
    let since = Instant::now();
    let args = ["--lock", "lock", "--limit", "30"];
    let waiters = [(); 2].map(|()| wait(dir.path(), &args).spawn().unwrap());
    std::thread::sleep(A_WHILE);
    held.unlock().unwrap();
    for waiter in waiters {
        came(&ended(waiter, since), "lock is free after ", A_WHILE);
    }
    // a directory is locked as a file is
    std::fs::create_dir(dir.path().join("dir")).unwrap();
    let dir_held = std::fs::File::open(dir.path().join("dir")).unwrap();
    dir_held.lock().unwrap();
    let ran = run(dir.path(), &["--lock", "dir", "--limit", "0"]);
    assert_eq!(ran.code, Some(1), "{}", ran.out);
}

// Mutation that fails it: another kind of lock asked about than the one the shell's program takes.
#[cfg(target_os = "linux")]
#[test]
fn a_lock_the_shell_s_flock_holds_is_waited_on() {
    let dir = tempfile::tempdir().unwrap();
    let mut holder = Command::new("flock")
        .current_dir(dir.path())
        .args(["lock", "sh", "-c", "touch held; sleep 0.7"])
        .spawn()
        .unwrap();
    while !dir.path().join("held").exists() {
        std::thread::sleep(Duration::from_millis(10));
    }
    let ran = run(dir.path(), &["--lock", "lock", "--limit", "30"]);
    came(&ran, "lock is free after ", Duration::from_millis(300));
    holder.wait().unwrap();
}

// Mutation that fails it: no limit, a sleep that passes it, or the limit told as the thing having
// come.
#[test]
fn a_wait_ends_at_its_limit_and_says_what_it_was_still_waiting_on() {
    let dir = tempfile::tempdir().unwrap();
    // an interval longer than the limit
    manifest(dir.path(), "poll_millis = 60000");
    let held = std::fs::File::create(dir.path().join("lock")).unwrap();
    held.lock().unwrap();
    let mut sleeper = Command::new("sleep").arg("60").spawn().unwrap();
    let pid = sleeper.id().to_string();
    for (args, says) in [
        (
            &["--lock", "lock"][..],
            "homma: lock is still held after 1s\n".to_string(),
        ),
        (
            &["--pid", &pid],
            format!("homma: {pid} still runs after 1s\n"),
        ),
        (
            &["--file", "none"],
            "homma: none is not there after 1s\n".into(),
        ),
        (
            &["--file", "lock", "--gone"],
            "homma: lock is still there after 1s\n".into(),
        ),
    ] {
        let mut args = args.to_vec();
        args.extend(["--limit", "1"]);
        let ran = run(dir.path(), &args);
        assert_eq!((ran.code, ran.out.as_str()), (Some(1), ""), "{args:?}");
        assert_eq!(ran.err, says);
        assert!(ran.took >= Duration::from_secs(1), "{:?}", ran.took);
        assert!(ran.took < Duration::from_secs(20), "{:?}", ran.took);
    }
    sleeper.kill().unwrap();
    sleeper.wait().unwrap();
}

// Mutation that fails it: what came in the last sleep told as not come.
#[test]
fn what_comes_in_the_last_sleep_is_seen_at_the_limit() {
    let dir = tempfile::tempdir().unwrap();
    manifest(dir.path(), "poll_millis = 60000");
    let since = Instant::now();
    let waiter = wait(dir.path(), &["--file", "made", "--limit", "2"])
        .spawn()
        .unwrap();
    std::thread::sleep(A_WHILE);
    std::fs::write(dir.path().join("made"), "").unwrap();
    came(
        &ended(waiter, since),
        "made is there after 2s",
        Duration::from_secs(2),
    );
}

// Mutation that fails it: the limit of the manifest not read, or put over the flag's.
#[test]
fn the_limit_is_the_manifest_s_where_none_is_given() {
    let dir = tempfile::tempdir().unwrap();
    manifest(dir.path(), "limit_seconds = 1");
    let ran = run(dir.path(), &["--file", "none"]);
    let says = "homma: none is not there after 1s\n";
    assert_eq!((ran.code, ran.err.as_str()), (Some(1), says));
    let ran = run(dir.path(), &["--file", "none", "--limit", "0"]);
    let says = "homma: none is not there after 0s\n";
    assert_eq!((ran.code, ran.err.as_str()), (Some(1), says));
}

// Mutation that fails it: a process that ended and was not collected told as running, which its
// number says of it.
#[cfg(target_os = "linux")]
#[test]
fn a_process_is_waited_on_to_its_end_and_not_to_its_collection() {
    let dir = tempfile::tempdir().unwrap();
    // this process is its parent, and collects it only once the wait has ended
    let mut child = Command::new("sleep").arg("0.7").spawn().unwrap();
    let pid = child.id().to_string();
    let args = ["--pid", &pid, "--limit", "30"];
    let ran = run(dir.path(), &args);
    came(
        &ran,
        &format!("{pid} has ended after "),
        Duration::from_millis(400),
    );
    // and one that had ended before the wait began
    came(
        &run(dir.path(), &args),
        &format!("{pid} has ended after 0s"),
        Duration::ZERO,
    );
    child.wait().unwrap();
}

// Mutation that fails it: a slip of a path or a number told as a thing that came to its end.
#[test]
fn what_was_never_there_is_told_from_what_ended() {
    let dir = tempfile::tempdir().unwrap();
    let mut child = Command::new("true").spawn().unwrap();
    let pid = child.id().to_string();
    child.wait().unwrap();
    for (args, says) in [
        (
            &["--lock", "none"][..],
            "none is not there, so nobody holds it\n".to_string(),
        ),
        (
            &["--pid", &pid],
            format!("no process has the number {pid}\n"),
        ),
        (
            &["--file", "none", "--gone"],
            "none was not there\n".to_string(),
        ),
    ] {
        let ran = run(dir.path(), args);
        came(&ran, &says, Duration::ZERO);
        assert_eq!(ran.out, says);
    }
    assert!(!dir.path().join("none").exists(), "no lock file is made");
}

// Mutation that fails it: a process looked for by a command line that holds a word, which a waiter's
// own holds too.
#[test]
fn a_waiter_whose_words_hold_the_awaited_name_does_not_wait_on_itself() {
    let dir = tempfile::tempdir().unwrap();
    let name = "build-of-the-world";
    let mut awaited = Command::new("sleep").arg0(name).arg("0.7").spawn().unwrap();
    std::fs::write(dir.path().join(name), "").unwrap();
    let since = Instant::now();
    let pid = awaited.id().to_string();
    // each waiter's own command line holds the name, one as its program's and one as its path
    let on_the_process = wait(dir.path(), &["--pid", &pid, "--limit", "30"])
        .arg0(name)
        .spawn()
        .unwrap();
    let on_the_file = wait(dir.path(), &["--file", name, "--gone", "--limit", "30"])
        .spawn()
        .unwrap();
    awaited.wait().unwrap();
    std::fs::remove_file(dir.path().join(name)).unwrap();
    for (waiter, says) in [(on_the_process, pid.as_str()), (on_the_file, name)] {
        came(&ended(waiter, since), says, Duration::from_millis(400));
    }
    // a name is no process
    let ran = run(dir.path(), &["--pid", name]);
    assert_eq!((ran.code, ran.out.as_str()), (Some(2), ""));
    assert!(ran.err.contains("never by a name"), "{}", ran.err);
}

#[test]
fn a_file_is_waited_on_until_it_comes_and_until_it_goes() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("made");
    let since = Instant::now();
    let waiter = wait(dir.path(), &["--file", "made", "--limit", "30"])
        .spawn()
        .unwrap();
    std::thread::sleep(A_WHILE);
    std::fs::write(&file, "").unwrap();
    came(&ended(waiter, since), "made is there after ", A_WHILE);
    let since = Instant::now();
    let waiter = wait(dir.path(), &["--file", "made", "--gone", "--limit", "30"])
        .spawn()
        .unwrap();
    std::thread::sleep(A_WHILE);
    std::fs::remove_file(&file).unwrap();
    came(&ended(waiter, since), "made is gone after ", A_WHILE);
}

// Mutation that fails it: a lock made as a link told as gone while it stands, since what it leads to
// is not there.
#[test]
fn a_link_that_leads_nowhere_is_no_file_and_is_a_lock_that_stands() {
    let dir = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink("host:1234", dir.path().join("Singleton")).unwrap();
    let ran = run(dir.path(), &["--file", "Singleton", "--limit", "0"]);
    assert_eq!(ran.code, Some(1), "{}", ran.out);
    let ran = run(dir.path(), &[
        "--file",
        "Singleton",
        "--gone",
        "--limit",
        "0",
    ]);
    let says = "homma: Singleton is still there after 0s\n";
    assert_eq!((ran.code, ran.err.as_str()), (Some(1), says));
}

// Mutation that fails it: a pipe opened, which blocks until somebody writes to it, under no limit; or
// a thing that cannot be looked at told as not there.
#[test]
fn what_cannot_be_looked_at_is_refused_and_not_waited_on() {
    let dir = tempfile::tempdir().unwrap();
    let made = Command::new("mkfifo")
        .arg(dir.path().join("pipe"))
        .status()
        .unwrap();
    assert!(made.success());
    std::fs::write(dir.path().join("file"), "").unwrap();
    for (args, says) in [
        (
            &["--lock", "pipe"][..],
            "pipe is no file and no directory, so nothing locks it",
        ),
        (&["--lock", "file/under"], "looking for file/under"),
        (&["--file", "file/under"], "looking for file/under"),
        (
            &["--file", "file/under", "--gone"],
            "looking for file/under",
        ),
    ] {
        let ran = run(dir.path(), args);
        assert_eq!((ran.code, ran.out.as_str()), (Some(2), ""), "{args:?}");
        assert!(ran.err.contains(says), "{args:?}: {}", ran.err);
        assert!(ran.took < Duration::from_secs(20), "{:?}", ran.took);
    }
}

// Mutation that fails it: two things given and one waited on, or none and an exit of 0.
#[test]
fn a_wait_is_on_one_thing() {
    let dir = tempfile::tempdir().unwrap();
    for args in [
        &[][..],
        &["--limit", "1"],
        &["--gone"],
        &["--pid", "1", "--file", "a"],
        &["--lock", "a", "--file", "a"],
        &["--lock", "a", "--pid", "1"],
        &["--lock", "a", "--gone"],
        &["--pid", "0"],
        &["--pid=-1"],
        &["--file", "a", "--limit", "soon"],
    ] {
        let ran = run(dir.path(), args);
        assert_eq!(
            (ran.code, ran.out.as_str()),
            (Some(2), ""),
            "{args:?}: {}",
            ran.err
        );
        assert!(ran.err.starts_with("homma: "), "{args:?}: {}", ran.err);
    }
}

#[test]
fn a_wait_under_json_is_one_document_at_either_end() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("made"), "").unwrap();
    for (args, on, name, came, found, code) in [
        (&["--file", "made"][..], "file", "made", true, true, 0),
        (&["--file", "none"], "file", "none", false, true, 1),
        (
            &["--file", "made", "--gone"],
            "gone",
            "made",
            false,
            true,
            1,
        ),
        (&["--lock", "none"], "lock", "none", true, false, 0),
    ] {
        let out = Command::new(assert_cmd::cargo::cargo_bin("homma-engine"))
            .current_dir(dir.path())
            .args(["--output", "json", "wait", "--limit", "0"])
            .args(args)
            .output()
            .unwrap();
        assert_eq!(
            (out.status.code(), out.stderr.as_slice()),
            (Some(code), &b""[..])
        );
        let read: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(
            read,
            serde_json::json!({
                "on": on, "name": name, "came": came, "found": found, "seconds": 0,
            })
        );
    }
}
