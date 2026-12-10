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

// Mutation: git started in a directory that is not there is an error of its own, which a judge
// tells apart only before it asks; here it is an error and never no work tree.
#[test]
fn a_directory_that_is_not_there_is_an_error() {
    let d = tempfile::tempdir().unwrap();
    assert!(locate(&d.path().join("gone")).is_err());
}
