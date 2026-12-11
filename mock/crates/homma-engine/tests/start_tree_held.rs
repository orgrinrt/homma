//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Which tree a start verb judges and what `held` says of it: each tree keeps its own start record
//! in its own git directory, the record names the digest of the binding record the start kept, and
//! the tree judged is the innermost one git resolves from the directory `CLAUDE_PROJECT_DIR` names
//! where it is set and from the working directory where not. Every run sets or unsets the variable
//! for its child process alone.

mod support;

use std::path::{Path, PathBuf};

use support::seats::{run_git, text};
use support::start::{at, run_in};
use support::steps::{ROLE, marks, wait, with_own};

/// `homma start held` over the content repository `root`, from `cwd`, `CLAUDE_PROJECT_DIR` naming
/// `project` where it is given.
fn held_from(root: &Path, cwd: &Path, project: Option<&Path>) -> std::process::Output {
    run_in(root, cwd, project, &["held"], "", &[])
}

/// Whether the calls pass for the tree judged from `cwd` and `project`.
fn passes(root: &Path, cwd: &Path, project: Option<&Path>) -> bool {
    let out = held_from(root, cwd, project);
    match out.status.code() {
        Some(0) => {
            assert_eq!(text(&out), "");
            true
        },
        Some(2) => false,
        _ => panic!("held: {}", text(&out)),
    }
}

/// The line `held` says for the tree judged from `cwd` and `project`.
fn says(root: &Path, cwd: &Path, project: Option<&Path>) -> String {
    let out = held_from(root, cwd, project);
    assert_eq!(out.status.code(), Some(2), "{}", text(&out));
    text(&out)
}

/// A start of `source` in the tree at `tree` as the host would run it, its steps waited for.
fn started(root: &Path, tree: &Path, vars: &[(&str, &str)]) {
    let out = run_in(root, tree, None, &[], "{\"source\":\"startup\"}", vars);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    let out = run_in(root, tree, None, &["wait"], "", vars);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
}

/// The fixture, started in its main tree, and a linked worktree made after, its path in a directory
/// of its own. The guard keeps the directory.
fn main_and_linked() -> (tempfile::TempDir, tempfile::TempDir, PathBuf) {
    let d = with_own(&[marks("a", "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    let parent = tempfile::tempdir().unwrap();
    let linked = parent.path().join("linked");
    run_git(d.path(), &[
        "worktree",
        "add",
        "-q",
        "-b",
        "linked",
        linked.to_str().unwrap(),
    ]);
    (d, parent, linked)
}

// Mutation: a record kept in the common git directory for every tree answers the worktree from the
// main tree's start, which fails the first assertion; a verb that reads the main tree's record
// whatever tree it is run in fails the second.
#[test]
fn a_tree_with_no_record_is_held() {
    let (d, _parent, linked) = main_and_linked();
    assert!(
        passes(d.path(), d.path(), None),
        "the main tree's start passed"
    );
    let said = says(d.path(), &linked, None);
    assert!(said.contains("no start ran"), "{said}");
    assert!(!linked.join(".git").is_dir());
}

// Mutation: a start in the worktree that writes the common record leaves the main tree's record
// changed, which fails the main tree's pass; one that writes it nowhere fails the worktree's.
#[test]
fn a_linked_worktree_from_before_the_move_is_held_until_a_start_there() {
    let (d, _parent, linked) = main_and_linked();
    assert!(
        !passes(d.path(), &linked, None),
        "held with the main tree's record passing"
    );
    started(d.path(), &linked, &[]);
    assert!(passes(d.path(), &linked, None), "a start there ends it");
    assert!(
        passes(d.path(), d.path(), None),
        "the main tree is as it was"
    );
    // A record each: the worktree's lies under its own git directory, under the common one.
    let own = run_git(&linked, &["rev-parse", "--absolute-git-dir"]);
    assert!(Path::new(own.trim()).join("homma/start.toml").is_file());
}

// Mutation: a digest that is never taken, or never compared, leaves the main tree passing after
// another tree bound the clone to another role, which fails the first assertion.
#[test]
fn a_bind_from_another_tree_holds_this_one() {
    let (d, _parent, linked) = main_and_linked();
    assert!(passes(d.path(), d.path(), None));
    started(d.path(), &linked, &[(ROLE, "reviewer")]);
    let said = says(d.path(), d.path(), None);
    assert!(said.contains("bound again"), "{said}");
    assert!(
        passes(d.path(), &linked, None),
        "the tree that bound passes"
    );
}

// Mutation: a bind that writes other bytes for the same seat, a time or a counter among them, makes
// the digest differ and leaves the main tree held, which fails the second assertion; a bind that is
// not made, so that the digest is not taken, fails the first.
#[test]
fn a_bind_of_the_same_seat_from_another_tree_leaves_the_bytes_equal_and_holds_nothing() {
    let (d, _parent, linked) = main_and_linked();
    let record = d.path().join(".git/homma/seat.toml");
    let before = std::fs::read(&record).unwrap();
    started(d.path(), &linked, &[(ROLE, "builder")]);
    assert_eq!(
        std::fs::read(&record).unwrap(),
        before,
        "the bytes are equal"
    );
    assert!(
        passes(d.path(), d.path(), None),
        "the main tree holds nothing"
    );
}

// Mutation: a `held` that never compares the digest of the binding record with the one the tree's
// record names leaves the main tree passing after the worktree bound the other role, which fails the
// first assertion.
#[test]
fn two_roles_hold_each_other_in_turn() {
    let (d, _parent, linked) = main_and_linked();
    started(d.path(), &linked, &[(ROLE, "reviewer")]);
    assert!(!passes(d.path(), d.path(), None), "the main tree is held");
    started(d.path(), d.path(), &[]);
    assert!(
        passes(d.path(), d.path(), None),
        "the main tree's start ends it"
    );
    assert!(
        !passes(d.path(), &linked, None),
        "the worktree is held in turn"
    );
    started(d.path(), &linked, &[(ROLE, "reviewer")]);
    assert!(passes(d.path(), &linked, None));
    assert!(!passes(d.path(), d.path(), None));
}

/// The fixture started in its main tree, and a linked worktree made inside the main tree's
/// directory, which holds no record.
fn inside() -> (tempfile::TempDir, PathBuf) {
    let d = with_own(&[marks("a", "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    let inner = d.path().join("inner");
    run_git(d.path(), &[
        "worktree",
        "add",
        "-q",
        "-b",
        "inner",
        inner.to_str().unwrap(),
    ]);
    (d, inner)
}

// Mutation: a verb that judges the tree of its working directory where the variable is set fails the
// first two assertions; one that judges the outer tree of the two fails the second and third; one
// that resolves the tree from the variable only by its first path component fails the fourth.
#[test]
fn the_tree_judged_is_the_innermost_one_from_the_project_directory_wherever_it_is_set() {
    let (d, inner) = inside();
    assert!(
        !passes(d.path(), d.path(), Some(&inner)),
        "the inner tree is judged, held"
    );
    assert!(
        passes(d.path(), &inner, Some(d.path())),
        "the main tree is judged, passing"
    );
    assert!(
        !passes(d.path(), d.path(), Some(&inner.join("registry"))),
        "a directory in it too"
    );
    assert!(passes(d.path(), &inner, Some(&d.path().join("registry"))));
}

// Mutation: a verb that judges the tree the config names, or the outer tree, fails the first
// assertion; one that takes the directory the process was started in rather than the working
// directory of the run fails the second.
#[test]
fn the_tree_judged_is_the_innermost_one_from_the_working_directory_where_it_is_unset() {
    let (d, inner) = inside();
    assert!(!passes(d.path(), &inner, None), "from the inner tree, held");
    assert!(
        !passes(d.path(), &inner.join("registry"), None),
        "from a directory in it"
    );
    assert!(
        passes(d.path(), d.path(), None),
        "from the main tree, passing"
    );
    assert!(passes(d.path(), &d.path().join("registry"), None));
}
