//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A verb of a start where git cannot say which tree it runs in: git failing in the clone's own
//! tree for a cause of its own, a configuration it does not read, and a directory the project
//! variable names that is gone. Neither is a tree of another repository or a directory in no
//! repository: no start can write its record there, so none passes, and the session's calls are
//! held with a line naming the cause.

mod support;

use std::path::Path;

use support::start::{at, listing, run_in, said, with_agent_classes};
use support::steps::{step, wait, with_own};

/// The fixture with its first start made in the clone and passed.
fn started() -> tempfile::TempDir {
    let d = with_own(&[step("a", &["true"], "")]);
    with_agent_classes(d.path());
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    assert_eq!(
        run_in(d.path(), d.path(), None, &["held"], "", &[])
            .status
            .code(),
        Some(0)
    );
    d
}

/// The clone at `root` given a line its git does not read.
fn broken(root: &Path) {
    let config = root.join(".git/config");
    let mut text = std::fs::read_to_string(&config).unwrap();
    text.push_str("\n[a section git does not read\n");
    std::fs::write(config, text).unwrap();
}

/// What a run printed on its output.
fn out(o: &std::process::Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

// Mutation: a judge that takes any failure of git for a directory in no repository answers none,
// and `held` passes the calls with exit 0 and a start exits 0 having written nothing, which fails
// the first and the third assertion of each run; the line naming git's failure is the second.
#[test]
fn where_git_fails_in_the_clone_s_own_tree_the_calls_are_held_and_no_start_passes() {
    let d = started();
    let clone = d.path();
    broken(clone);
    let before = listing(clone);
    let elsewhere = tempfile::tempdir().unwrap();
    for (cwd, project) in [(clone, None), (elsewhere.path(), Some(clone))] {
        let held = run_in(clone, cwd, project, &["held"], "", &[]);
        assert_eq!(held.status.code(), Some(2), "held: {}", said(&held));
        assert!(
            out(&held).starts_with("the calls are held:") && out(&held).contains("bad config"),
            "held names git's failure on its line: {}",
            said(&held)
        );
        for payload in ["{\"source\":\"startup\"}", "{\"source\":\"resume\"}"] {
            let start = run_in(clone, cwd, project, &[], payload, &[]);
            assert_ne!(start.status.code(), Some(0), "{payload}: {}", said(&start));
            assert!(
                said(&start).contains("bad config"),
                "{payload}: {}",
                said(&start)
            );
        }
        let waited = run_in(clone, cwd, project, &["wait"], "", &[]);
        assert_eq!(waited.status.code(), Some(2), "wait: {}", said(&waited));
    }
    assert!(listing(clone) == before, "a verb wrote in the clone");
}

// Mutation: a judge that hands git a directory that is not there says git could not be run, which
// fails the assertion that the line names the variable and the directory.
#[test]
fn a_project_directory_that_is_gone_holds_the_calls_and_is_named() {
    let d = started();
    let clone = d.path();
    let gone = clone.join("gone");
    let before = listing(clone);
    let held = run_in(clone, clone, Some(&gone), &["held"], "", &[]);
    assert_eq!(held.status.code(), Some(2), "held: {}", said(&held));
    let line = out(&held);
    assert!(
        line.starts_with("the calls are held:")
            && line.contains("CLAUDE_PROJECT_DIR")
            && line.contains(&gone.display().to_string()),
        "held names the variable and the directory: {}",
        said(&held)
    );
    let start = run_in(
        clone,
        clone,
        Some(&gone),
        &[],
        "{\"source\":\"startup\"}",
        &[],
    );
    assert_ne!(start.status.code(), Some(0), "{}", said(&start));
    assert!(
        said(&start).contains("CLAUDE_PROJECT_DIR"),
        "{}",
        said(&start)
    );
    assert!(listing(clone) == before, "a verb wrote in the clone");
}
