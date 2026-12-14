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

/// Every variable `git rev-parse --local-env-vars` prints, as the git on the
/// path prints them, asked by the test itself and not through homma's reader,
/// each with a value that names `other` or changes what a read of it answers.
fn every_local_variable(other: &Path) -> Vec<(String, String)> {
    let out = std::process::Command::new("git")
        .args(["rev-parse", "--local-env-vars"])
        .current_dir(std::env::temp_dir())
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let git = other.join(".git");
    let at = |p: &str| git.join(p).to_string_lossy().into_owned();
    let names: Vec<String> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect();
    for name in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_CONFIG_PARAMETERS",
        "GIT_CONFIG_COUNT",
    ] {
        assert!(names.iter().any(|n| n == name), "{name} in {names:?}");
    }
    names
        .into_iter()
        .map(|name| {
            let value = match name.as_str() {
                "GIT_WORK_TREE" => other.to_string_lossy().into_owned(),
                "GIT_INDEX_FILE" => at("index"),
                "GIT_OBJECT_DIRECTORY" | "GIT_ALTERNATE_OBJECT_DIRECTORIES" => at("objects"),
                "GIT_CONFIG" => at("config"),
                "GIT_CONFIG_PARAMETERS" => "'core.hookspath'='parameter-hooks'".to_string(),
                "GIT_CONFIG_COUNT" => "1".to_string(),
                "GIT_IMPLICIT_WORK_TREE" => "0".to_string(),
                "GIT_GRAFT_FILE" => at("info/grafts"),
                "GIT_NO_REPLACE_OBJECTS" => "1".to_string(),
                "GIT_REPLACE_REF_BASE" => "refs/other-replace/".to_string(),
                "GIT_PREFIX" => "other-prefix/".to_string(),
                "GIT_SHALLOW_FILE" => at("shallow"),
                _ => git.to_string_lossy().into_owned(),
            };
            (name, value)
        })
        .collect()
}

/// Set, through the test's own process, the variables git hands a hook of
/// `other`, and every other variable git names as local to a repository,
/// the object-directory ones among them.
///
/// # Safety
/// As for `OwnProcess::set_var`: every caller is a test that has started no
/// thread.
unsafe fn handed(own: &OwnProcess, other: &Path) {
    for (key, value) in a_hook_s_variables(other) {
        // SAFETY: the caller's promise above.
        unsafe { own.set_var(key, value) };
    }
    for (key, value) in every_local_variable(other) {
        // SAFETY: the caller's promise above.
        unsafe { own.set_var(key, value) };
    }
}

#[test]
fn a_read_through_the_git_library_answers_for_the_repository_named() {
    use crate::repo::{GixRepo, RepoOps, hooks_path_at};
    let Some(own) = own_process() else {
        return;
    };
    let ours = repo();
    let other = other();
    git(ours.path(), &["config", "core.hooksPath", "ours-hooks"]).unwrap();
    git(other.path(), &["config", "core.hooksPath", "other-hooks"]).unwrap();
    git(ours.path(), &["checkout", "-q", "-b", "ours-branch"]).unwrap();
    // A commit only the other repository's objects hold: found only through
    // an object directory a variable names.
    let theirs = gix::ObjectId::from_hex(head(other.path()).unwrap().as_bytes()).unwrap();
    let read = |p: &Path| {
        let opened = GixRepo::open(p).unwrap();
        let branches: Vec<(String, String)> = opened
            .branches()
            .unwrap()
            .into_iter()
            .map(|b| (b.name, b.head_commit))
            .collect();
        let status = opened.status().unwrap();
        let found = opened.handle().try_find_object(theirs).unwrap().is_some();
        (
            hooks_path_at(p),
            opened.current_branch().unwrap(),
            branches,
            status.is_clean,
            status.worktree_changes,
            found,
        )
    };
    let before = read(ours.path());
    assert!(
        !before.5,
        "the other repository's commit is no object of ours"
    );
    assert_eq!(before.0.as_deref(), Some("ours-hooks"));
    assert_eq!(before.1.as_deref(), Some("ours-branch"));
    // SAFETY: this test's own process, and the test has started no thread.
    unsafe { handed(&own, other.path()) };
    assert_eq!(read(ours.path()), before);
}

#[test]
fn a_read_through_the_git_library_reads_the_home_s_global_file_and_no_file_a_variable_names() {
    let Some(own) = own_process() else {
        return;
    };
    let ours = repo();
    let home = tempfile::tempdir().unwrap();
    let named = tempfile::tempdir().unwrap();
    std::fs::write(home.path().join(".gitconfig"), "[probe]\n\tglobal = home\n").unwrap();
    let global = named.path().join("global");
    let system = named.path().join("system");
    std::fs::write(&global, "[probe]\n\tglobal = variable\n\tnamed = global\n").unwrap();
    std::fs::write(&system, "[probe]\n\tsystem = variable\n").unwrap();
    // SAFETY: this test's own process, and the test has started no thread.
    unsafe {
        own.set_var("HOME", home.path());
        own.set_var("XDG_CONFIG_HOME", home.path().join("xdg"));
        own.set_var("GIT_CONFIG_GLOBAL", &global);
        own.set_var("GIT_CONFIG_SYSTEM", &system);
    }
    let library = crate::repo::gix_impl::open_named(ours.path()).unwrap();
    let read = |key: &str| library.config_snapshot().string(key).map(|v| v.to_string());
    assert_eq!(read("probe.global").as_deref(), Some("home"));
    assert_eq!(read("probe.named"), None);
    assert_eq!(read("probe.system"), None);
    // The control: git itself reads both files the variables name, in place
    // of the home's.
    let by_git = |key: &str| {
        let out = std::process::Command::new("git")
            .args(["config", "--get", key])
            .current_dir(ours.path())
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };
    assert_eq!(by_git("probe.global"), "variable");
    assert_eq!(by_git("probe.named"), "global");
    assert_eq!(by_git("probe.system"), "variable");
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
    // both are read as the directories they name, so the temporary directory
    // is compared in its canonical form, which is the one a link in its path
    // would change
    let canonical = ours.path().canonicalize().unwrap();
    assert!(before.0.starts_with(&canonical), "{before:?}");
    assert_eq!(before.1, Some(canonical.join("ours-hooks")));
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
