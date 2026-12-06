//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Where the rows came from: a start composes from the checked-out head only.
//!
//! The rows of homma's kinds under `registry/`, the list files and the tracked
//! layers of the manifest are read from the working tree, so a binding refuses
//! while any of them differs from `HEAD`: modified, staged, removed, or a new
//! file under `registry/` that `HEAD` does not hold, each named.
//!
//! This crate reaches no git of its own: the caller runs `git status
//! --porcelain=v1 -z --untracked-files=all` at the content repository's root
//! and hands its text to [`Status::parse`].

use std::collections::BTreeSet;

use super::check::Refusal;
use super::content::Content;
use super::rows::Rows;

/// How a path differs from `HEAD`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// Changed in the working tree and not staged.
    Modified,
    /// Changed and staged.
    Staged,
    /// Gone from the working tree or the index.
    Removed,
    /// Not held by `HEAD`: untracked, or added to the index.
    New,
}

impl Change {
    const fn word(self) -> &'static str {
        match self {
            Self::Modified => "modified",
            Self::Staged => "staged",
            Self::Removed => "removed",
            Self::New => "new and not in the head",
        }
    }
}

/// What the working tree holds that differs from `HEAD`, by path relative to
/// the repository's root.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Status {
    entries: Vec<(String, Change)>,
}

impl Status {
    /// Read the text of `git status --porcelain=v1 -z --untracked-files=all`.
    ///
    /// A rename names its new path, which `HEAD` does not hold, and its old
    /// one, which the working tree no longer does.
    pub fn parse(porcelain: &str) -> Self {
        let mut entries = Vec::new();
        let mut fields = porcelain.split('\0').filter(|f| !f.is_empty());
        while let Some(field) = fields.next() {
            let (Some(xy), Some(path)) = (field.get(.. 2), field.get(3 ..)) else {
                continue;
            };
            let (x, y) = (xy.as_bytes()[0], xy.as_bytes()[1]);
            let change = match (x, y) {
                (b'?', b'?') | (b'A', _) => Change::New,
                (b'D', _) | (_, b'D') => Change::Removed,
                (b'R' | b'C', _) => {
                    if let Some(old) = fields.next() {
                        entries.push((old.to_string(), Change::Removed));
                    }
                    Change::New
                },
                (b' ', _) => Change::Modified,
                _ => Change::Staged,
            };
            entries.push((path.to_string(), change));
        }
        Self {
            entries,
        }
    }
}

/// Refuse every row file of homma's kinds under `registry/`, every list file
/// of `lists`, and every tracked layer of the manifest that differs from
/// `HEAD`, and every new file under `registry/`, one line each.
pub fn head_check(
    content: &Content,
    rows: &Rows,
    status: &Status,
    lists: &[String],
) -> Vec<Refusal> {
    let row_files: BTreeSet<&str> = rows
        .seats
        .values()
        .map(|r| r.file.as_str())
        .chain(rows.classes.values().map(|r| r.file.as_str()))
        .chain(rows.roles.values().map(|r| r.file.as_str()))
        .collect();
    let layers: BTreeSet<&str> = content.layers().iter().map(|(l, _)| l.as_str()).collect();
    status
        .entries
        .iter()
        .filter(|(path, change)| {
            let under = path.starts_with("registry/");
            row_files.contains(path.as_str())
                || (under && matches!(change, Change::New | Change::Removed))
                || lists.iter().any(|l| l == path)
                || (layers.contains(path.as_str()) && *change != Change::New)
        })
        .map(|(path, change)| {
            Refusal::new(format!(
                "`{path}` is {} against the checked-out head, and a start composes from the head \
                 only: commit it or put it back",
                change.word()
            ))
        })
        .collect()
}
