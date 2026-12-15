//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! Where git cannot list the variables it names as local to a repository, the
//! reader that clears them has nothing to clear, and a read that went on
//! without the list would reach whatever a hook's variables point at. Each test
//! runs in a process of its own, so the list is asked for there for the first
//! time after the test has set its world up: its two repositories are made by
//! plain git, which asks for no list, and the variable of the other is handed
//! only then.

use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;

use homma_fixture::{OwnProcess, own_process, script};

use super::*;

/// A repository made by a plain git, which reads no list of variables.
fn plain_repo() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let made = Command::new("git")
        .args(["init", "--quiet", "-b", "main"])
        .arg(d.path())
        .status()
        .unwrap();
    assert!(made.success(), "{made:?}");
    d
}

/// The path of the git the test's own path finds.
fn real_git() -> String {
    let out = Command::new("sh")
        .args(["-c", "command -v git"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

/// A directory whose `git` refuses to list the variables, with an exit of 3,
/// and is the real one for anything else.
fn refusing_git() -> tempfile::TempDir {
    let real = real_git();
    let d = tempfile::tempdir().unwrap();
    script(
        &d.path().join("git"),
        &format!(
            "#!/bin/sh\nif [ \"$1\" = rev-parse ] && [ \"$2\" = --local-env-vars ]; then\n  echo \
             refused >&2\n  exit 3\nfi\nexec '{real}' \"$@\"\n"
        ),
        0o755,
    );
    d
}

/// `first` ahead of every directory of `original`.
fn path_with(first: &Path, original: &OsStr) -> std::ffi::OsString {
    let mut dirs = vec![first.to_path_buf()];
    dirs.extend(std::env::split_paths(original));
    std::env::join_paths(dirs).unwrap()
}

/// The read each test makes: the git directory of the repository it names.
fn git_dir_of(ours: &Path) -> Result<sh::Output, sh::Spawn> {
    named(ours, &["rev-parse", "--git-dir"], &[], None)
}

/// A read of `ours` made with `path` as the process's path and `other`'s git
/// directory handed as `GIT_DIR`, then the same read with the path put back.
fn failed_then_whole(
    own: &OwnProcess,
    ours: &Path,
    other: &Path,
    path: &OsStr,
) -> (Result<sh::Output, sh::Spawn>, sh::Output) {
    let original = std::env::var_os("PATH").unwrap();
    // SAFETY: this test's own process, and the test has started no thread.
    unsafe {
        own.set_var("PATH", path);
        own.set_var("GIT_DIR", other.join(".git"));
    }
    let failed = git_dir_of(ours);
    // SAFETY: as above.
    unsafe { own.set_var("PATH", &original) };
    let whole = git_dir_of(ours).expect("git is on the path again");
    (failed, whole)
}

#[test]
fn a_list_git_exits_non_zero_on_is_an_error_of_the_read_and_no_variable_reaches_it() {
    let Some(own) = own_process() else {
        return;
    };
    let ours = plain_repo();
    let other = plain_repo();
    let bin = refusing_git();
    let original = std::env::var_os("PATH").unwrap();
    // SAFETY: this test's own process, and the test has started no thread.
    unsafe {
        own.set_var("PATH", path_with(bin.path(), &original));
        own.set_var("GIT_DIR", other.path().join(".git"));
    }
    let err = git_dir_of(ours.path())
        .expect_err("a read with no list of variables to clear is no read of the repository named");
    assert!(
        err.to_string().contains("rev-parse --local-env-vars"),
        "the error names the list it could not read: {err}"
    );
}

#[test]
fn a_list_that_failed_is_asked_again_by_the_next_read() {
    let Some(own) = own_process() else {
        return;
    };
    let ours = plain_repo();
    let other = plain_repo();
    let bin = refusing_git();
    let original = std::env::var_os("PATH").unwrap();
    let (_failed, whole) = failed_then_whole(
        &own,
        ours.path(),
        other.path(),
        &path_with(bin.path(), &original),
    );
    assert_eq!(
        whole.stdout.trim(),
        ".git",
        "the list is read again, and the read names its own repository"
    );
}

#[test]
fn a_git_that_cannot_be_started_is_an_error_of_the_read_and_is_asked_again() {
    let Some(own) = own_process() else {
        return;
    };
    let ours = plain_repo();
    let other = plain_repo();
    let empty = tempfile::tempdir().unwrap();
    let (failed, whole) =
        failed_then_whole(&own, ours.path(), other.path(), empty.path().as_os_str());
    assert!(failed.is_err(), "no git on the path is no read: {failed:?}");
    assert_eq!(
        whole.stdout.trim(),
        ".git",
        "the list is read again, and the read names its own repository"
    );
}
