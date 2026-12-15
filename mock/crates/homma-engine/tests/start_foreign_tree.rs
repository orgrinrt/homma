//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A verb of a start run in a tree whose common git directory is not the clone's: a repository
//! under the clone's root that is its own repository, one outside it, and a directory in no
//! repository at all. The start writes nothing there, no record, no agent file, no local settings,
//! and holds and refuses nothing.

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
/// working directory, each answered as it answers in a tree that is not the clone's and the trees
/// left as the listings were: the verbs of the host's hooks with exit 0, and the two that read the
/// record with exit 1, there being no record for the tree.
fn left_as_it_was(clone: &Path, foreign: &Path) {
    left_as_it_was_with(clone, foreign, &[]);
}

/// The same with `vars` set for each run.
fn left_as_it_was_with(clone: &Path, foreign: &Path, vars: &[(&str, &str)]) {
    let before = (listing(foreign), listing(clone));
    for (cwd, project) in [(clone, Some(foreign)), (foreign, None)] {
        for (args, payload, code) in [
            (vec![], "{\"source\":\"startup\"}", 0),
            (vec![], "{\"source\":\"resume\"}", 0),
            (vec!["held"], "", 0),
            (vec!["wait"], "", 0),
            (vec!["prompt", "--text"], "go", 0),
            (vec!["show"], "", 1),
            (vec!["field", "role"], "", 1),
        ] {
            let out = run_in(clone, cwd, project, &args, payload, vars);
            assert_eq!(out.status.code(), Some(code), "{args:?}: {}", said(&out));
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

// Mutation: a verb that takes a directory in no git work tree for an error, as the judging of the
// tree once did, exits 2 there, which holds every call of a session opened outside any repository
// and blocks every prompt of it.
#[test]
fn a_start_in_a_directory_in_no_repository_answers_as_in_another_repository() {
    let d = started();
    let nowhere = tempfile::tempdir().unwrap();
    left_as_it_was(d.path(), nowhere.path());
}

// Mutation: a judge that takes a directory in the clone's own git directory, or in a worktree's
// under it, for a worktree of the clone git does not read refuses it, which fails the exit of each
// verb: git answers that a git directory is no work tree, and nothing is asked there.
#[test]
fn a_directory_in_a_git_directory_of_the_clone_answers_as_in_no_work_tree() {
    let d = started();
    let parent = tempfile::tempdir().unwrap();
    let tree = parent.path().join("linked");
    run_git(d.path(), &[
        "worktree",
        "add",
        "-q",
        "-b",
        "linked",
        tree.to_str().unwrap(),
    ]);
    left_as_it_was(d.path(), &d.path().join(".git"));
    left_as_it_was(d.path(), &d.path().join(".git/worktrees/linked"));
}

// Mutation: a judge that walks the directories above for a `.git` and takes the one it finds for a
// repository git does not read refuses where git, stopped at the ceiling it was given, answers that
// the directory lies in no repository, which fails the exit of `held` and of the prompt verb.
#[test]
fn a_directory_below_a_ceiling_git_was_given_answers_as_in_no_repository() {
    let d = started();
    let outer = tempfile::tempdir().unwrap();
    repository(outer.path());
    let below = outer.path().join("below");
    std::fs::create_dir_all(&below).unwrap();
    let ceiling = outer.path().to_str().unwrap().to_string();
    left_as_it_was_with(d.path(), &below, &[("GIT_CEILING_DIRECTORIES", &ceiling)]);
}

// Mutation: as above for a `.git` above the directory that is no repository at all, which git passes
// over and answers no repository for: the walk refuses it.
#[test]
fn a_directory_below_a_stray_git_entry_answers_as_in_no_repository() {
    let d = started();
    let stray = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(stray.path().join(".git")).unwrap();
    let below = stray.path().join("below");
    std::fs::create_dir_all(&below).unwrap();
    left_as_it_was(d.path(), &below);
}
