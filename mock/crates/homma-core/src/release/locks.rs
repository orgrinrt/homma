//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The lock files a bump moves: the root's, and that of every other cargo workspace in the
//! repository that takes a bumped package by path, since its lock names the version of each.

use std::io::ErrorKind;
use std::path::Path;

use homma_api::{RepoKind, Version};

use super::gate::Runner;
use super::plan::PlanError;
use super::run::ReleaseError;
use super::version_lines::Moving;
use super::workspace::Layout;
use super::{git, lines, toml_doc, tree, version_lines};

/// The arguments cargo moves a lock with: the versions of its workspace's own packages and of what
/// it takes by path, nothing fetched and no other package moved.
const UPDATE: [&str; 3] = ["update", "--workspace", "--offline"];

/// Every lock a bump moves, relative to the root, the root's own first where there is one: each
/// one git tracks that has a manifest beside it and names a package whose version the bump writes, at
/// the version `from` it moves from.
pub fn moving(
    root: &Path,
    kind: RepoKind,
    layout: &Layout,
    from: &Version,
) -> Result<Vec<String>, PlanError> {
    let mut out = Vec::new();
    if !kind.has_crate() {
        return Ok(out);
    }
    if root.join(lines::LOCK).is_file() {
        out.push(lines::LOCK.to_string());
    }
    let bumped = version_lines::bumped(root, layout)?;
    let from = from.to_string();
    for lock in git::tracked(root, &[&format!(":(glob)**/{}", lines::LOCK)])? {
        if lock == lines::LOCK {
            continue;
        }
        let manifest = tree::join(lines::dir_of(&lock), "Cargo.toml");
        let there = |path: &str| root.join(path).is_file();
        let text = match std::fs::read_to_string(root.join(&lock)) {
            Err(e) if e.kind() == ErrorKind::NotFound => git::show(root, "", &lock)?,
            text => text.ok(),
        };
        let beside =
            there(&manifest) || !git::tracked(root, &[&git::literal(&manifest)])?.is_empty();
        if !beside || !text.is_some_and(|text| !names(&text, &bumped, &from).is_empty()) {
            continue;
        }
        if !there(&lock) || !there(&manifest) {
            return Err(PlanError::LockNotThere(lock));
        }
        out.push(lock);
    }
    Ok(out)
}

/// The names among `packages` that the lock `lock` holds at `version` as cargo names a package taken
/// by path, with no `source`. One that does not read as toml names none.
fn names(lock: &str, packages: &[Moving], version: &str) -> Vec<String> {
    toml_doc::read(lock, |doc| {
        let Some(all) = doc.root().child("package") else {
            return Vec::new();
        };
        all.children()
            .filter(|p| p.child("source").is_none())
            .filter_map(|p| {
                let held = |key: &str| p.child(key).and_then(|e| toml_doc::string(&e));
                held("name").filter(|_| held("version").as_deref() == Some(version))
            })
            .filter(|name| packages.iter().any(|m| m.name == *name))
            .collect()
    })
    .unwrap_or_default()
}

/// A lock cargo has brought to the versions a bump wrote.
pub struct Updated {
    lock:   String,
    /// The bumped packages it names at the version moved from all the same: each is another package
    /// of that name, whose manifest the bump does not write.
    copies: Vec<String>,
}

/// The lock at `lock` brought to the versions its workspace's manifests carry now, the bump of
/// `layout` moving from `from`, refused with what cargo said where it could not be.
pub fn update(
    runner: &dyn Runner,
    root: &Path,
    layout: &Layout,
    from: &Version,
    lock: &str,
) -> Result<Updated, ReleaseError> {
    let said = match runner.run(&root.join(lines::dir_of(lock)), "cargo", &UPDATE, &[]) {
        Ok(out) if out.ok() => {
            return Ok(Updated {
                lock:   lock.to_string(),
                copies: behind(root, layout, from, lock)?.unwrap_or_default(),
            });
        },
        Ok(out) => out.log(),
        Err(e) => e.to_string(),
    };
    Err(ReleaseError::Lock {
        lock: lock.to_string(),
        said,
    })
}

impl Updated {
    /// What is wrong with this lock once something else ran, or none: it is gone, or it names a
    /// bumped package at the version moved from that it did not name there when it was updated.
    pub fn undone(
        &self,
        root: &Path,
        layout: &Layout,
        from: &Version,
    ) -> Result<Option<String>, ReleaseError> {
        let lock = &self.lock;
        let Some(behind) = behind(root, layout, from, lock)? else {
            return Ok(Some(format!("{lock} is gone")));
        };
        Ok(behind
            .iter()
            .find(|name| !self.copies.contains(name))
            .map(|name| format!("{lock} names {name} at {from} again")))
    }
}

/// The bumped packages the lock at `lock` names at `from`, or none where there is no such file.
fn behind(
    root: &Path,
    layout: &Layout,
    from: &Version,
    lock: &str,
) -> Result<Option<Vec<String>>, ReleaseError> {
    match std::fs::read_to_string(root.join(lock)) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
        Ok(text) => {
            let bumped = version_lines::bumped(root, layout)?;
            Ok(Some(names(&text, &bumped, &from.to_string())))
        },
    }
}

#[cfg(test)]
#[path = "locks_tests.rs"]
mod tests;
