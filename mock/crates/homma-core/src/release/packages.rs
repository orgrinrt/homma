//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What a repo publishes and what the registries say about it: the package
//! names read off the manifests, the tag convention, and the published
//! versions fetched once so the check and the plan read the same answer.

use std::collections::BTreeMap;
use std::path::Path;

use homma_api::{RepoKind, Version};

use super::registry::{self, Registry};
use super::toml_doc;
use super::tree::{self, Tree, WorkingTree};

/// What the registries answered, so the check reads them once and a test can
/// hand in canned answers.
#[derive(Debug, Default, Clone)]
pub struct Published {
    /// Per package name on each registry, in publish order.
    pub versions: BTreeMap<(Registry, String), Vec<Version>>,
    /// Per package name on each registry, the yanked versions, which keep
    /// their slot though nothing installs them.
    pub yanked:   BTreeMap<(Registry, String), Vec<Version>>,
}

impl Published {
    /// The versions `package` has on `registry`, in publish order, or none
    /// where the registry was not asked or has no such package.
    pub fn get(&self, registry: Registry, package: &str) -> Option<&Vec<Version>> {
        self.versions.get(&(registry, package.to_string()))
    }

    /// Whether `registry` holds any version of `package`, live or yanked.
    pub fn holds(&self, registry: Registry, package: &str) -> bool {
        self.get(registry, package).is_some_and(|v| !v.is_empty())
            || self
                .yanked
                .get(&(registry, package.to_string()))
                .is_some_and(|y| !y.is_empty())
    }
}

/// The packages a repo ships, by registry, read off its manifests.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Packages {
    pub crates: Vec<String>,
    pub jsr:    Option<String>,
    pub npm:    Option<String>,
}

impl Packages {
    /// Every registry and package name this repo ships to.
    pub fn each(&self) -> Vec<(Registry, String)> {
        let mut out: Vec<(Registry, String)> = self
            .crates
            .iter()
            .map(|c| (Registry::CratesIo, c.clone()))
            .collect();
        if let Some(j) = &self.jsr {
            out.push((Registry::Jsr, j.clone()));
        }
        if let Some(n) = &self.npm {
            out.push((Registry::Npm, n.clone()));
        }
        out
    }
}

/// Read the packages off the manifests: every publishable crate the
/// workspace names, the jsr name in `deno.json`, and the npm name in a root
/// `package.json` where one is kept.
pub fn packages(root: &Path, repo_kind: RepoKind) -> Packages {
    let mut out = Packages::default();
    if repo_kind.has_crate() {
        out.crates = crate_names(root);
    }
    if repo_kind.has_deno() {
        if let Ok(text) = std::fs::read_to_string(root.join("deno.json")) {
            if let Ok(doc) = serde_json::from_str::<serde_json::Value>(&text) {
                out.jsr = doc.get("name").and_then(|n| n.as_str()).map(str::to_string);
            }
        }
        if let Ok(text) = std::fs::read_to_string(root.join("package.json")) {
            if let Ok(doc) = serde_json::from_str::<serde_json::Value>(&text) {
                out.npm = doc.get("name").and_then(|n| n.as_str()).map(str::to_string);
            }
        }
    }
    out
}

fn crate_names(root: &Path) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(root.join("Cargo.toml")) else {
        return Vec::new();
    };
    let Ok(doc) = toml::from_str::<toml::Value>(&text) else {
        return Vec::new();
    };
    let mut names = Vec::new();
    if let Some(pkg) = doc.get("package") {
        if publishable(pkg) {
            if let Some(n) = pkg.get("name").and_then(|n| n.as_str()) {
                names.push(n.to_string());
            }
        }
    }
    for (n, _) in members(root) {
        if !names.contains(&n) {
            names.push(n);
        }
    }
    names
}

fn publishable(pkg: &toml::Value) -> bool {
    pkg.get("publish")
        .map(|p| p.as_bool() != Some(false))
        .unwrap_or(true)
}

/// Every publishable member the root manifest's `[workspace] members` names,
/// with its manifest relative to the root, `/` between parts, in member order.
pub fn members(root: &Path) -> Vec<(String, String)> {
    let Ok(text) = std::fs::read_to_string(root.join("Cargo.toml")) else {
        return Vec::new();
    };
    let Ok(doc) = toml::from_str::<toml::Value>(&text) else {
        return Vec::new();
    };
    let entries = doc
        .get("workspace")
        .and_then(|w| w.get("members"))
        .and_then(|m| m.as_array())
        .cloned()
        .unwrap_or_default();
    let tree = WorkingTree::new(root);
    let mut out: Vec<(String, String)> = Vec::new();
    for m in entries.iter().filter_map(|m| m.as_str()) {
        let Ok(dirs) = expand_member(&tree, m);
        for dir in dirs {
            let manifest = tree::join(&dir, "Cargo.toml");
            let Ok(t) = std::fs::read_to_string(root.join(&manifest)) else {
                continue;
            };
            let Ok(d) = toml::from_str::<toml::Value>(&t) else { continue };
            let Some(pkg) = d.get("package") else { continue };
            if !publishable(pkg) {
                continue;
            }
            let Some(n) = pkg.get("name").and_then(|n| n.as_str()) else { continue };
            if out.iter().any(|(x, _)| x == n) {
                continue;
            }
            out.push((n.to_string(), manifest));
        }
    }
    out
}

/// One publishable crate of a cargo repo: its name, its version where it has
/// one, a member's `version.workspace = true` read as the root's
/// `[workspace.package] version`, and its manifest relative to the root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crate {
    pub name:     String,
    pub version:  Option<String>,
    pub manifest: String,
}

/// Every crate of the working tree at `root`, as `crates_in` lists them.
pub fn crates(root: &Path) -> Vec<Crate> {
    crates_in(&WorkingTree::new(root)).unwrap_or_else(|never| match never {})
}

/// Every crate of `tree` not marked `publish = false`, the root's own
/// `[package]` first and then each member, a name read once.
pub fn crates_in<T: Tree>(tree: &T) -> Result<Vec<Crate>, T::Error> {
    let Some(doc) = read_toml(tree, "Cargo.toml")? else {
        return Ok(Vec::new());
    };
    let inherited = doc
        .get("workspace")
        .and_then(|w| w.get("package"))
        .and_then(|p| p.get("version"))
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let mut out: Vec<Crate> = Vec::new();
    let mut take = |pkg: &toml::Value, manifest: String| {
        if !publishable(pkg) {
            return;
        }
        let Some(name) = pkg.get("name").and_then(|n| n.as_str()) else { return };
        if out.iter().any(|c| c.name == name) {
            return;
        }
        let version = match pkg.get("version") {
            Some(toml::Value::String(v)) => Some(v.clone()),
            Some(toml::Value::Table(t))
                if t.get("workspace").and_then(|w| w.as_bool()) == Some(true) =>
            {
                inherited.clone()
            },
            _ => None,
        };
        out.push(Crate {
            name: name.to_string(),
            version,
            manifest,
        });
    };
    if let Some(pkg) = doc.get("package") {
        take(pkg, "Cargo.toml".to_string());
    }
    for manifest in member_manifests_in(tree)? {
        if let Some(pkg) = read_toml(tree, &manifest)?
            .as_ref()
            .and_then(|d| d.get("package"))
        {
            take(pkg, manifest);
        }
    }
    Ok(out)
}

/// Every manifest the working tree's root `[workspace] members` names, as
/// `member_manifests_in` lists them.
pub fn member_manifests(root: &Path) -> Vec<String> {
    member_manifests_in(&WorkingTree::new(root)).unwrap_or_else(|never| match never {})
}

/// Every manifest the root's `[workspace] members` names in `tree`, globs
/// expanded and `.` left out since the root is read on its own, relative to
/// the root.
pub fn member_manifests_in<T: Tree>(tree: &T) -> Result<Vec<String>, T::Error> {
    let Some(doc) = read_toml(tree, "Cargo.toml")? else {
        return Ok(Vec::new());
    };
    let entries = doc
        .get("workspace")
        .and_then(|w| w.get("members"))
        .and_then(|m| m.as_array())
        .cloned()
        .unwrap_or_default();
    let mut out = Vec::new();
    for m in entries
        .iter()
        .filter_map(|m| m.as_str())
        .filter(|m| *m != ".")
    {
        for dir in expand_member(tree, m)? {
            let manifest = tree::join(&dir, "Cargo.toml");
            if tree.holds(&manifest)? {
                out.push(manifest);
            }
        }
    }
    Ok(out)
}

/// The text of `path` in `tree` as toml, or none where the tree holds no such
/// file or it is not toml.
fn read_toml<T: Tree>(tree: &T, path: &str) -> Result<Option<toml::Value>, T::Error> {
    Ok(tree.read(path)?.and_then(|t| toml::from_str(&t).ok()))
}

/// A member entry is a path or a path ending in `/*`, each directory as the
/// path `tree` names it.
fn expand_member<T: Tree>(tree: &T, member: &str) -> Result<Vec<String>, T::Error> {
    match member.strip_suffix("/*") {
        Some(parent) => tree.dirs(&tree::normal(parent)),
        None => Ok(vec![tree::normal(member)]),
    }
}

/// The name `[package]` gives the package whose manifest is at `manifest`, or
/// none where it declares none.
pub fn declared_name(root: &Path, manifest: &str) -> Option<String> {
    let text = std::fs::read_to_string(root.join(manifest)).ok()?;
    toml_doc::read(&text, |doc| {
        doc.get(["package", "name"])
            .and_then(|e| toml_doc::string(&e))
    })
    .ok()?
}

/// The name of the tag for `version`, following the repo's own convention:
/// `v` where its tags carry one, bare where they do not, `v` where it has
/// none yet.
pub fn tag_name(tags: &[String], version: &Version) -> String {
    tag_name_or(tags, version, "v")
}

/// Like `tag_name`, naming a repo with no version tag yet with `fresh` in front.
/// A tag that is no version says nothing of the style.
pub fn tag_name_or(tags: &[String], version: &Version, fresh: &str) -> String {
    if !tags.iter().any(|t| t.parse::<Version>().is_ok()) {
        return format!("{fresh}{version}");
    }
    let prefixed = tags.iter().any(|t| {
        t.strip_prefix('v')
            .is_some_and(|r| r.parse::<Version>().is_ok())
    });
    if prefixed { format!("v{version}") } else { version.to_string() }
}

/// The version a tag names, with or without a `v`.
pub fn tag_version(tag: &str) -> Option<Version> {
    tag.strip_prefix('v').unwrap_or(tag).parse().ok()
}

/// Ask every registry the repo ships to.
pub fn fetch_published(packages: &Packages) -> Result<Published, registry::Unreachable> {
    let mut out = Published::default();
    for (reg, name) in packages.each() {
        let h = registry::holding(reg, &name)?;
        out.versions.insert((reg, name.clone()), h.live);
        if !h.yanked.is_empty() {
            out.yanked.insert((reg, name), h.yanked);
        }
    }
    Ok(out)
}

#[cfg(test)]
#[path = "packages_tests.rs"]
mod tests;
