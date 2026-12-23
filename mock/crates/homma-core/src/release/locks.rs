//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The lock files a bump moves: the root's, and that of every other cargo workspace in the
//! repository that takes a bumped package by path, since its lock names the version of each.

use std::path::Path;

use homma_api::RepoKind;

use super::gate::Runner;
use super::plan::PlanError;
use super::run::ReleaseError;
use super::workspace::Layout;
use super::{git, lines, toml_doc, tree, version_lines};

/// The arguments cargo moves a lock with: the versions of its workspace's own packages and of what
/// it takes by path, nothing fetched and no other package moved.
const UPDATE: [&str; 3] = ["update", "--workspace", "--offline"];

/// Every lock a bump moves, relative to the root, the root's own first where there is one: each
/// one git tracks that has a manifest beside it and names a package whose version the bump writes.
pub fn moving(root: &Path, kind: RepoKind, layout: &Layout) -> Result<Vec<String>, PlanError> {
    let mut out = Vec::new();
    if !kind.has_crate() {
        return Ok(out);
    }
    if root.join(lines::LOCK).is_file() {
        out.push(lines::LOCK.to_string());
    }
    let mut bumped = Vec::new();
    for manifest in version_lines::written(root, layout)? {
        bumped.extend(package_name(root, &manifest));
    }
    for lock in git::tracked(root, &[&format!(":(glob)**/{}", lines::LOCK)])? {
        let manifest = tree::join(lines::dir_of(&lock), "Cargo.toml");
        if lock != lines::LOCK
            && root.join(manifest).is_file()
            && std::fs::read_to_string(root.join(&lock)).is_ok_and(|text| names(&text, &bumped))
        {
            out.push(lock);
        }
    }
    Ok(out)
}

/// The name of the package the manifest at `manifest` declares, or none where it declares none.
fn package_name(root: &Path, manifest: &str) -> Option<String> {
    let text = std::fs::read_to_string(root.join(manifest)).ok()?;
    toml_doc::read(&text, |doc| {
        doc.get(["package", "name"])
            .and_then(|e| toml_doc::string(&e))
    })
    .ok()?
}

/// Whether the lock `lock` names one of `packages` as cargo names a package taken by path, with no
/// `source`. One that does not read as toml names none.
fn names(lock: &str, packages: &[String]) -> bool {
    toml_doc::read(lock, |doc| {
        doc.root().child("package").is_some_and(|all| {
            all.children().any(|p| {
                p.child("source").is_none()
                    && p.child("name")
                        .and_then(|n| toml_doc::string(&n))
                        .is_some_and(|n| packages.contains(&n))
            })
        })
    })
    .unwrap_or(false)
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
