//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The tree `homma start prompt` judges, over a clone whose linked worktree lies inside the main
//! tree's directory: the innermost tree git resolves from the directory `CLAUDE_PROJECT_DIR` names
//! where it is set and from the working directory where not. The tree judged keeps the accepted
//! prompt's field in its own start record and the other tree's record is left as it was.

mod support;

use std::path::{Path, PathBuf};

use support::seats::{put, run_git, text};
use support::start::{PROMPT_TABLE, asks, at, run_in, said};
use support::steps::{marks, with_steps};

/// The fixture over a seat that asks for the field `ticket`, started in its main tree and in a linked
/// worktree inside the main tree's directory, each holding a start record of its own that no prompt
/// has met.
fn two_started_trees() -> (tempfile::TempDir, PathBuf) {
    let d = with_steps(
        PROMPT_TABLE,
        &[marks("a", ""), marks("b", "prompt = true")],
        &[],
    );
    asks(d.path(), &["ticket"]);
    let out = at(d.path(), "startup");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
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
    let out = run_in(d.path(), &inner, None, &[], "{\"source\":\"startup\"}", &[]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    (d, inner)
}

/// The value the start record of the tree at `tree` holds for the field `ticket`.
fn ticket_of(tree: &Path) -> Option<String> {
    let dir = run_git(tree, &["rev-parse", "--absolute-git-dir"]);
    let record = std::fs::read_to_string(Path::new(dir.trim()).join("homma/start.toml")).unwrap();
    let held: toml::Table = toml::from_str(&record).unwrap();
    Some(held.get("fields")?.get("ticket")?.as_str()?.to_string())
}

/// `homma start prompt --text` run over a fresh pair of trees from `cwd`, with `CLAUDE_PROJECT_DIR`
/// naming `project` where it is given: the field each tree's record holds after it, the main tree's
/// first. `cwd` and `project` are given by `pick`, which is handed the main tree and the inner one.
fn prompted_from(
    pick: impl FnOnce(&Path, &Path) -> (PathBuf, Option<PathBuf>),
) -> (Option<String>, Option<String>) {
    let (d, inner) = two_started_trees();
    assert_eq!(ticket_of(d.path()), None);
    assert_eq!(ticket_of(&inner), None);
    let (cwd, project) = pick(d.path(), &inner);
    let out = run_in(
        d.path(),
        &cwd,
        project.as_deref(),
        &["prompt", "--text"],
        "ticket: t-1",
        &[],
    );
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    (ticket_of(d.path()), ticket_of(&inner))
}

// Mutation: a verb that judges the tree of its working directory where the variable is set records
// the prompt in the inner tree, which fails the first assertion on the main tree.
#[test]
fn a_prompt_judges_and_writes_the_tree_the_project_directory_names_wherever_it_is_set() {
    let (main, inner) =
        prompted_from(|root, inner| (inner.to_path_buf(), Some(root.to_path_buf())));
    assert_eq!(main.as_deref(), Some("t-1"), "the main tree is judged");
    assert_eq!(inner, None, "the inner tree is left as it was");
    let (main, inner) =
        prompted_from(|root, inner| (root.to_path_buf(), Some(inner.to_path_buf())));
    assert_eq!(main, None, "the main tree is left as it was");
    assert_eq!(inner.as_deref(), Some("t-1"), "the inner tree is judged");
}

// The tree judged from the working directory with the variable unset, each tree in turn.
#[test]
fn a_prompt_judges_and_writes_the_innermost_tree_of_its_working_directory_where_it_is_unset() {
    let (main, inner) = prompted_from(|_, inner| (inner.to_path_buf(), None));
    assert_eq!(main, None, "the main tree is left as it was");
    assert_eq!(inner.as_deref(), Some("t-1"), "the inner tree is judged");
    let (main, inner) = prompted_from(|root, _| (root.to_path_buf(), None));
    assert_eq!(main.as_deref(), Some("t-1"), "the main tree is judged");
    assert_eq!(inner, None, "the inner tree is left as it was");
}
