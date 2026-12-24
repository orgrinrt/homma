//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What git holds at paths that mean themselves: staged, committed, listed.

use std::path::Path;

use super::{COMPARES, GitError, git, head, trimmed};

/// `path` as git takes one that means itself, whatever characters it holds, read from the directory
/// git runs in.
#[must_use]
pub fn literal(path: &str) -> String {
    format!(":(literal){path}")
}

/// The paths of output whose every field ends in a zero byte.
pub(super) fn fields(out: &str) -> Vec<String> {
    out.split('\0')
        .filter(|field| !field.is_empty())
        .map(str::to_string)
        .collect()
}

/// git run with `args` and then `specs` after `--`, and the paths it printed.
fn paths(cwd: &Path, args: &[&str], specs: &[&str]) -> Result<Vec<String>, GitError> {
    let args = COMPARES.iter().chain(args).chain(&["--"]).chain(specs);
    let args: Vec<&str> = args.copied().collect();
    Ok(fields(&git(cwd, &args)?.stdout))
}

/// Stage what is at `specs`, new, changed or taken away.
pub fn stage(cwd: &Path, specs: &[&str]) -> Result<(), GitError> {
    paths(cwd, &["add"], specs).map(|_| ())
}

/// Commit what is at `specs` and nothing else that may be staged, which is what naming the paths on
/// the commit guarantees.
pub fn commit_staged(cwd: &Path, specs: &[&str], message: &str) -> Result<String, GitError> {
    // without the settings a call over paths is given, which git would hand on to the hooks; what is at
    // `specs` was staged by them
    let args = ["commit", "--quiet", "-m", message, "--"];
    git(cwd, &[&args[..], specs].concat())?;
    head(cwd)
}

/// The files under `specs`, every file where it names none, that are staged other than as the last
/// commit holds them, each from the top of the tree whatever the person's settings say.
pub fn staged(cwd: &Path, specs: &[&str]) -> Result<Vec<String>, GitError> {
    paths(
        cwd,
        &["diff", "--cached", "--name-only", "--no-renames", "--no-relative", "-z"],
        specs,
    )
}

/// What the index holds, whole, as the name of a tree. A file in conflict has it be none.
pub fn staged_tree(cwd: &Path) -> Result<String, GitError> {
    trimmed(cwd, &["write-tree"])
}

/// The files under `specs`, every file where it names none, that differ between `from` and `to`, every
/// one of `to` where there is no `from`, each from the top of the tree. A submodule is one whatever the
/// repository has git ignore, so none named is none that differs.
pub fn changed(
    cwd: &Path,
    from: Option<&str>,
    to: &str,
    specs: &[&str],
) -> Result<Vec<String>, GitError> {
    let mut args = vec![
        "diff-tree",
        "--name-only",
        "--no-renames",
        "--ignore-submodules=none",
        "-r",
        "-z",
    ];
    match from {
        Some(from) => args.push(from),
        None => args.extend(["--root", "--no-commit-id"]),
    }
    args.push(to);
    paths(cwd, &args, specs)
}

/// Bring the index at `files`, each from the top of the tree, back to the last commit.
pub fn unstage(cwd: &Path, files: &[&str]) -> Result<(), GitError> {
    let specs: Vec<String> = files.iter().map(|f| format!(":(top,literal){f}")).collect();
    let specs: Vec<&str> = specs.iter().map(String::as_str).collect();
    paths(cwd, &["reset", "--quiet"], &specs).map(|_| ())
}

/// Have the index hold the tree `tree`, no file of the working tree touched. An entry that holds
/// what the tree does stays as it is, with what is set on it, and any other is replaced, one that
/// differs from the file or is in conflict too.
pub fn set_index(cwd: &Path, tree: &str) -> Result<(), GitError> {
    git(cwd, &[
        "read-tree",
        "--reset",
        "--no-recurse-submodules",
        tree,
    ])
    .map(|_| ())
}

/// Have the index name the files at `specs` as ones that are to be added, with nothing of what they
/// hold.
pub fn intend_to_add(cwd: &Path, specs: &[&str]) -> Result<(), GitError> {
    paths(cwd, &["add", "--force", "--intent-to-add"], specs).map(|_| ())
}

/// Write the files at `specs` as the index holds them, over what the working tree has there.
pub fn from_index(cwd: &Path, specs: &[&str]) -> Result<(), GitError> {
    paths(
        cwd,
        &["restore", "--quiet", "--worktree", "--no-recurse-submodules"],
        specs,
    )
    .map(|_| ())
}

/// The tracked files under `specs`, every one where it names none, in which git is told to pass over
/// a change: marked as unchanged, or as left out of the working tree.
pub fn passed_over(cwd: &Path, specs: &[&str]) -> Result<Vec<String>, GitError> {
    Ok(paths(cwd, &["ls-files", "-v", "-z"], specs)?
        .into_iter()
        // a letter and a space before each path: `S` left out, a small one marked unchanged
        .filter(|line| line.starts_with(|c: char| c == 'S' || c.is_ascii_lowercase()))
        .filter_map(|line| line.get(2 ..).map(str::to_string))
        .collect())
}

/// What git lists under `specs`, tracked or new and not ignored, each from the top of the tree, in
/// order and once. A repository of its own that is not tracked is listed as one name that ends in a
/// slash.
pub fn listed_under(cwd: &Path, specs: &[&str]) -> Result<Vec<String>, GitError> {
    let mut found = paths(
        cwd,
        &["ls-files", "-z", "--cached", "--others", "--exclude-standard", "--full-name"],
        specs,
    )?;
    // a file in conflict is in the index once a side
    found.sort();
    found.dedup();
    Ok(found)
}

/// The files under `specs` that a merge left in conflict, each from the top of the tree and once.
pub fn in_conflict(cwd: &Path, specs: &[&str]) -> Result<Vec<String>, GitError> {
    let mut found: Vec<String> = paths(cwd, &["ls-files", "-u", "-z", "--full-name"], specs)?
        .iter()
        // `<mode> <blob> <side>`, a tab and the path, once a side
        .filter_map(|entry| entry.split_once('\t'))
        .map(|(_, path)| path.to_string())
        .collect();
    found.dedup();
    Ok(found)
}

/// What git does not track under `specs` and does not ignore, each from the top of the tree. A
/// directory with nothing tracked in it is one name, which ends in a slash.
pub fn not_tracked(cwd: &Path, specs: &[&str]) -> Result<Vec<String>, GitError> {
    paths(
        cwd,
        &[
            "ls-files",
            "-z",
            "--others",
            "--exclude-standard",
            "--directory",
            "--no-empty-directory",
            "--full-name",
        ],
        specs,
    )
}

/// The files of the commit or tree `at`, and of the index, under `specs`, each from the top of the
/// tree.
pub fn under_at(cwd: &Path, at: &str, specs: &[&str]) -> Result<Vec<String>, GitError> {
    let with = format!("--with-tree={at}");
    paths(
        cwd,
        &["ls-files", "-z", "--cached", "--full-name", &with],
        specs,
    )
}
