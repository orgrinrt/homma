//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The short form of a change: a line for the whole, a line a file and a line a hunk. It is read from
//! the patch, with no model.

use std::borrow::Cow;

use homma_core::change::Change;
use homma_core::release::git::patch::{Became, FileChange, Hunk, Patch};

/// The characters of a hunk's heading that are shown.
const HEADING: usize = 80;

/// `path` as it is shown, on one line whatever it holds, and no two that are text alike.
pub fn shown(path: &str) -> Cow<'_, str> {
    let escaped = |c: char| c.is_control() || c == '\\';
    if !path.contains(escaped) {
        return path.into();
    }
    path.chars()
        .map(|c| if escaped(c) { c.escape_default().to_string() } else { c.to_string() })
        .collect()
}

/// `hunk` of `file` by the place `--hunk` takes.
pub fn place(file: &FileChange, hunk: &Hunk) -> String {
    format!("{}:{}", shown(&file.path), hunk.line)
}

/// What `file` is beside changed.
pub fn is(file: &FileChange) -> Vec<String> {
    let mut words = Vec::new();
    match &file.became {
        Became::Changed => {},
        Became::New => words.push("new".to_string()),
        Became::TakenAway => words.push("taken away".to_string()),
        Became::Moved(from) => words.push(format!("from {}", shown(from))),
        Became::OfAnotherType => words.push("of another type".to_string()),
    }
    if let Some((old, new)) = &file.mode {
        words.push(format!("mode {old} to {new}"));
    }
    if file.counts.is_none() {
        words.push("not text".to_string());
    }
    words
}

/// The lines added and taken away in `patch`.
pub fn counts(patch: &Patch) -> (u64, u64) {
    patch
        .files
        .iter()
        .filter_map(|file| file.counts)
        .fold((0, 0), |(a, d), (added, deleted)| (a + added, d + deleted))
}

/// What `hunk` is known by: git's heading, or the first line it changes that says anything.
pub fn heading(patch: &Patch, hunk: &Hunk) -> String {
    let said = if hunk.heading.is_empty() {
        patch
            .hunk(hunk)
            .lines()
            .skip(1)
            .filter_map(|line| line.strip_prefix(['+', '-']))
            .map(str::trim)
            .find(|line| !line.is_empty())
            .unwrap_or_default()
    } else {
        &hunk.heading
    };
    said.chars().take(HEADING).collect()
}

/// What a patch of the working tree does not tell of, a line each.
pub fn beside(change: &Change) -> String {
    let line = |what: &str, path: &String| format!("{what}: {}\n", shown(path));
    change
        .in_conflict
        .iter()
        .map(|path| line("in conflict", path))
        .chain(
            change
                .not_tracked
                .iter()
                .map(|path| line("not tracked", path)),
        )
        .collect()
}

/// The short form of `change`, whose patch is known by `digest`.
pub fn form(change: &Change, digest: &str) -> String {
    let patch = &change.patch;
    let (added, deleted) = counts(patch);
    let files = patch.files.len();
    let mut out = format!(
        "short form of patch {digest}, {} bytes: {files} file{}, +{added} -{deleted}\n",
        patch.bytes.len(),
        if files == 1 { "" } else { "s" },
    );
    out.push_str(&beside(change));
    for file in &patch.files {
        out.push_str(&shown(&file.path));
        if let Some((added, deleted)) = file.counts {
            out.push_str(&format!(" +{added} -{deleted}"));
        }
        for word in is(file) {
            out.push_str(&format!(", {word}"));
        }
        out.push('\n');
        for hunk in file.hunks() {
            let line = format!(
                "  {} +{} -{} {}",
                place(file, hunk),
                hunk.added,
                hunk.deleted,
                heading(patch, hunk)
            );
            out.push_str(line.trim_end());
            out.push('\n');
        }
    }
    out
}
