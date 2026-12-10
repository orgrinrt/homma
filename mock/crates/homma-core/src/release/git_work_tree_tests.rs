//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! Where a directory lies, as git answers it: a work tree, no work tree, or git failing.

use std::fs;

use super::locate;
use crate::release::git::tests::repo;
use crate::release::git::{GitError, git};

// Mutation: a tree's paths taken from the directory asked from, or the common directory given as
// the tree's own, fails the subdirectory's root and the worktree's git directory.
#[test]
fn a_tree_and_a_linked_worktree_are_answered_by_their_root_and_both_git_directories() {
    let d = repo();
    fs::create_dir_all(d.path().join("sub")).unwrap();
    let main = locate(&d.path().join("sub")).unwrap().unwrap();
    let real = fs::canonicalize(d.path()).unwrap();
    assert_eq!(fs::canonicalize(main.root()).unwrap(), real);
    assert_eq!(main.git_dir(), main.common_dir());
    let parent = tempfile::tempdir().unwrap();
    let linked = parent.path().join("linked");
    git(d.path(), &[
        "worktree",
        "add",
        "-q",
        "-b",
        "linked",
        linked.to_str().unwrap(),
    ])
    .unwrap();
    let wt = locate(&linked).unwrap().unwrap();
    assert_eq!(
        fs::canonicalize(wt.root()).unwrap(),
        fs::canonicalize(&linked).unwrap()
    );
    assert_eq!(wt.common_dir(), main.common_dir());
    assert!(wt.git_dir().starts_with(wt.common_dir()), "{wt:?}");
    assert_ne!(wt.git_dir(), wt.common_dir());
}

// Mutation: an answer that errs where git says there is no repository, or where it answers `false`
// inside a git directory, fails each `None`.
#[test]
fn a_directory_in_no_repository_and_one_in_a_git_directory_lie_in_no_work_tree() {
    let plain = tempfile::tempdir().unwrap();
    assert_eq!(locate(plain.path()).unwrap(), None);
    let d = repo();
    assert_eq!(locate(&d.path().join(".git")).unwrap(), None);
}

// Mutation: any failure of git taken for no work tree answers none, which fails the error.
#[test]
fn git_failing_for_a_cause_of_its_own_is_an_error_and_never_no_work_tree() {
    let d = repo();
    let config = d.path().join(".git/config");
    let mut text = fs::read_to_string(&config).unwrap();
    text.push_str("\n[a section git does not read\n");
    fs::write(&config, text).unwrap();
    let got = locate(d.path());
    assert!(
        matches!(&got, Err(GitError::Failed { stderr, .. }) if stderr.contains("bad config")),
        "{got:?}"
    );
}

/// A repository with one linked worktree beside it, and the worktree's path.
fn with_worktree() -> (tempfile::TempDir, tempfile::TempDir, std::path::PathBuf) {
    let d = repo();
    let parent = tempfile::tempdir().unwrap();
    let linked = parent.path().join("linked");
    git(d.path(), &[
        "worktree",
        "add",
        "-q",
        "-b",
        "linked",
        linked.to_str().unwrap(),
    ])
    .unwrap();
    (d, parent, linked)
}

// Mutation: every line of git's that begins "not a git repository" taken for a directory in no
// repository answers none for a git file whose git directory is gone, which fails each error; an
// answer read from the exit alone fails the words.
#[test]
fn a_git_file_naming_a_git_directory_that_is_gone_is_an_error_and_never_no_repository() {
    // The clone's entry of the worktree taken out, as a prune leaves it.
    let (d, _parent, linked) = with_worktree();
    fs::remove_dir_all(d.path().join(".git/worktrees/linked")).unwrap();
    let got = locate(&linked);
    assert!(
        matches!(&got, Err(GitError::Failed { stderr, .. }) if stderr.contains("not a git repository:")),
        "{got:?}"
    );
    // The clone moved, so the worktree's git file names a directory that is not there.
    let (d, _parent, linked) = with_worktree();
    let moved = tempfile::tempdir().unwrap();
    fs::rename(d.path(), moved.path().join("moved")).unwrap();
    assert!(locate(&linked).is_err(), "{:?}", locate(&linked));
    // A git file that is no git file at all.
    let (_d, _parent, linked) = with_worktree();
    fs::write(linked.join(".git"), "not a git file\n").unwrap();
    assert!(locate(&linked).is_err());
}

// Mutation: git's line for a directory in no repository taken as the whole answer answers none for a
// directory whose own `.git` git does not read, which fails the error.
#[test]
fn a_git_directory_git_does_not_read_is_an_error_and_never_no_repository() {
    let d = repo();
    fs::rename(d.path().join(".git/HEAD"), d.path().join("HEAD.away")).unwrap();
    let got = locate(d.path());
    assert!(
        matches!(&got, Err(GitError::Failed { stderr, .. }) if stderr.contains(".git")),
        "{got:?}"
    );
    fs::create_dir_all(d.path().join("sub")).unwrap();
    assert!(locate(&d.path().join("sub")).is_err());
}

// Mutation: a list read from the worktrees git can still open leaves out the one whose git file is
// gone, which fails the assertion that it is listed.
#[test]
fn the_clone_lists_each_worktree_and_one_whose_git_file_is_gone() {
    let (d, _parent, linked) = with_worktree();
    fs::remove_file(linked.join(".git")).unwrap();
    let listed = super::listed(d.path()).unwrap();
    let real = |p: &std::path::Path| fs::canonicalize(p).unwrap();
    assert!(
        listed.iter().any(|p| real(p) == real(d.path())),
        "{listed:?}"
    );
    assert!(
        listed.iter().any(|p| real(p) == real(&linked)),
        "{listed:?}"
    );
}

// Mutation: git started in a directory that is not there is an error of its own, which a judge
// tells apart only before it asks; here it is an error and never no work tree.
#[test]
fn a_directory_that_is_not_there_is_an_error() {
    let d = tempfile::tempdir().unwrap();
    assert!(locate(&d.path().join("gone")).is_err());
}
