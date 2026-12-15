//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A step's `within`: its run and its check run from the clone of the repository it names, which
//! is cloned first as one the step's `repositories` names.

mod support;

use std::path::Path;

use support::repos::{fixture, remote, repository, state, table};
use support::seats::{put, run_git};
use support::start::{at, said};
use support::steps::{ran, step, wait};

/// The fixture: the repository `lib` at a remote of its own, read by the seat, and the step `a`
/// with the fields `fields` written after its program, `run` and the check `check` given.
fn within(lib: &Path, run: &str, fields: &str) -> tempfile::TempDir {
    let a = step("a", &["sh", "-c", run], fields);
    fixture(
        &table(),
        &format!("{}{}", repository("lib", lib, Some("lib")), a.1),
        &[("launching", "steps = [\"a\"]\nreads = [\"lib\"]")],
    )
}

/// The directory a program wrote with `pwd` into `file` under `root`, resolved.
fn wrote(root: &Path, file: &str) -> std::path::PathBuf {
    let text = std::fs::read_to_string(root.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
    std::path::PathBuf::from(text.trim())
        .canonicalize()
        .unwrap()
}

#[test]
fn a_step_within_a_repository_runs_and_checks_from_its_clone_which_is_cloned_first() {
    // Mutation: a step that runs from the root writes the root, not the clone's directory; one
    // that is not cloned first has no directory to run from and fails.
    let r = remote("lib", 1);
    let d = within(
        &r.path,
        "pwd > ../cwd-run",
        "within = \"lib\"\ncheck = [\"sh\", \"-c\", \"pwd > ../cwd-check; [ -e ../cwd-run ]\"]",
    );
    assert!(state(d.path(), "lib").is_none(), "no clone stands yet");
    let start = at(d.path(), "startup");
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert!(state(d.path(), "lib").is_some(), "the clone was made");
    let clone = d.path().join("lib").canonicalize().unwrap();
    assert_eq!(wrote(d.path(), "cwd-run"), clone);
    assert_eq!(wrote(d.path(), "cwd-check"), clone);
}

#[test]
fn a_relative_path_of_a_step_within_a_repository_is_found_from_its_clone() {
    // Mutation: a relative path joined to the root is not found there, so the check fails, the run
    // is made and `ran` is not empty.
    let r = remote("lib", 1);
    put(&r.path, "bin/ok.sh", "#!/bin/sh\necho ok > ../checked\n");
    let mut mode = std::fs::metadata(r.path.join("bin/ok.sh"))
        .unwrap()
        .permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut mode, 0o755);
    std::fs::set_permissions(r.path.join("bin/ok.sh"), mode).unwrap();
    run_git(&r.path, &["add", "bin/ok.sh"]);
    run_git(&r.path, &["commit", "-q", "-m", "the check"]);
    let d = within(
        &r.path,
        "echo run-a >> ../ran",
        "within = \"lib\"\ncheck = [\"bin/ok.sh\"]",
    );
    let start = at(d.path(), "startup");
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert!(
        d.path().join("checked").exists(),
        "the check ran from the clone"
    );
    assert!(
        ran(d.path()).is_empty(),
        "and found its thing: {:?}",
        ran(d.path())
    );
}

#[test]
fn a_step_whose_within_cannot_be_cloned_is_not_run() {
    // Mutation: a step run where its clone is missing, from the root since the clone's directory is
    // not there, writes `ran` into the test's own directory, which it names whole, so the write
    // lands there from any directory and nothing is written outside the test's directories.
    let seen = tempfile::tempdir().unwrap();
    let d = within(
        &support::repos::gone(),
        &format!("echo run-a >> {}/ran", seen.path().display()),
        "within = \"lib\"",
    );
    let start = at(d.path(), "startup");
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    let waited = wait(d.path());
    assert!(
        ran(seen.path()).is_empty(),
        "the step was not run: {}",
        said(&waited)
    );
    assert_eq!(waited.status.code(), Some(1), "{}", said(&waited));
    assert!(!d.path().join("lib").exists());
}
