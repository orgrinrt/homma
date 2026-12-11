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

/// A linked worktree of the clone at `clone`, beside it, started once as the host starts it.
fn worktree_started(clone: &Path) -> (tempfile::TempDir, std::path::PathBuf) {
    let parent = tempfile::tempdir().unwrap();
    let tree = parent.path().join("linked");
    support::seats::run_git(clone, &[
        "worktree",
        "add",
        "-q",
        "-b",
        "linked",
        tree.to_str().unwrap(),
    ]);
    let out = run_in(clone, &tree, None, &[], "{\"source\":\"startup\"}", &[]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(
        run_in(clone, &tree, None, &["wait"], "", &[]).status.code(),
        Some(0)
    );
    assert_eq!(
        run_in(clone, &tree, None, &["held"], "", &[]).status.code(),
        Some(0)
    );
    (parent, tree)
}

/// `held` and a start run as the host runs them from `tree` over the clone `root`, by the project
/// directory and by the working directory: the calls held with a line holding `words`, no start
/// passing, and nothing of `tree` written.
fn held_and_nothing_written(root: &Path, tree: &Path, words: &str) {
    let before = listing(tree);
    let elsewhere = tempfile::tempdir().unwrap();
    for (cwd, project) in [(tree, None), (elsewhere.path(), Some(tree))] {
        let held = run_in(root, cwd, project, &["held"], "", &[]);
        assert_eq!(held.status.code(), Some(2), "held: {}", said(&held));
        assert!(
            out(&held).starts_with("the calls are held:") && out(&held).contains(words),
            "held names the cause: {}",
            said(&held)
        );
        let start = run_in(root, cwd, project, &[], "{\"source\":\"resume\"}", &[]);
        assert_ne!(start.status.code(), Some(0), "{}", said(&start));
    }
    assert!(
        listing(tree) == before,
        "a verb wrote in {}",
        tree.display()
    );
}

// Mutation: a judge that takes every line of git's beginning "not a git repository" for a directory
// in no repository passes the calls of a worktree whose entry in the clone is gone, which fails the
// exit of `held`.
#[test]
fn a_worktree_whose_git_file_names_an_entry_the_clone_no_longer_has_has_its_calls_held() {
    let d = started();
    let (_parent, tree) = worktree_started(d.path());
    let entry = d.path().join(".git/worktrees/linked");
    std::fs::rename(&entry, d.path().join("entry.away")).unwrap();
    held_and_nothing_written(d.path(), &tree, "not a git repository:");
}

// Mutation: a judge that takes git's answer from the worktree alone, where its git file is gone and
// git finds no repository, judges it a directory in no repository and passes its calls, which fails
// the exit of `held`.
#[test]
fn a_worktree_whose_git_file_is_gone_has_its_calls_held() {
    let d = started();
    let (_parent, tree) = worktree_started(d.path());
    std::fs::remove_file(tree.join(".git")).unwrap();
    held_and_nothing_written(d.path(), &tree, "worktree of the clone");
}

// Mutation: a judge that locates the project directory before the clone, and takes git's line for a
// search that found no repository as no repository, passes the calls of a clone whose `.git` lost its
// `HEAD`, which fails the exit of `held`.
#[test]
fn a_clone_whose_git_directory_git_does_not_read_has_its_calls_held() {
    let d = started();
    std::fs::rename(d.path().join(".git/HEAD"), d.path().join("HEAD.away")).unwrap();
    held_and_nothing_written(d.path(), d.path(), "does not read it as a repository");
}

// Mutation: as above for a worktree run by its own manifest after the clone it hangs off moved, its
// git file naming a git directory that is gone: the calls pass and a start exits 0 writing nothing.
#[test]
fn a_worktree_run_by_its_own_manifest_after_its_clone_moved_has_its_calls_held() {
    let d = started();
    let (_parent, tree) = worktree_started(d.path());
    let moved = tempfile::tempdir().unwrap();
    std::fs::rename(d.path(), moved.path().join("moved")).unwrap();
    // The host's config directory of a run by this manifest, made before the listing is taken.
    std::fs::create_dir_all(support::surface::config(&tree)).unwrap();
    held_and_nothing_written(&tree, &tree, "not a git repository:");
}

/// `held` and the two starts run from the clone `root` by the working directory and by the project
/// directory with `vars` set: the calls held with a line holding `words`, no start passing, and
/// nothing of the clone written.
fn held_under(root: &Path, vars: &[(&str, &str)], words: &str) {
    let before = listing(root);
    let elsewhere = tempfile::tempdir().unwrap();
    for (cwd, project) in [(root, None), (elsewhere.path(), Some(root))] {
        let held = run_in(root, cwd, project, &["held"], "", vars);
        assert_eq!(held.status.code(), Some(2), "held: {}", said(&held));
        assert!(
            out(&held).starts_with("the calls are held:") && out(&held).contains(words),
            "held names the cause: {}",
            said(&held)
        );
        for payload in ["{\"source\":\"startup\"}", "{\"source\":\"resume\"}"] {
            let start = run_in(root, cwd, project, &[], payload, vars);
            assert_ne!(start.status.code(), Some(0), "{payload}: {}", said(&start));
        }
    }
    assert!(listing(root) == before, "a verb wrote in the clone");
}

// Mutation: a judge that takes any failure of git for a directory in no repository says the clone
// lies in no work tree, which is not so, and fails the words of `held`'s line; with the clone
// located after the project directory as well it passes the calls. Git's own tests stand for
// another owner by the variable set here, which homma's reader of git hands on.
#[test]
fn an_ownership_git_does_not_trust_holds_the_calls_and_no_start_passes() {
    let d = started();
    held_under(
        d.path(),
        &[("GIT_TEST_ASSUME_DIFFERENT_OWNER", "1")],
        "dubious ownership",
    );
}

// Mutation: a judge that takes git failing to start for a directory in no repository says the clone
// lies in no work tree, which fails the words of `held`'s line.
#[test]
fn where_git_does_not_start_the_calls_are_held_and_no_start_passes() {
    let d = started();
    let empty = tempfile::tempdir().unwrap();
    let path = empty.path().to_str().unwrap().to_string();
    held_under(d.path(), &[("PATH", &path)], "could not run `git`");
}

// Mutation: a judge that takes a variable set to nothing as naming a directory says the directory is
// not there from the clone itself, which fails the pass from the clone; one that ignores the
// working directory then passes the worktree with no record of its own, which fails the hold there.
#[test]
fn a_project_variable_set_to_nothing_is_taken_as_unset() {
    let d = started();
    let parent = tempfile::tempdir().unwrap();
    let tree = parent.path().join("linked");
    support::seats::run_git(d.path(), &[
        "worktree",
        "add",
        "-q",
        "-b",
        "linked",
        tree.to_str().unwrap(),
    ]);
    let nothing = [("CLAUDE_PROJECT_DIR", "")];
    let here = run_in(d.path(), d.path(), None, &["held"], "", &nothing);
    assert_eq!(here.status.code(), Some(0), "{}", said(&here));
    let there = run_in(d.path(), &tree, None, &["held"], "", &nothing);
    assert_eq!(there.status.code(), Some(2), "{}", said(&there));
    assert!(out(&there).contains("no start ran"), "{}", said(&there));
}

/// `homma start <args>` over the manifest at `ws`, run from it, its input `payload`, with the host's
/// config directory beside it.
fn at_manifest(ws: &Path, args: &[&str], payload: &str) -> std::process::Output {
    let mut cmd = support::bin();
    cmd.arg("--config")
        .arg(ws.join("homma.toml"))
        .arg("start")
        .args(args)
        .current_dir(ws)
        .env_remove("CLAUDE_PROJECT_DIR")
        .env("CLAUDE_CONFIG_DIR", ws.join("host-config"))
        .write_stdin(payload.to_string());
    cmd.output().unwrap()
}

/// A repository with one commit at `dir`.
fn repository(dir: &Path) {
    support::seats::put(dir, "README", "a repository\n");
    support::seats::run_git(dir, &["init", "-q"]);
    support::seats::run_git(dir, &["add", "README"]);
    support::seats::run_git(dir, &["commit", "-q", "-m", "a file"]);
}

// Mutation: a check that refuses wherever git gives the clone a root other than the manifest's
// directory refuses a manifest that lies in a subdirectory of its repository, with a line saying its
// own repository is one git does not read, which fails the words of `held` and each exit after it.
#[test]
fn a_manifest_in_a_subdirectory_of_its_repository_is_judged_as_that_repository() {
    let outer = tempfile::tempdir().unwrap();
    repository(outer.path());
    let ws = outer.path().join("sub");
    support::seats::put(&ws, "homma.toml", "[workspace]\nname = \"w\"\n");
    let held = at_manifest(&ws, &["held"], "");
    assert_eq!(held.status.code(), Some(2), "{}", said(&held));
    assert!(out(&held).contains("no start ran"), "{}", said(&held));
    let start = at_manifest(&ws, &[], "");
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    let held = at_manifest(&ws, &["held"], "");
    assert_eq!(held.status.code(), Some(0), "{}", said(&held));
    let prompt = at_manifest(&ws, &["prompt", "--text"], "go");
    assert_eq!(prompt.status.code(), Some(0), "{}", said(&prompt));
}

// Mutation: the check of the clone's root taken out judges a clone whose own `.git` git does not read
// as the repository around it, so `held` says no start ran and a start writes into the outer
// repository's git directory and passes, which fails the words of `held` and the exit of the start.
#[test]
fn a_clone_whose_own_git_is_passed_over_for_the_repository_around_it_has_its_calls_held() {
    let outer = tempfile::tempdir().unwrap();
    repository(outer.path());
    let ws = outer.path().join("clone");
    support::seats::put(&ws, "homma.toml", "[workspace]\nname = \"w\"\n");
    support::seats::run_git(&ws, &["init", "-q"]);
    std::fs::remove_file(ws.join(".git/HEAD")).unwrap();
    let held = at_manifest(&ws, &["held"], "");
    assert_eq!(held.status.code(), Some(2), "{}", said(&held));
    assert!(
        out(&held).contains(&ws.join(".git").display().to_string())
            && out(&held).contains("does not read"),
        "{}",
        said(&held)
    );
    let start = at_manifest(&ws, &[], "");
    assert_ne!(start.status.code(), Some(0), "{}", said(&start));
    assert!(!outer.path().join(".git/homma").exists(), "nothing written");
}

// Mutation: a prompt that meets the directory gone as any other failure exits 2, which the host
// takes as a refused prompt that never reaches the session's agent, failing the exit; one that
// passes the calls as well fails `held`.
#[test]
fn a_prompt_whose_project_directory_is_gone_is_accepted_with_the_line_and_the_calls_stay_held() {
    let d = started();
    let clone = d.path();
    let gone = clone.join("gone");
    let prompt = run_in(clone, clone, Some(&gone), &["prompt", "--text"], "go", &[]);
    assert_eq!(prompt.status.code(), Some(0), "{}", said(&prompt));
    assert!(
        out(&prompt).contains("CLAUDE_PROJECT_DIR")
            && out(&prompt).contains(&gone.display().to_string()),
        "the prompt's line names the variable and the directory: {}",
        said(&prompt)
    );
    let held = run_in(clone, clone, Some(&gone), &["held"], "", &[]);
    assert_eq!(held.status.code(), Some(2), "{}", said(&held));
}

// Mutation: a line that says the directory is not there wherever it is no directory names a file
// that is there as gone, which fails the words.
#[test]
fn a_project_variable_naming_a_file_is_said_as_no_directory() {
    let d = started();
    let clone = d.path();
    let file = clone.join("homma.toml");
    let held = run_in(clone, clone, Some(&file), &["held"], "", &[]);
    assert_eq!(held.status.code(), Some(2), "{}", said(&held));
    assert!(
        out(&held).contains("which is no directory") && !out(&held).contains("is not there"),
        "{}",
        said(&held)
    );
}

// Mutation: a judge that hands git a directory that is not there says git could not be run, which
// fails the assertion that the line names the variable and the directory; a line that names a start
// as the repair names one that cannot make it, the host setting the variable, which fails the second.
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
    assert!(
        !line.contains("homma start") && line.contains("until the host names a directory"),
        "held names the repair that can be made: {}",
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
