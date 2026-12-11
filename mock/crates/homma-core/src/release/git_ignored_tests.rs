//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What git is asked of paths a writer would write: which of them it does not ignore.

use std::fs;

use crate::release::git::tests::repo;
use crate::release::git::*;

/// A repository whose tracked ignore file names the local settings file and the agents directory.
fn ignoring() -> tempfile::TempDir {
    let d = repo();
    fs::write(
        d.path().join(".gitignore"),
        "/.claude/settings.local.json\n/.claude/agents/\n",
    )
    .unwrap();
    commit_paths(d.path(), &[".gitignore"], "chore: ignore").unwrap();
    d
}

// Mutation: an answer taken from the file's existence, or one that reads no ignore file, names
// the ignored paths as not ignored before they exist.
#[test]
fn a_path_an_ignore_file_names_is_ignored_before_it_exists_and_one_it_does_not_is_not() {
    let d = ignoring();
    let asked = [
        ".claude/settings.local.json",
        ".claude/agents/",
        ".claude/agents/reviewer.md",
        ".claude/hooks/member--check.sh",
    ];
    let left = not_ignored(d.path(), &asked).unwrap().unwrap();
    assert_eq!(left, vec![".claude/hooks/member--check.sh".to_string()]);
}

// Mutation: a run that passes the index over (`--no-index`) answers the tracked file as ignored.
#[test]
fn a_tracked_path_under_an_ignored_pattern_is_answered_as_not_ignored() {
    let d = ignoring();
    fs::create_dir_all(d.path().join(".claude")).unwrap();
    fs::write(d.path().join(".claude/settings.local.json"), "{}").unwrap();
    git(d.path(), &["add", "-f", ".claude/settings.local.json"]).unwrap();
    let left = not_ignored(d.path(), &[".claude/settings.local.json"])
        .unwrap()
        .unwrap();
    assert_eq!(left, vec![".claude/settings.local.json".to_string()]);
}

// Mutation: an answer that reads the tree's ignore files alone leaves the line in the clone's
// exclude file out, and a path it names is answered as not ignored.
#[test]
fn a_line_in_the_clone_s_exclude_file_answers_for_the_tree() {
    let d = repo();
    let exclude = common_dir(d.path()).unwrap().join("info/exclude");
    fs::create_dir_all(exclude.parent().unwrap()).unwrap();
    fs::write(&exclude, "/homma.local.toml\n").unwrap();
    let left = not_ignored(d.path(), &["homma.local.toml", "other.toml"])
        .unwrap()
        .unwrap();
    assert_eq!(left, vec!["other.toml".to_string()]);
}

// Mutation: a directory that is no work tree answered by a list instead of by none.
#[test]
fn a_directory_that_is_no_work_tree_is_asked_nothing() {
    let d = tempfile::tempdir().unwrap();
    assert_eq!(
        not_ignored(d.path(), &[".claude/settings.local.json"]).unwrap(),
        None
    );
}

// Mutation: any failure of git taken for a directory that is no work tree answers none, and the
// writer that asked writes with nothing asked, which fails the assertion that it is an error.
#[test]
fn a_tree_where_git_fails_for_a_cause_of_its_own_is_an_error_and_not_no_work_tree() {
    let d = ignoring();
    let config = d.path().join(".git/config");
    let mut text = fs::read_to_string(&config).unwrap();
    text.push_str("\n[a section git does not read\n");
    fs::write(&config, text).unwrap();
    let asked = not_ignored(d.path(), &[".claude/settings.local.json"]);
    assert!(
        matches!(&asked, Err(GitError::Failed { stderr, .. }) if stderr.contains("bad config")),
        "{asked:?}"
    );
}

// Mutation: an empty list answered as no work tree, by none instead of an empty list, fails the
// assertion. Whether git is run for it cannot be told from the answer, since git answers an empty
// input with nothing and exit 1, so the test does not claim that.
#[test]
fn no_path_asked_is_no_path_left() {
    let d = ignoring();
    assert_eq!(not_ignored(d.path(), &[]).unwrap(), Some(Vec::new()));
}
