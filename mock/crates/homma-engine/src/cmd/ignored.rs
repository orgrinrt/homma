//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The ask of git every writer of a path in a tree makes before it writes.
//!
//! A path git does not ignore is never written: it would show in the tree's status, or it is
//! tracked and a write would change the tree's own content. The one function here is the ask of
//! the place writer, the generation by class, the regen's wrappers and local file and `homma local
//! set`, so each refuses with the same line.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use homma_api::{ContainedPath, Root};
use homma_core::release::git;

/// Refuse where git does not ignore one of `paths`, each relative to the tree at `tree`: one line
/// a path, saying it is not ignored in this tree and that an ignore file of the tree is to name it.
/// A directory is named with a trailing slash. Nothing is asked where `tree` is no git work tree.
///
/// # Errors
/// A path is not ignored, or git could not be asked.
pub(crate) fn require(tree: &Path, paths: &[&str]) -> Result<()> {
    // What a scope was told to ask with the next ask goes into this run of git.
    let extra = PENDING.with(|p| std::mem::take(&mut *p.borrow_mut()));
    let mut todo: Vec<&str> = paths
        .iter()
        .copied()
        .chain(extra.iter().map(String::as_str))
        .filter(|p| !answered(tree, p))
        .collect();
    todo.sort_unstable();
    todo.dedup();
    if todo.is_empty() {
        return Ok(());
    }
    let answer = git::not_ignored(tree, &todo).with_context(|| {
        format!(
            "asking git of the paths to be written in {}",
            tree.display()
        )
    })?;
    // Inside a start the tree is one the start judged a work tree; git no longer answering one there
    // is refused, never taken for a tree with nothing to ask.
    let in_scope = ASKED.with(|a| a.borrow().is_some());
    let left = match answer {
        Some(left) => left,
        None if in_scope => {
            anyhow::bail!(
                "git no longer answers that {} is a work tree, though the start judged it one",
                tree.display()
            );
        },
        None => Vec::new(),
    };
    let fine: Vec<&str> = todo
        .iter()
        .copied()
        .filter(|p| !left.iter().any(|l| l == p))
        .collect();
    remember(tree, &fine);
    if left.is_empty() {
        return Ok(());
    }
    let lines: Vec<String> = left
        .iter()
        .map(|p| {
            format!(
                "{p} is not ignored in this tree, and an ignore file of the tree is to name it \
                 before homma writes it"
            )
        })
        .collect();
    Err(anyhow::Error::new(NotIgnored(lines)))
}

/// The refusal of paths git does not ignore: one line a path. The lines are what a start records
/// as the causes of its refusal.
#[derive(Debug)]
pub(crate) struct NotIgnored(pub(crate) Vec<String>);

impl std::fmt::Display for NotIgnored {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0.join("\n"))
    }
}

impl std::error::Error for NotIgnored {}

thread_local! {
    /// The paths of the trees git was asked of in the scope that is open, and answered ignored.
    static ASKED: RefCell<Option<BTreeSet<(PathBuf, String)>>> = const { RefCell::new(None) };
    /// Paths a scope asked to have asked with the next ask, in the same run of git.
    static PENDING: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// While it lives, a path of a tree that git was asked of and answered ignored is not asked of
/// again by the writers of this thread, so a start that asks of every path in one run asks once.
/// Nothing is kept past it, and no scope is open outside a start.
pub(crate) struct Scope;

impl Scope {
    /// A scope opened, holding no answer.
    pub(crate) fn enter() -> Self {
        ASKED.with(|a| *a.borrow_mut() = Some(BTreeSet::new()));
        PENDING.with(|p| p.borrow_mut().clear());
        Self
    }

    /// `paths` asked of in the same run of git as the next ask of this thread, so the start's one
    /// run holds the local file and the agent files together.
    pub(crate) fn also(&self, paths: &[&str]) {
        PENDING.with(|p| {
            p.borrow_mut()
                .extend(paths.iter().map(|s| (*s).to_string()))
        });
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        ASKED.with(|a| *a.borrow_mut() = None);
        PENDING.with(|p| p.borrow_mut().clear());
    }
}

/// Whether `path` of `tree` was answered ignored in the scope that is open.
fn answered(tree: &Path, path: &str) -> bool {
    ASKED.with(|a| {
        a.borrow()
            .as_ref()
            .is_some_and(|set| set.contains(&(tree.to_path_buf(), path.to_string())))
    })
}

/// `paths` of `tree` kept as answered ignored, where a scope is open.
fn remember(tree: &Path, paths: &[&str]) {
    ASKED.with(|a| {
        if let Some(set) = a.borrow_mut().as_mut() {
            set.extend(paths.iter().map(|p| (tree.to_path_buf(), (*p).to_string())));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{Scope, require};

    // Mutation: an ask that answers a tree that is no work tree with nothing asked inside a start's
    // scope as well writes where the start judged a tree and git no longer answers one, which fails
    // the first assertion; one that refuses outside a scope fails the second.
    #[test]
    fn inside_a_start_a_tree_git_no_longer_answers_is_refused_and_outside_it_is_asked_nothing() {
        let plain = tempfile::tempdir().unwrap();
        {
            let _scope = Scope::enter();
            let refused = require(plain.path(), &[".claude/settings.local.json"]);
            assert!(
                refused
                    .as_ref()
                    .is_err_and(|e| e.to_string().contains("no longer answers")),
                "{refused:?}"
            );
        }
        assert!(require(plain.path(), &[".claude/settings.local.json"]).is_ok());
    }
}

/// The same for the one file `target` that `root` proved, asked by its path under `root`.
///
/// # Errors
/// As [`require`].
pub(crate) fn require_target(root: &Root, target: &ContainedPath) -> Result<()> {
    let tree = root.as_abs().as_path();
    let Ok(rel) = target.as_path().strip_prefix(tree) else {
        return Ok(());
    };
    require(tree, &[&rel.to_string_lossy()])
}
