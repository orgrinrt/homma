//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! Every git homma starts in a repository it names by its directory reaches
//! that repository and no other, whatever variables git handed the hook homma
//! runs in. Each test sets the variables of another repository in its own
//! process and asks again what it asked before.

use std::path::Path;

use homma_fixture::{OwnProcess, own_process};

use super::tests::repo;
use super::*;
use crate::release::history::{Matched, Orphan, retarget};
use crate::swap::{Swapped, swap_file};
use crate::testing::a_hook_s_variables;

/// A repository whose history is not `repo()`'s, which two made in one second
/// would share.
fn other() -> tempfile::TempDir {
    let d = repo();
    std::fs::write(d.path().join("o"), "o").unwrap();
    commit_paths(d.path(), &["o"], "feat: other").unwrap();
    d
}

/// Set, through the test's own process, the variables git hands a hook of
/// `other`.
///
/// # Safety
/// As for `OwnProcess::set_var`: every caller is a test that has started no
/// thread.
unsafe fn handed(own: &OwnProcess, other: &Path) {
    for (key, value) in a_hook_s_variables(other) {
        // SAFETY: the caller's promise above.
        unsafe { own.set_var(key, value) };
    }
}

#[test]
fn the_hooks_directory_and_path_are_read_from_the_repository_named() {
    let Some(own) = own_process() else {
        return;
    };
    let ours = repo();
    let other = other();
    git(ours.path(), &["config", "core.hooksPath", "ours-hooks"]).unwrap();
    git(other.path(), &["config", "core.hooksPath", "other-hooks"]).unwrap();
    let read = |p: &Path| {
        (
            crate::hooks::hooks_dir(p).unwrap(),
            crate::hooks::hooks_path(p).unwrap(),
        )
    };
    let before = read(ours.path());
    assert!(before.0.starts_with(ours.path()), "{before:?}");
    assert_eq!(before.1, Some(ours.path().join("ours-hooks")));
    // SAFETY: this test's own process, and the test has started no thread.
    unsafe { handed(&own, other.path()) };
    assert_eq!(read(ours.path()), before);
}

#[test]
fn the_paths_a_push_carries_are_read_from_the_repository_named() {
    let Some(own) = own_process() else {
        return;
    };
    let ours = repo();
    let other = other();
    let o = ours.path();
    let first = head(o).unwrap();
    std::fs::write(o.join("b"), "b").unwrap();
    commit_paths(o, &["b"], "feat: second").unwrap();
    let tip = head(o).unwrap();
    let zero = "0".repeat(40);
    let stdin = format!(
        "refs/heads/main {tip} refs/heads/main {first}\nrefs/heads/new {tip} refs/heads/new {zero}\n"
    );
    let before = crate::hooks::touched(o, "pre-push", &stdin).unwrap();
    assert_eq!(before, ["b", "a"]);
    // SAFETY: this test's own process, and the test has started no thread.
    unsafe { handed(&own, other.path()) };
    assert_eq!(
        crate::hooks::touched(o, "pre-push", &stdin).unwrap(),
        before
    );
}

#[test]
fn a_milestone_read_answers_for_the_repository_named() {
    let Some(own) = own_process() else {
        return;
    };
    let ours = repo();
    let other = other();
    let read = || {
        crate::milestone::git_status(ours.path(), &["log", "--format=%H %s"])
            .unwrap()
            .stdout
    };
    let before = read();
    // SAFETY: this test's own process, and the test has started no thread.
    unsafe { handed(&own, other.path()) };
    assert_eq!(read(), before);
}

#[test]
fn a_swap_writes_and_pushes_from_the_repository_named() {
    let Some(own) = own_process() else {
        return;
    };
    let ours = repo();
    let other = other();
    let remote = tempfile::tempdir().unwrap();
    git(remote.path(), &["init", "--quiet", "--bare", "-b", "main"]).unwrap();
    let o = ours.path();
    let url = remote.path().to_string_lossy().into_owned();
    git(o, &["remote", "add", "origin", &url]).unwrap();
    git(o, &["push", "--quiet", "origin", "main"]).unwrap();
    let base = head(o).unwrap();
    // SAFETY: this test's own process, and the test has started no thread.
    unsafe { handed(&own, other.path()) };
    let swapped = swap_file(o, "origin", "main", &base, "f", Some("x\n"), "feat: f").unwrap();
    let Swapped::Landed(commit) = swapped else {
        panic!("nothing else moved the branch");
    };
    assert_eq!(sha(remote.path(), "main").unwrap(), commit);
    assert_eq!(show(o, &commit, "f").unwrap().as_deref(), Some("x\n"));
}

#[test]
fn a_tag_is_moved_in_the_repository_named() {
    let Some(own) = own_process() else {
        return;
    };
    let ours = repo();
    let other = other();
    let o = ours.path();
    git(o, &["tag", "-a", "v1", "-m", "v1"]).unwrap();
    let old = head(o).unwrap();
    std::fs::write(o.join("b"), "b").unwrap();
    commit_paths(o, &["b"], "feat: second").unwrap();
    let new = head(o).unwrap();
    let orphan = Orphan {
        tag:        "v1".into(),
        old_sha:    old[.. 9].to_string(),
        tree:       String::new(),
        candidates: vec![new[.. 9].to_string()],
        held_by:    vec![],
        matched:    Matched::Tree,
    };
    // SAFETY: this test's own process, and the test has started no thread.
    unsafe { handed(&own, other.path()) };
    retarget(o, &orphan, "now").unwrap();
    assert_eq!(tag_target(o, "v1").unwrap(), new);
}
