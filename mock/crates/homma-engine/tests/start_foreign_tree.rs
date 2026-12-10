//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A verb of a start run in a tree whose common git directory is not the clone's: a repository
//! under the clone's root that is its own repository, and one outside it. The start writes nothing
//! there, no record, no agent file, no local settings, and holds and refuses nothing.

mod support;

use std::path::Path;

use support::seats::{put, run_git};
use support::start::{at, listing, run_in, said, with_agent_classes};
use support::steps::{step, wait, with_own};

/// The fixture with its first start made in the clone.
fn started() -> tempfile::TempDir {
    let d = with_own(&[step("a", &["true"], "")]);
    with_agent_classes(d.path());
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    d
}

/// A repository of its own at `dir`, one file committed.
fn repository(dir: &Path) {
    put(dir, "README", "a repository of its own\n");
    run_git(dir, &["init", "-q"]);
    run_git(dir, &["add", "README"]);
    run_git(dir, &["commit", "-q", "-m", "a file"]);
}

/// Every verb of a start run from `foreign` as the host runs it, by the project directory and by the
/// working directory, each answered with exit 0 and the trees left as the listings were.
fn left_as_it_was(clone: &Path, foreign: &Path) {
    let before = (listing(foreign), listing(clone));
    for (cwd, project) in [(clone, Some(foreign)), (foreign, None)] {
        for (args, payload) in [
            (vec![], "{\"source\":\"startup\"}"),
            (vec![], "{\"source\":\"resume\"}"),
            (vec!["held"], ""),
            (vec!["wait"], ""),
            (vec!["prompt", "--text"], "go"),
        ] {
            let out = run_in(clone, cwd, project, &args, payload, &[]);
            assert_eq!(out.status.code(), Some(0), "{args:?}: {}", said(&out));
        }
    }
    assert_eq!(listing(foreign), before.0, "the foreign tree is as it was");
    assert_eq!(listing(clone), before.1, "the clone is as it was");
}

// Mutation: a start that judges the innermost tree whatever repository it is writes the record, the
// agent files and the local settings into the member, which fails the listing of it.
#[test]
fn a_start_in_a_repository_under_the_clone_writes_nothing_there() {
    let d = started();
    let member = d.path().join("member");
    repository(&member);
    put(d.path(), ".git/info/exclude", "/member/\n");
    left_as_it_was(d.path(), &member);
}

// Mutation: a start that judges the tree its project directory lies in whatever repository that is
// writes a record into the git directory of the other repository, which fails the listing of it.
#[test]
fn a_start_in_a_repository_outside_the_clone_writes_nothing_there() {
    let d = started();
    let other = tempfile::tempdir().unwrap();
    repository(other.path());
    left_as_it_was(d.path(), other.path());
}
