//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Where the rows came from: a start composes from the checked-out head only.
//!
//! The rows of homma's kinds under `registry/`, the list files and the layers
//! of the manifest are read from the working tree, so a binding refuses while
//! any of them differs from `HEAD`, each named. A file under `registry/` is
//! judged by what it holds: it is refused where it holds rows of homma's kinds
//! in the head or in the working tree and the two differ, so a file of other
//! kinds' rows, which change all day, is never in the way. A file git ignores
//! is read by the registry all the same, and is refused where it holds such
//! rows. A layer of the manifest is refused where it is tracked and differs
//! from the head, or is added to the index and not in the head; one git does
//! not track at all is the overlay check's.
//!
//! This crate reaches no git of its own: the caller hands in git's status and
//! the head's copy of a file, read through its one reader of git.

use mockspace_registry::{Carrier, Kinds, Table};

use super::check::Refusal;
use super::content::{Content, REGISTRY_DIR};
use super::fields::{homma_kind, own_kinds};

/// How a path differs from `HEAD`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Change {
    /// Changed in the working tree and not staged.
    Modified,
    /// Changed and staged.
    Staged,
    /// Gone from the working tree or the index.
    Removed,
    /// Added to the index, and not in `HEAD`.
    Added,
    /// Not tracked, and not in `HEAD`.
    Untracked,
    /// Ignored by git, and read all the same.
    Ignored,
}

impl Change {
    const fn word(self) -> &'static str {
        match self {
            Self::Modified => "modified",
            Self::Staged => "staged",
            Self::Removed => "removed",
            Self::Added => "added to the index and not in the head",
            Self::Untracked => "new and not in the head",
            Self::Ignored => "ignored by git and read all the same, and not in the head",
        }
    }

    /// The change of one side of a status entry: the path itself, or where a
    /// rename or a copy came from.
    fn of(xy: &str) -> Self {
        let b = xy.as_bytes();
        let (x, y) = (b[0], b[1]);
        match (x, y) {
            (b'?', b'?') => Self::Untracked,
            (b'!', b'!') => Self::Ignored,
            (b'A', _) | (b'R' | b'C', _) | (_, b'R' | b'C') => Self::Added,
            (b'D', _) | (_, b'D') => Self::Removed,
            (b' ', _) => Self::Modified,
            _ => Self::Staged,
        }
    }
}

/// Refuse each layer of the manifest named in `untracked`, the layers git does
/// not track, that carries a hook row of the user place, `[surface] lists`, a
/// `[[registry.namespace]]` table declaring one of homma's kinds, `[start]
/// removal_roots` or `floor_programs`, a key under `[org]` or `[offices]`, or an
/// `unset` of a path under either, of either key of `[start]` or of `[start]` whole, one line a
/// table. A layer that is not TOML is
/// the manifest reader's to refuse.
pub fn overlay_check(content: &Content, untracked: &[String]) -> Vec<Refusal> {
    let kinds = own_kinds();
    let mut refused = Vec::new();
    for (label, text) in content.layers() {
        if !untracked.contains(label) {
            continue;
        }
        let Ok(table) = text.parse::<toml::Table>() else {
            continue;
        };
        let refuse = |what: &str| {
            Refusal::new(format!(
                "`{label}` is not tracked and carries {what}, which only a tracked layer may \
                 carry, since a change of it is a guarded one"
            ))
        };
        let user_hook = table
            .get("hooks")
            .and_then(toml::Value::as_table)
            .is_some_and(|events| {
                events.values().any(|rows| {
                    rows.as_array().is_some_and(|rows| {
                        rows.iter()
                            .any(|r| r.get("place").and_then(toml::Value::as_str) == Some("user"))
                    })
                })
            });
        if user_hook {
            refused.push(refuse("a hook row of the user place"));
        }
        if table.get("surface").and_then(|s| s.get("lists")).is_some() {
            refused.push(refuse("`[surface] lists`"));
        }
        let declared = table
            .get("registry")
            .and_then(|r| r.get("namespace"))
            .and_then(toml::Value::as_array)
            .map(|ns| {
                ns.iter()
                    .filter_map(|n| n.get("key").and_then(toml::Value::as_str))
                    .filter(|k| homma_kind(&kinds, k).is_some())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        for kind in declared {
            refused.push(refuse(&format!(
                "a declaration of `{kind}`, one of homma's kinds"
            )));
        }
        // The directories a removal may reach and the programs a removal never takes are what a
        // seat may lose, so a layer no commit carries sets neither.
        for key in START_GUARDED {
            if table.get("start").and_then(|s| s.get(key)).is_some() {
                refused.push(refuse(&format!("`[start] {key}`")));
            }
        }
        // The catalogue's entries and the offices are what a session's identity is answered from.
        for guarded in CATALOGUE {
            let held = table
                .get(guarded)
                .and_then(toml::Value::as_table)
                .is_some_and(|t| !t.is_empty());
            if held {
                refused.push(refuse(&format!("a key under `[{guarded}]`")));
            }
        }
        let unset: Vec<&str> = table
            .get("unset")
            .and_then(toml::Value::as_array)
            .map(|paths| paths.iter().filter_map(toml::Value::as_str).collect())
            .unwrap_or_default();
        for guarded in CATALOGUE {
            if unset
                .iter()
                .any(|path| path.split('.').next() == Some(guarded))
            {
                refused.push(refuse(&format!("an `unset` of a path under `[{guarded}]`")));
            }
        }
        // What may not be set may not be unset: dropping the roots or the floor programs, or the
        // table that holds them, takes the same protection away.
        for key in START_GUARDED {
            if unset.iter().any(|path| {
                let mut levels = path.split('.');
                levels.next() == Some("start") && levels.next() == Some(key)
            }) {
                refused.push(refuse(&format!("an `unset` of `[start] {key}`")));
            }
        }
        if unset.contains(&"start") {
            refused.push(refuse("an `unset` of `[start]` whole"));
        }
    }
    refused
}

/// The tables of the configuration an identity is answered from: the catalogue's entries and the
/// offices.
const CATALOGUE: [&str; 2] = ["org", "offices"];

/// The keys of `[start]` a layer no commit carries sets and unsets neither.
const START_GUARDED: [&str; 2] = ["removal_roots", "floor_programs"];

/// Whether `text`, the file at `path`, holds a row of one of homma's kinds, as
/// the registry's carrier of table files reads it and its kinds fold a kind's
/// name. A text the carrier cannot read holds none; the registry's load
/// refuses it where it is read.
fn holds_rows(kinds: &Kinds, path: &str, text: Option<&str>) -> bool {
    text.is_some_and(|t| {
        Table
            .read(path, t.as_bytes())
            .rows
            .iter()
            .any(|r| homma_kind(kinds, &r.kind).is_some())
    })
}

/// The arguments of `git status` the head check reads: untracked and ignored
/// files listed one by one, every file of an ignored directory among them, and
/// the paths `registry/`, the list files of
/// `lists` and every layer of the manifest.
pub fn head_status_args(content: &Content, lists: &[String]) -> Vec<String> {
    let mut paths: Vec<String> = ["--untracked-files=all", "--ignored=traditional", "--"]
        .map(String::from)
        .to_vec();
    paths.push(REGISTRY_DIR.to_string());
    paths.extend(lists.iter().cloned());
    paths.extend(content.layers().iter().map(|(l, _)| l.clone()));
    paths
}

/// Refuse every file under `registry/` that holds rows of homma's kinds and
/// differs from `HEAD`, every list file of `lists` and every layer of the
/// manifest that differs from it, one line each.
///
/// `status` is git's status asked with [`head_status_args`]: each entry's two columns, its path, and where a
/// rename or a copy came from. `head` gives a path's text in `HEAD`, or none
/// where `HEAD` does not hold it. This crate reaches no git of its own.
pub fn head_check<'a, E>(
    content: &Content,
    lists: &[String],
    status: impl IntoIterator<Item = (&'a str, &'a str, Option<&'a str>)>,
    head: impl Fn(&str) -> Result<Option<String>, E>,
) -> Result<Vec<Refusal>, E> {
    let root = content.root();
    let kinds = own_kinds();
    let layers: Vec<&str> = content.layers().iter().map(|(l, _)| l.as_str()).collect();
    let mut refused = Vec::new();
    for (xy, path, from) in status {
        let mut sides = vec![(path, Change::of(xy))];
        if let Some(old) = from {
            sides.push((old, Change::Removed));
        }
        for (path, change) in sides {
            if refuses(&kinds, root, path, change, lists, &layers, &head)? {
                refused.push(Refusal::new(format!(
                    "`{path}` is {} against the checked-out head, and a start composes from the \
                     head only: commit it or put it back",
                    change.word()
                )));
            }
        }
    }
    Ok(refused)
}

/// Whether `path`, changed by `change`, keeps a start from composing.
fn refuses<E>(
    kinds: &Kinds,
    root: &std::path::Path,
    path: &str,
    change: Change,
    lists: &[String],
    layers: &[&str],
    head: &impl Fn(&str) -> Result<Option<String>, E>,
) -> Result<bool, E> {
    if lists.iter().any(|l| l == path) {
        return Ok(true);
    }
    if layers.contains(&path) {
        return Ok(!matches!(change, Change::Untracked | Change::Ignored));
    }
    if !path.starts_with(REGISTRY_DIR) {
        return Ok(false);
    }
    let tree = || std::fs::read_to_string(root.join(path)).ok();
    let holds = |text: Option<String>| holds_rows(kinds, path, text.as_deref());
    Ok(match change {
        Change::Untracked | Change::Ignored | Change::Added => holds(tree()),
        Change::Removed => holds(head(path)?),
        Change::Modified | Change::Staged => holds(tree()) || holds(head(path)?),
    })
}
