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
        if !beside || !text.is_some_and(|text| names(&text, &bumped, &from)) {
            continue;
        }
        if !there(&lock) || !there(&manifest) {
            return Err(PlanError::LockNotThere(lock));
        }
        out.push(lock);
    }
    Ok(out)
}

/// Whether the lock `lock` names one of `packages` at `version` as cargo names a package taken by path,
/// with no `source`. One that does not read as toml names none.
fn names(lock: &str, packages: &[Moving], version: &str) -> bool {
    toml_doc::read(lock, |doc| {
        doc.root().child("package").is_some_and(|all| {
            all.children().any(|p| {
                let held = |key: &str| p.child(key).and_then(|e| toml_doc::string(&e));
                p.child("source").is_none()
                    && held("version").as_deref() == Some(version)
                    && held("name").is_some_and(|n| packages.iter().any(|m| m.name == n))
            })
        })
    })
    .unwrap_or(false)
}

/// What is wrong with the lock at `lock` once a bump from `from` moved it and something else ran:
/// it is gone, or it names a bumped package at that version still.
pub fn undone(
    root: &Path,
    layout: &Layout,
    from: &Version,
    lock: &str,
) -> Result<Option<String>, ReleaseError> {
    match std::fs::read_to_string(root.join(lock)) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Some(format!("{lock} is gone"))),
        Err(e) => Err(e.into()),
        Ok(text) => {
            let bumped = version_lines::bumped(root, layout)?;
            let behind = names(&text, &bumped, &from.to_string());
            Ok(behind.then(|| format!("{lock} names a bumped package at {from} again")))
        },
    }
}

/// The lock at `lock` brought to the versions its workspace's manifests carry now, refused with
/// what cargo said where it could not be.
pub fn update(runner: &dyn Runner, root: &Path, lock: &str) -> Result<(), ReleaseError> {
    let said = match runner.run(&root.join(lines::dir_of(lock)), "cargo", &UPDATE, &[]) {
        Ok(out) if out.ok() => return Ok(()),
        Ok(out) => out.log(),
        Err(e) => e.to_string(),
    };
    Err(ReleaseError::Lock {
        lock: lock.to_string(),
        said,
    })
}

#[cfg(test)]
#[path = "locks_tests.rs"]
mod tests;
