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
/// it takes by path, each to what its manifest says now, and nothing fetched.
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

/// The locks of a bump of `layout` at `root` that moves from one version to another, as they are
/// moved and read again.
pub struct Locks<'a> {
    root:   &'a Path,
    layout: &'a Layout,
    from:   &'a Version,
    to:     &'a Version,
}

/// A lock cargo has brought to the versions a bump wrote, and what it named then.
pub struct Updated {
    lock:  String,
    named: Option<Named>,
}

/// The bumped packages a lock names at each version of the bump. One at the version moved from is
/// another package of that name, whose manifest the bump does not write.
struct Named {
    from: Vec<String>,
    to:   Vec<String>,
}

impl<'a> Locks<'a> {
    pub fn new(root: &'a Path, layout: &'a Layout, from: &'a Version, to: &'a Version) -> Self {
        Self {
            root,
            layout,
            from,
            to,
        }
    }

    /// The lock at `lock` brought to the versions its workspace's manifests carry now, refused with
    /// what cargo said where it could not be.
    pub fn update(&self, runner: &dyn Runner, lock: &str) -> Result<Updated, ReleaseError> {
        let dir = self.root.join(lines::dir_of(lock));
        let said = match runner.run(&dir, "cargo", &UPDATE, &[]) {
            Ok(out) if out.ok() => {
                return Ok(Updated {
                    lock:  lock.to_string(),
                    named: self
                        .text(lock)?
                        .map(|t| self.named(&t))
                        .transpose()?
                        .flatten(),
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

    /// What is wrong with `updated` once something else ran, or none: it is gone, it holds no
    /// package any more, or it names a bumped package at the version moved from that it did not name
    /// there then, or named at the new one beside it and names there no more.
    pub fn undone(&self, updated: &Updated) -> Result<Option<String>, ReleaseError> {
        let lock = &updated.lock;
        let Some(text) = self.text(lock)? else {
            return Ok(Some(format!("{lock} is gone")));
        };
        let was = updated.named.as_ref();
        let Some(is) = self.named(&text)? else {
            return Ok(was.map(|_| format!("{lock} holds no package any more")));
        };
        let went_back = |name: &&String| {
            was.is_none_or(|was| {
                !was.from.contains(name) || (was.to.contains(name) && !is.to.contains(name))
            })
        };
        Ok(is
            .from
            .iter()
            .find(went_back)
            .map(|name| format!("{lock} names {name} at {} again", self.from)))
    }

    /// The text of the lock at `lock`, none where there is no such file.
    fn text(&self, lock: &str) -> Result<Option<String>, ReleaseError> {
        match std::fs::read_to_string(self.root.join(lock)) {
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
            Ok(text) => Ok(Some(text)),
        }
    }

    /// The bumped packages the lock `text` names, none where it holds no package, one that does not
    /// read as toml among them.
    fn named(&self, text: &str) -> Result<Option<Named>, ReleaseError> {
        let packages = |doc: tomlfuse_parse::Document<'_, '_>| {
            doc.root()
                .child("package")
                .is_some_and(|all| all.children().next().is_some())
        };
        if !toml_doc::read(text, packages).unwrap_or(false) {
            return Ok(None);
        }
        let bumped = version_lines::bumped(self.root, self.layout)?;
        Ok(Some(Named {
            from: names(text, &bumped, &self.from.to_string()),
            to:   names(text, &bumped, &self.to.to_string()),
        }))
    }
}

#[cfg(test)]
#[path = "locks_tests.rs"]
mod tests;
