//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The trees of one clone: a start writes the places of the tree it runs in and no other, keeps its
//! records in that tree's own git directory, and a start in another tree takes nothing away from it.
//! A tree copied by a copy of its files is not covered by the design and has no test.

mod support;

use std::path::{Path, PathBuf};

use support::seats::{put, run_git, text};
use support::start::{at, run_in, said, with_agent_classes};
use support::steps::{step, wait, with_own};

/// The fixture with its first start made in the main tree.
fn started() -> tempfile::TempDir {
    let d = with_own(&[step("a", &["true"], "")]);
    with_agent_classes(d.path());
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    d
}

/// A start of `startup` run from `tree` as the host runs it, its steps waited for.
fn start_in(root: &Path, tree: &Path) {
    let out = run_in(root, tree, None, &[], "{\"source\":\"startup\"}", &[]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(
        run_in(root, tree, None, &["wait"], "", &[]).status.code(),
        Some(0)
    );
}

/// The git directory of the tree at `tree`.
fn git_dir(tree: &Path) -> PathBuf {
    PathBuf::from(run_git(tree, &["rev-parse", "--absolute-git-dir"]).trim())
}

// Mutation: a start that writes the clone's own tree whatever tree it runs in leaves the worktree
// with no agent file, which fails the first assertion; one that keeps its records in the common git
// directory leaves the worktree's git directory with none, which fails the second and third.
#[test]
fn a_start_in_a_linked_worktree_writes_that_trees_places_and_keeps_its_records_there() {
    let d = started();
    let parent = tempfile::tempdir().unwrap();
    for (name, extra) in [("linked", vec![]), ("loose", vec!["--detach"])] {
        let tree = parent.path().join(name);
        let mut args = vec!["worktree", "add", "-q"];
        args.extend(extra.iter().copied());
        if extra.is_empty() {
            args.extend(["-b", name]);
        }
        args.push(tree.to_str().unwrap());
        run_git(d.path(), &args);
        start_in(d.path(), &tree);
        assert!(
            tree.join(".claude/agents/coordinating.md").is_file(),
            "{name}: the agent files are in the tree"
        );
        assert!(
            tree.join(".claude/settings.local.json").is_file(),
            "{name}: its local file"
        );
        let own = git_dir(&tree);
        assert!(
            own.join("homma/start.toml").is_file(),
            "{name}: its start record"
        );
        assert!(
            own.join("homma/generated.toml").is_file(),
            "{name}: its generation record"
        );
        assert_ne!(
            own,
            git_dir(d.path()),
            "{name} has a git directory of its own"
        );
    }
}

// Mutation: a start that judges the clone's main tree whatever tree it runs in leaves the sparse
// worktree with no agent file, which fails the first assertion after the start.
#[test]
fn a_start_in_a_sparse_worktree_writes_that_trees_places_and_keeps_its_records_there() {
    let d = started();
    put(
        d.path(),
        "outside/file",
        "a file the sparse tree leaves out\n",
    );
    run_git(d.path(), &["add", "outside"]);
    run_git(d.path(), &["commit", "-qm", "a directory to leave out"]);
    let parent = tempfile::tempdir().unwrap();
    let tree = parent.path().join("sparse");
    run_git(d.path(), &[
        "worktree",
        "add",
        "-q",
        "-b",
        "sparse",
        tree.to_str().unwrap(),
    ]);
    run_git(&tree, &[
        "sparse-checkout",
        "set",
        "--no-cone",
        "/*",
        "!/outside/",
    ]);
    assert!(!tree.join("outside").exists(), "the tree is sparse");
    start_in(d.path(), &tree);
    assert!(tree.join(".claude/agents/coordinating.md").is_file());
    assert!(tree.join(".claude/settings.local.json").is_file());
    let own = git_dir(&tree);
    assert!(own.join("homma/start.toml").is_file());
    assert!(own.join("homma/generated.toml").is_file());
    assert_ne!(own, git_dir(d.path()));
}

// Mutation: a start in the main tree that takes away a file the worktree's record holds, or one
// whose record is the worktree's, removes the worktree's file, which fails the assertion.
#[test]
fn a_start_in_the_main_tree_takes_away_nothing_of_a_worktrees_files() {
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
    start_in(d.path(), &tree);
    // The class that gives `reviewing` loses its facet at the main tree's head only.
    let classes = d.path().join("registry/classes.toml");
    let rows = std::fs::read_to_string(&classes).unwrap();
    // The seat dispatches the class that loses its facet no more, which a class cannot do.
    std::fs::write(
        &classes,
        rows.replace("agent = \"reviewing\"\n", "")
            .replace("[\"voicing\", \"checking\"]", "[\"voicing\"]"),
    )
    .unwrap();
    run_git(d.path(), &["commit", "-qam", "a class without its facet"]);
    let out = at(d.path(), "startup");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(
        tree.join(".claude/agents/coordinating.md").is_file(),
        "the worktree's file stands: {}",
        said(&out)
    );
    assert!(tree.join(".claude/agents/reviewing.md").is_file());
    assert!(
        !d.path().join(".claude/agents/reviewing.md").exists(),
        "the main tree's own file is taken away by its own record"
    );
}

/// The keys of the local settings file of the tree at `tree`.
fn local(tree: &Path) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(tree.join(".claude/settings.local.json")).unwrap())
        .unwrap()
}

// Mutation: a start whose record of the local settings is the clone's common one, shared by the
// trees, takes the first start's narrowing for the record of both, so the second tree's start
// leaves its key where it was, which fails the last assertion of each order.
#[test]
fn a_start_in_one_tree_takes_away_nothing_of_the_other_tree_s_file_over_a_key_the_rows_stop_giving()
{
    for main_first in [true, false] {
        let d = started();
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
        start_in(d.path(), &linked);
        for tree in [d.path(), linked.as_path()] {
            assert_eq!(
                local(tree)["fixtureModel"],
                "fixture-model",
                "{}",
                tree.display()
            );
        }
        support::surface::edit(
            d.path(),
            "registry/tables.toml",
            "[[surface_key]]\nid = \"model\"\nkey = [\"fixtureModel\"]\nform = \"setting\"\ntext = \
             \"fixture-model\"\n\n",
            "",
        );
        run_git(d.path(), &["commit", "-qam", "the model row taken out"]);
        let (first, second) = if main_first {
            (d.path(), linked.as_path())
        } else {
            (linked.as_path(), d.path())
        };
        start_in(d.path(), first);
        assert!(
            local(first).get("fixtureModel").is_none(),
            "the tree that started drops the key: main first {main_first}"
        );
        assert_eq!(
            local(second)["fixtureModel"],
            "fixture-model",
            "the other tree's file is as it was: main first {main_first}"
        );
        start_in(d.path(), second);
        assert!(
            local(second).get("fixtureModel").is_none(),
            "the other tree drops it at its own start: main first {main_first}"
        );
    }
}

// Mutation: a start that judges the main tree whatever `CLAUDE_PROJECT_DIR` names writes the main
// tree's places, which fails the second assertion, and one that judges the outer tree where a
// worktree lies inside the main tree's directory leaves the inner tree bare, which fails the first.
#[test]
fn a_start_writes_the_innermost_tree_the_project_directory_names() {
    let d = started();
    let inner = d.path().join("inner");
    run_git(d.path(), &[
        "worktree",
        "add",
        "-q",
        "-b",
        "inner",
        inner.to_str().unwrap(),
    ]);
    put(d.path(), ".git/info/exclude", "/inner/\n");
    let out = run_in(
        d.path(),
        d.path(),
        Some(&inner),
        &[],
        "{\"source\":\"startup\"}",
        &[],
    );
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(
        inner.join(".claude/agents/coordinating.md").is_file(),
        "the inner tree is written: {}",
        text(&out)
    );
    assert!(git_dir(&inner).join("homma/start.toml").is_file());
}
