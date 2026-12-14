//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Which tree a start verb judges, over the option `--dir`: the directory the variable
//! `[start] project_variable` names where that variable is set, else the directory `--dir` names
//! where the command line gives it, else the working directory, the innermost tree git resolves from
//! it. `--dir` keeps naming the workspace, and `--config` alone leaves the tree to the variable and
//! the working directory. Every run sets or unsets the variable for its child process alone.

mod support;

use std::path::{Path, PathBuf};

use support::bin;
use support::seats::{put, run_git, text};
use support::start::{at, environment};
use support::steps::{marks, wait, with_own};

/// What names the workspace of a run, and where the tree is named from beside the variable.
struct Run<'a> {
    /// The clone whose manifest `--config` names, where it is given.
    config:  Option<&'a Path>,
    /// The directory `--dir` names, where it is given.
    dir:     Option<&'a Path>,
    /// The working directory of the run.
    cwd:     &'a Path,
    /// The directory the variable names, where it is set.
    project: Option<&'a Path>,
}

/// `homma start held` as `run` says, over the fixture at `root` for its environment.
fn held(root: &Path, run: &Run) -> std::process::Output {
    std::fs::create_dir_all(support::surface::config(root)).unwrap();
    let mut cmd = bin();
    if let Some(config) = run.config {
        cmd.arg("--config").arg(config.join("homma.toml"));
    }
    if let Some(dir) = run.dir {
        cmd.arg("--dir").arg(dir);
    }
    cmd.args(["start", "held"]).current_dir(run.cwd);
    match run.project {
        Some(dir) => cmd.env("CLAUDE_PROJECT_DIR", dir),
        None => cmd.env_remove("CLAUDE_PROJECT_DIR"),
    };
    for (name, value) in environment(root, &[]) {
        match value {
            Some(value) => cmd.env(name, value),
            None => cmd.env_remove(name),
        };
    }
    cmd.output().unwrap()
}

/// The calls pass for the tree the run judges.
fn passes(root: &Path, run: &Run) -> bool {
    let out = held(root, run);
    match out.status.code() {
        Some(0) => {
            assert_eq!(text(&out), "");
            true
        },
        Some(2) => {
            assert!(text(&out).contains("no start ran"), "{}", text(&out));
            false
        },
        _ => panic!("held: {}", text(&out)),
    }
}

/// The fixture started in its main tree and a linked worktree of it, which holds no record and the
/// fixture's files, the manifest among them.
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

// Mutation: a verb that takes `--dir` before the variable judges the linked tree here, which holds
// no record, and fails the assertion; one that ignores the variable and judges the working
// directory fails it too, the working directory being the linked tree.
#[test]
fn the_tree_judged_by_dir_is_the_variables_where_it_is_set() {
    let (d, _parent, linked) = main_and_linked();
    let run = Run {
        config:  None,
        dir:     Some(&linked),
        cwd:     &linked,
        project: Some(d.path()),
    };
    assert!(passes(d.path(), &run), "the main tree the variable names");
    // The control: the variable naming the linked tree holds the calls whatever `--dir` names.
    let run = Run {
        config:  None,
        dir:     Some(d.path()),
        cwd:     d.path(),
        project: Some(&linked),
    };
    assert!(
        !passes(d.path(), &run),
        "the linked tree the variable names"
    );
}

// Mutation: a verb that leaves `--dir` to name the workspace only judges the working directory,
// which is the other tree each time, and fails both assertions.
#[test]
fn the_tree_judged_by_dir_is_the_options_where_no_variable_names_one() {
    let (d, _parent, linked) = main_and_linked();
    let run = Run {
        config:  None,
        dir:     Some(&linked),
        cwd:     d.path(),
        project: None,
    };
    assert!(
        !passes(d.path(), &run),
        "the linked tree, from the main one"
    );
    let run = Run {
        config:  None,
        dir:     Some(d.path()),
        cwd:     &linked,
        project: None,
    };
    assert!(passes(d.path(), &run), "the main tree, from the linked one");
}

// Mutation: a verb that takes the tree from the directory `--config` names judges the main tree from
// the linked one, which fails the first assertion; one that lets `--config` leave `--dir` out of
// the law fails the third.
#[test]
fn the_tree_judged_by_dir_is_the_working_directorys_with_no_option_and_config_alone_adds_none() {
    let (d, _parent, linked) = main_and_linked();
    let from = |root, cwd, dir| {
        Run {
            config: Some(root),
            dir,
            cwd,
            project: None,
        }
    };
    let root = d.path();
    let there = from(root, linked.as_path(), None);
    assert!(!passes(root, &there), "the working directory's tree");
    let here = from(root, root, None);
    assert!(passes(root, &here), "the working directory's tree");
    // The control: with `--dir` beside `--config`, the option names the tree.
    let named = from(root, root, Some(linked.as_path()));
    assert!(!passes(root, &named), "the option's tree");
}

// Mutation: a verb that resolves the tree from the directory `--dir` names without taking the
// innermost tree git gives, or one that takes the manifest's directory for the tree's root, judges
// the main tree here, which passes, and fails the first assertion.
#[test]
fn the_tree_judged_by_dir_of_a_manifest_in_a_subdirectory_is_the_linked_worktree() {
    let outer = tempfile::tempdir().unwrap();
    put(outer.path(), "README", "a repository\n");
    put(
        outer.path(),
        "sub/homma.toml",
        "[workspace]\nname = \"w\"\n",
    );
    run_git(outer.path(), &["init", "-q"]);
    run_git(outer.path(), &["add", "README", "sub/homma.toml"]);
    run_git(outer.path(), &[
        "commit",
        "-q",
        "-m",
        "a manifest in a subdirectory",
    ]);
    let ws = outer.path().join("sub");
    let started = bin()
        .arg("--config")
        .arg(ws.join("homma.toml"))
        .args(["start"])
        .current_dir(&ws)
        .env_remove("CLAUDE_PROJECT_DIR")
        .env("CLAUDE_CONFIG_DIR", ws.join("host-config"))
        .write_stdin("")
        .output()
        .unwrap();
    assert_eq!(started.status.code(), Some(0), "{}", text(&started));
    let parent = tempfile::tempdir().unwrap();
    let linked = parent.path().join("linked");
    run_git(outer.path(), &[
        "worktree",
        "add",
        "-q",
        "-b",
        "linked",
        linked.to_str().unwrap(),
    ]);
    let linked_ws = linked.join("sub");
    assert!(linked_ws.join("homma.toml").is_file());
    let run = |dir: &Path, cwd: &Path| {
        let mut cmd = bin();
        cmd.arg("--dir")
            .arg(dir)
            .args(["start", "held"])
            .current_dir(cwd)
            .env_remove("CLAUDE_PROJECT_DIR")
            .env("CLAUDE_CONFIG_DIR", ws.join("host-config"));
        cmd.output().unwrap()
    };
    let there = run(&linked_ws, &ws);
    assert_eq!(there.status.code(), Some(2), "{}", text(&there));
    assert!(text(&there).contains("no start ran"), "{}", text(&there));
    // The control: the manifest's directory in the main tree, from the worktree, is the main tree.
    let here = run(&ws, &linked_ws);
    assert_eq!(here.status.code(), Some(0), "{}", text(&here));
}

/// `homma --dir <dir> start <args>` over the fixture at `root`, from `cwd`, with no variable of the
/// project directory and `payload` on its input.
fn start_dir(
    root: &Path,
    dir: &Path,
    cwd: &Path,
    args: &[&str],
    payload: &str,
) -> std::process::Output {
    std::fs::create_dir_all(support::surface::config(root)).unwrap();
    let mut cmd = bin();
    cmd.arg("--dir")
        .arg(dir)
        .arg("start")
        .args(args)
        .current_dir(cwd)
        .env_remove("CLAUDE_PROJECT_DIR")
        .write_stdin(payload.to_string());
    for (name, value) in environment(root, &[]) {
        match value {
            Some(value) => cmd.env(name, value),
            None => cmd.env_remove(name),
        };
    }
    cmd.output().unwrap()
}

// Mutation: a start or a prompt that leaves `--dir` to name the workspace only writes the record of
// the working directory's tree, the main one, which leaves the linked tree held and fails the first
// assertion, and a prompt that is accepted there leaves the linked record without the mark.
#[test]
fn the_tree_judged_by_dir_is_the_one_a_start_and_a_prompt_write() {
    let (d, _parent, linked) = main_and_linked();
    let started = start_dir(d.path(), &linked, d.path(), &[], "{\"source\":\"startup\"}");
    assert_eq!(started.status.code(), Some(0), "{}", text(&started));
    let waited = start_dir(d.path(), &linked, d.path(), &["wait"], "");
    assert_eq!(waited.status.code(), Some(0), "{}", text(&waited));
    let run = Run {
        config:  None,
        dir:     None,
        cwd:     &linked,
        project: None,
    };
    assert!(
        passes(d.path(), &run),
        "the linked tree's own record passes"
    );
    let prompted = start_dir(d.path(), &linked, d.path(), &["prompt", "--text"], "go");
    assert_eq!(prompted.status.code(), Some(0), "{}", text(&prompted));
    let git_dir = run_git(&linked, &["rev-parse", "--absolute-git-dir"]);
    let record =
        std::fs::read_to_string(Path::new(git_dir.trim()).join("homma/start.toml")).unwrap();
    assert!(record.contains("accepted = true"), "{record}");
}
