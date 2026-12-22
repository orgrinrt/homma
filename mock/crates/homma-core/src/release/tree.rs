//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! Where the crate listing reads a repository's files from: the working tree
//! on disk, or the tree a rev names in git. Paths are relative to the root,
//! `/` between parts, as git names them.

use std::convert::Infallible;
use std::path::Path;

use super::git::{self, GitError};

/// A tree of files the crate listing reads.
pub trait Tree {
    /// What a read of this tree can fail with.
    type Error;

    /// The text of `path`, or none where the tree holds no such file.
    fn read(&self, path: &str) -> Result<Option<String>, Self::Error>;

    /// Whether the tree holds a file at `path`.
    fn holds(&self, path: &str) -> Result<bool, Self::Error>;

    /// The directories directly under `parent`, the root where it is empty,
    /// each as its path, sorted.
    fn dirs(&self, parent: &str) -> Result<Vec<String>, Self::Error>;
}

/// The working tree at a root, read off the disk. A file it cannot read is
/// one it does not hold, as the listing always read it.
pub struct WorkingTree<'a> {
    root: &'a Path,
}

impl<'a> WorkingTree<'a> {
    pub const fn new(root: &'a Path) -> Self {
        Self {
            root,
        }
    }
}

impl Tree for WorkingTree<'_> {
    type Error = Infallible;

    fn read(&self, path: &str) -> Result<Option<String>, Infallible> {
        Ok(std::fs::read_to_string(self.root.join(path)).ok())
    }

    fn holds(&self, path: &str) -> Result<bool, Infallible> {
        Ok(self.root.join(path).is_file())
    }

    fn dirs(&self, parent: &str) -> Result<Vec<String>, Infallible> {
        let mut out: Vec<String> = std::fs::read_dir(self.root.join(parent))
            .map(|rd| {
                rd.flatten()
                    .filter(|e| e.path().is_dir())
                    .map(|e| join(parent, &e.file_name().to_string_lossy()))
                    .collect()
            })
            .unwrap_or_default();
        out.sort();
        Ok(out)
    }
}

/// The tree a rev names, its paths listed once through `git ls-tree` and a
/// file's text read through `git show`. A rev git cannot read is refused when
/// the tree is made, and a listed file git cannot show is an error.
pub struct TreeAt<'a> {
    root:  &'a Path,
    rev:   String,
    paths: Vec<String>,
}

impl<'a> TreeAt<'a> {
    /// The tree `rev` names in the repository at `root`.
    pub fn read(root: &'a Path, rev: &str) -> Result<Self, GitError> {
        Ok(Self {
            root,
            rev: rev.to_string(),
            paths: git::tracked_at(root, rev)?,
        })
    }
}

impl Tree for TreeAt<'_> {
    type Error = GitError;

    fn read(&self, path: &str) -> Result<Option<String>, GitError> {
        if !self.paths.iter().any(|p| p == path) {
            return Ok(None);
        }
        match git::show(self.root, &self.rev, path)? {
            Some(text) => Ok(Some(text)),
            None => Err(GitError::Missing(format!("`{}:{path}`", self.rev))),
        }
    }

    fn holds(&self, path: &str) -> Result<bool, GitError> {
        Ok(self.paths.iter().any(|p| p == path))
    }

    fn dirs(&self, parent: &str) -> Result<Vec<String>, GitError> {
        let prefix = if parent.is_empty() { String::new() } else { format!("{parent}/") };
        let mut out: Vec<String> = Vec::new();
        for p in &self.paths {
            let Some(rest) = p.strip_prefix(&prefix) else { continue };
            // a file directly under `parent` names no directory
            let Some((dir, _)) = rest.split_once('/') else { continue };
            let dir = join(parent, dir);
            if !out.contains(&dir) {
                out.push(dir);
            }
        }
        out.sort();
        Ok(out)
    }
}

/// `child` under `parent`, the root where `parent` is empty.
pub fn join(parent: &str, child: &str) -> String {
    if parent.is_empty() { child.to_string() } else { format!("{parent}/{child}") }
}

/// A member entry as a path the trees name: `.` parts and a trailing `/`
/// dropped, a `..` taken with the part before it, the root as the empty path.
/// A `..` with no part before it is kept, so a path out of the root stays one.
pub fn normal(entry: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in entry.split('/').filter(|p| !p.is_empty() && *p != ".") {
        if part == ".." && parts.last().is_some_and(|p| *p != "..") {
            parts.pop();
        } else {
            parts.push(part);
        }
    }
    parts.join("/")
}
