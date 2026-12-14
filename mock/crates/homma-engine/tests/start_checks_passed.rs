//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The record of checks passed: a check row with `inputs` whose pass is kept and whose check is not
//! run again while everything the pass rests on is as it was. Every file the tests make is given a
//! fixed time in the past, so none is read as changed within the tick of the record's write unless
//! a test says so.

#![cfg(target_os = "linux")]

mod support;

use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use support::seats::run_git;
use support::start::{record, run, said};
use support::steps::{check_row, held, wait, with_own};
use support::surface::edit;

/// A time long before any run of a test.
fn long_ago() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(1_700_000_000)
}

/// A time long after any run of a test.
fn long_after() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(4_000_000_000)
}

/// `path`, a file or a directory, given the modification time `at`.
fn stamp(path: &Path, at: SystemTime) {
    std::fs::File::open(path).unwrap().set_modified(at).unwrap();
}

/// A file `rel` under `root` holding `body`, given a time long ago.
fn file(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, body).unwrap();
    stamp(&path, long_ago());
}

/// A script `rel` under `root` that adds a line to `checks`, executable, given a time long ago.
fn tool(root: &Path, rel: &str, extra: &str) {
    file(root, rel, &format!("#!/bin/sh\necho c >> checks\n{extra}"));
    let path = root.join(rel);
    let mut mode = std::fs::metadata(&path).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut mode, 0o755);
    std::fs::set_permissions(&path, mode).unwrap();
    stamp(&path, long_ago());
}

/// The inputs of the first fixture: a file, a directory with a file and a subdirectory with one, a
/// path nothing is at, and a link to a file that is no input of its own.
const INPUTS: &str = "inputs = [\"in.txt\", \"dir\", \"later.txt\", \"lnk\"]\nlimit = 100";

/// The fixture whose check row `a` appends a line to `checks`, reads nothing and passes, with
/// every input of [`INPUTS`] made.
fn fixture() -> tempfile::TempDir {
    let d = with_own(&[check_row("a", &["sh", "-c", "echo c >> checks"], INPUTS)]);
    let root = d.path();
    file(root, "in.txt", "one");
    file(root, "target.txt", "target");
    file(root, "dir/a.txt", "a");
    file(root, "dir/sub/b.txt", "b");
    std::os::unix::fs::symlink("target.txt", root.join("lnk")).unwrap();
    stamp(&root.join("dir/sub"), long_ago());
    stamp(&root.join("dir"), long_ago());
    d
}

/// The fixture whose check row `a` runs the program `tool`, found on the path a start is given, over
/// the one input `in.txt`; `bin1/tool` and `bin2/tool` are made.
fn fixture_tool() -> tempfile::TempDir {
    let d = with_own(&[check_row("a", &["tool"], "inputs = [\"in.txt\"]")]);
    file(d.path(), "in.txt", "one");
    tool(d.path(), "bin1/tool", "");
    tool(d.path(), "bin2/tool", "");
    d
}

/// A path of `dirs` under `root`, then the system's own, as the path a start is given.
fn path_of(root: &Path, dirs: &[&str]) -> String {
    let mut all: Vec<String> = dirs
        .iter()
        .map(|d| root.join(d).to_string_lossy().into_owned())
        .collect();
    all.push("/usr/bin:/bin".to_string());
    all.join(":")
}

/// A start of the source `startup` with `vars`, and the exit of the wait for its steps.
fn started(root: &Path, vars: &[(&str, &str)]) -> i32 {
    let start = run(root, &[], "{\"source\":\"startup\"}", vars);
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    wait(root).status.code().unwrap()
}

/// How many times the check ran, by the lines it wrote.
fn checks(root: &Path) -> usize {
    std::fs::read_to_string(root.join("checks")).map_or(0, |t| t.lines().count())
}

/// Whether the record marks the step `a` with the flag `key`.
fn marked(root: &Path, key: &str) -> bool {
    record(root)
        .and_then(|r| r.get("steps").and_then(|s| s.as_array().cloned()))
        .and_then(|steps| {
            steps
                .into_iter()
                .find(|s| s.get("id").and_then(|i| i.as_str()) == Some("a"))
        })
        .and_then(|s| s.get(key).and_then(toml::Value::as_bool))
        .unwrap_or(false)
}

#[test]
fn checks_passed_a_second_start_makes_no_check_and_records_it_cached() {
    // Mutation: a pass never kept, or a kept pass never read, runs the check at the second start;
    // a cached step not recorded `cached` or not `current` fails the two marks.
    let d = fixture();
    assert_eq!(started(d.path(), &[]), 0);
    assert_eq!(checks(d.path()), 1);
    assert!(marked(d.path(), "current") && !marked(d.path(), "cached"));
    assert_eq!(started(d.path(), &[]), 0);
    assert_eq!(checks(d.path()), 1, "the check was not made again");
    assert!(marked(d.path(), "current") && marked(d.path(), "cached"));
    assert_eq!(held(d.path()).status.code(), Some(0));
}

#[test]
fn checks_passed_a_step_with_no_inputs_runs_its_check_at_every_start() {
    // Mutation: a check kept with no inputs to rest on runs once.
    let d = with_own(&[check_row("a", &["sh", "-c", "echo c >> checks"], "")]);
    assert_eq!(started(d.path(), &[]), 0);
    assert_eq!(started(d.path(), &[]), 0);
    assert_eq!(checks(d.path()), 2);
    assert!(!marked(d.path(), "cached"));
}

/// A case of a change to what a pass rests on: what it is and the change made to the tree.
type Change<'a> = (&'a str, fn(&Path));

#[test]
fn checks_passed_each_change_to_what_a_pass_rests_on_runs_the_check_again() {
    // Mutation: any one of the entries left out of what a pass rests on, or an entry compared by
    // its name alone, leaves the count of its case at one. The control is the case of no change,
    // which holds the count at one.
    let cases: [Change<'_>; 8] = [
        ("no change", |_| {}),
        ("a file changed", |r| {
            std::fs::write(r.join("in.txt"), "two!").unwrap()
        }),
        ("a file added to the directory", |r| {
            file(r, "dir/new.txt", "n")
        }),
        ("a file under a subdirectory changed", |r| {
            std::fs::write(r.join("dir/sub/b.txt"), "changed").unwrap();
        }),
        ("an input not there coming to be", |r| {
            file(r, "later.txt", "now")
        }),
        ("a link's target changed", |r| {
            std::fs::remove_file(r.join("lnk")).unwrap();
            std::os::unix::fs::symlink("in.txt", r.join("lnk")).unwrap();
        }),
        ("the row changed in a layer", |r| {
            edit(r, "registry/classes.toml", "limit = 100", "limit = 101");
            run_git(r, &["commit", "-qam", "the row"]);
        }),
        ("the engine's revision changed", |r| {
            let at = r.join(".git/homma/checks-passed.toml");
            let text = std::fs::read_to_string(&at).unwrap();
            let engine = text.lines().find(|l| l.starts_with("engine = ")).unwrap();
            std::fs::write(&at, text.replace(engine, "engine = \"another\"")).unwrap();
        }),
    ];
    let mut wrong = Vec::new();
    for (name, change) in cases {
        let d = fixture();
        assert_eq!(started(d.path(), &[]), 0, "{name}");
        change(d.path());
        assert_eq!(started(d.path(), &[]), 0, "{name}");
        let expected = if name == "no change" { 1 } else { 2 };
        if checks(d.path()) != expected {
            wrong.push(format!("{name}: {} runs of the check", checks(d.path())));
        }
    }
    assert!(
        wrong.is_empty(),
        "cases that held the wrong count: {wrong:?}"
    );
}

#[test]
fn checks_passed_a_link_is_held_as_the_link_and_the_file_it_names_is_not_followed() {
    // Mutation: an input that is a link followed reads the target's size and time, and the change
    // of the target's bytes runs the check again.
    let d = fixture();
    assert_eq!(started(d.path(), &[]), 0);
    std::fs::write(d.path().join("target.txt"), "the target, changed").unwrap();
    assert_eq!(started(d.path(), &[]), 0);
    assert_eq!(checks(d.path()), 1, "the target of a link is no input");
}

#[test]
fn checks_passed_a_file_not_older_than_the_records_write_runs_the_check_again() {
    // Mutation: a pass whose inputs include a file as new as the record's own write is kept and
    // read as held, and the check is not run at the second start.
    let d = fixture();
    stamp(&d.path().join("in.txt"), long_after());
    assert_eq!(started(d.path(), &[]), 0);
    assert_eq!(started(d.path(), &[]), 0);
    assert_eq!(checks(d.path()), 2);
}

#[test]
fn checks_passed_the_checks_program_file_and_the_path_it_was_found_at_are_held() {
    // Mutation: a program left out of what a pass rests on, or held by its name alone, leaves the
    // count at one after either change.
    let d = fixture_tool();
    let root = d.path();
    let with = |dirs: &[&str]| path_of(root, dirs);
    let first = with(&["bin1", "bin2"]);
    assert_eq!(started(root, &[("PATH", &first)]), 0);
    assert_eq!(started(root, &[("PATH", &first)]), 0);
    assert_eq!(checks(root), 1, "the control: nothing changed");
    // Another program of its name put earlier on the path.
    let second = with(&["bin2", "bin1"]);
    assert_eq!(started(root, &[("PATH", &second)]), 0);
    assert_eq!(
        checks(root),
        2,
        "another program of its name earlier on the path"
    );
    // The program file itself changed.
    std::fs::write(
        root.join("bin2/tool"),
        "#!/bin/sh\necho c >> checks\n# changed\n",
    )
    .unwrap();
    assert_eq!(started(root, &[("PATH", &second)]), 0);
    assert_eq!(checks(root), 3, "the check's own program file changed");
}

#[test]
fn checks_passed_only_a_pass_is_kept_and_a_check_that_failed_runs_again() {
    // Mutation: a failed check that leaves the step in the record leaves an entry that the input's
    // return to its old state reads as held, and the check is not run at the third start.
    let d = with_own(&[check_row(
        "a",
        &["sh", "-c", "echo c >> checks; [ -e flag ]"],
        "inputs = [\"in.txt\"]",
    )]);
    let root = d.path();
    file(root, "in.txt", "one");
    file(root, "flag", "");
    assert_eq!(started(root, &[]), 0);
    assert_eq!(checks(root), 1);
    // The input changes and the check fails.
    std::fs::remove_file(root.join("flag")).unwrap();
    std::fs::write(root.join("in.txt"), "changed").unwrap();
    assert_eq!(started(root, &[]), 1);
    assert_eq!(checks(root), 2);
    // The input is put back as it was, by its bytes and its time, and the check fails again.
    std::fs::write(root.join("in.txt"), "one").unwrap();
    stamp(&root.join("in.txt"), long_ago());
    assert_eq!(started(root, &[]), 1);
    assert_eq!(checks(root), 3, "the failed pass was not kept");
}
