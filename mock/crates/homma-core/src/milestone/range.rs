//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The range reports: the partitions a range splits into, and the stand-ins
//! it added.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Serialize;

use super::{MilestoneError, commit, contains, git};
use crate::release::git::patch::{self, Shape};

/// The unit of a path that sits under no `crates/` directory.
pub const ROOT_UNIT: &str = "(root)";

/// The markers a stand-in is read by, in the order a line is tried against
/// them. The tool's own vocabulary, fixed here and not a content kind. The
/// second field is whether the marker counts only inside a comment, compared
/// without regard to case.
pub const MARKERS: [(&str, bool); 7] = [
    ("FIXME", false),
    ("TODO", false),
    ("todo!(", false),
    ("unimplemented!(", false),
    ("#[ignore", false),
    ("stand-in", true),
    ("relaxed", true),
];

/// The memory ordering, which says nothing about a relaxed assertion.
const ORDERING: &str = "ordering::relaxed";

/// Whether a changed file is code or prose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PartitionKind {
    Source,
    Document,
}

impl PartitionKind {
    pub fn word(self) -> &'static str {
        match self {
            PartitionKind::Source => "source",
            PartitionKind::Document => "document",
        }
    }
}

/// One reviewable share of a range.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Partition {
    pub unit:    String,
    pub kind:    PartitionKind,
    pub files:   u64,
    pub added:   u64,
    pub deleted: u64,
}

impl Partition {
    pub fn changed(&self) -> u64 {
        self.added + self.deleted
    }
}

/// A marker on a line the range added.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StandIn {
    pub file:   String,
    pub line:   u64,
    pub marker: String,
    pub text:   String,
}

/// The crate a path belongs to: the directory after a `crates/` segment.
pub fn unit_of(path: &str) -> &str {
    let parts: Vec<&str> = path.split('/').collect();
    match parts.iter().position(|p| *p == "crates") {
        Some(i) if i + 2 < parts.len() => parts[i + 1],
        _ => ROOT_UNIT,
    }
}

/// Whether a path is prose: markdown, a markdown template, or under `docs/`.
pub fn kind_of(path: &str) -> PartitionKind {
    if path.ends_with(".md") || path.ends_with(".md.tmpl") || path.starts_with("docs/") {
        PartitionKind::Document
    } else {
        PartitionKind::Source
    }
}

/// Whether stand-ins are read in a path. Notes, design round histories and
/// patches quote other people's lines and are never read; a document is not
/// read; every other file is, data and configuration included.
pub fn is_read(path: &str) -> bool {
    let under = |dir: &str| path.starts_with(dir) || path.contains(&format!("/{dir}"));
    !(under("mock/research/")
        || under("mock/design_rounds/")
        || path.ends_with(".patch")
        || path.ends_with(".history"))
        && kind_of(path) == PartitionKind::Source
}

/// Resolve both ends and refuse a base the head does not contain.
fn resolve(root: &Path, base: &str, head: &str) -> Result<(String, String), MilestoneError> {
    let b = commit(root, base)?;
    let h = commit(root, head)?;
    if !contains(root, &h, &b)? {
        return Err(MilestoneError::NotAncestor {
            base: base.to_string(),
            head: head.to_string(),
        });
    }
    Ok((b, h))
}

/// The words that have git count the added and deleted lines of each file, a file that moved as one
/// taken away and one new, by git's own diff.
pub(crate) const NUMSTAT: [&str; 3] = ["--numstat", "--no-renames", "--no-ext-diff"];

/// The path, the added and the deleted lines of one record of that count, or none for a record that is
/// not one. A binary file has `-` for both and adds none.
pub(crate) fn counted(record: &str) -> Option<(&str, u64, u64)> {
    let mut fields = record.splitn(3, '\t');
    let (added, deleted, path) = (fields.next()?, fields.next()?, fields.next()?);
    Some((
        path,
        added.parse().unwrap_or(0),
        deleted.parse().unwrap_or(0),
    ))
}

/// The files changed between two commits with their added and deleted lines.
pub(crate) fn numstat(
    root: &Path,
    spec: &[&str],
) -> Result<Vec<(String, u64, u64)>, MilestoneError> {
    let raw = git(root, &[&["diff", "-z"], &NUMSTAT[..], spec].concat())?;
    Ok(raw
        .split('\0')
        .filter_map(counted)
        .map(|(path, added, deleted)| (path.to_string(), added, deleted))
        .collect())
}

/// The range split by crate and kind, the most changed first.
pub fn partition(root: &Path, base: &str, head: &str) -> Result<Vec<Partition>, MilestoneError> {
    let (b, h) = resolve(root, base, head)?;
    let mut by: BTreeMap<(String, PartitionKind), Partition> = BTreeMap::new();
    for (path, added, deleted) in numstat(root, &[&b, &h])? {
        let key = (unit_of(&path).to_string(), kind_of(&path));
        let p = by.entry(key.clone()).or_insert_with(|| {
            Partition {
                unit:    key.0.clone(),
                kind:    key.1,
                files:   0,
                added:   0,
                deleted: 0,
            }
        });
        p.files += 1;
        p.added += added;
        p.deleted += deleted;
    }
    let mut parts: Vec<Partition> = by.into_values().collect();
    parts.sort_by_key(|p| std::cmp::Reverse(p.changed()));
    Ok(parts)
}

/// The text of a line after its comment opener: `//`, `/*`, `#` and a space, or
/// `<!--`, or the text of a block comment's continuation line, `* ` and text.
fn comment_of(line: &str) -> Option<&str> {
    // a continuation is `*` and a space and then text; `*self` is code
    if let Some(rest) = line.trim_start().strip_prefix("* ") {
        return Some(rest);
    }
    ["//", "/*", "# ", "<!--"]
        .iter()
        .filter_map(|o| line.find(o).map(|i| &line[i + o.len() ..]))
        .max_by_key(|rest| rest.len())
}

/// The first marker a line carries, by the order of [`MARKERS`].
pub fn marker_of(line: &str) -> Option<&'static str> {
    let comment = comment_of(line).map(|c| c.to_lowercase().replace(ORDERING, ""));
    MARKERS.iter().find_map(|(m, in_comment)| {
        let hit = if *in_comment {
            comment
                .as_deref()
                .is_some_and(|c| c.contains(&m.to_lowercase()))
        } else {
            line.contains(m)
        };
        hit.then_some(*m)
    })
}

/// Every marker on a line the range added, by file and line in the head.
pub fn stand_ins(root: &Path, base: &str, head: &str) -> Result<Vec<StandIn>, MilestoneError> {
    let (b, h) = resolve(root, base, head)?;
    let shape = Shape {
        context: 0,
        // a marker in a file that moved is one the range added there
        moved:   false,
    };
    let patch = patch::read(root, shape, &[&b, &h], &[])?;
    let mut found: Vec<StandIn> = patch
        .files
        .iter()
        .filter(|file| is_read(&file.path))
        .flat_map(|file| file.hunks().map(move |hunk| (file, hunk)))
        .flat_map(|(file, hunk)| patch.added(hunk).map(move |added| (file, added)))
        .filter_map(|(file, (line, text))| {
            Some(StandIn {
                file: file.path.clone(),
                line,
                marker: marker_of(text)?.to_string(),
                text: text.trim().to_string(),
            })
        })
        .collect();
    found.sort_by(|x, y| (&x.file, x.line).cmp(&(&y.file, y.line)));
    Ok(found)
}
