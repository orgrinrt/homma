//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What a repo releases as: one version in its root manifest, or a virtual
//! cargo workspace whose members carry their own, released as a set with a
//! primary whose version and tags are the release's and riders that publish
//! when their manifests moved.

use std::fmt;
use std::path::Path;

use homma_api::{RepoKind, Version};

use super::git::{self, GitError};
use super::{lines, packages, publish};

/// A member of a virtual workspace: its package name and its manifest,
/// relative to the root with `/` between parts, as git names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub name:     String,
    pub manifest: String,
}

/// How a repo's version is held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Layout {
    /// One version, in the root manifests.
    Single,
    /// A virtual workspace: the primary's version is the release's, and every
    /// other publishable member rides.
    Set {
        primary: Member,
        riders:  Vec<Member>,
    },
}

/// A virtual workspace whose primary cannot be told: no member is named as
/// the repo, and of the members on the repo's line not exactly one is
/// depended on by none of the others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoPrimary {
    pub repo:    String,
    /// Every publishable member, in member order.
    pub members: Vec<String>,
    /// The members on the repo's line that no other of them depends on.
    pub tops:    Vec<String>,
}

impl fmt::Display for NoPrimary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "a virtual workspace releases as its member named `{}`, else as the one publishable \
             member on its line that no other depends on, and its publishable members are ",
            self.repo
        )?;
        if self.members.is_empty() {
            return f.write_str("none");
        }
        f.write_str(&self.members.join(", "))?;
        if self.tops.is_empty() {
            f.write_str(", each of them depended on by another")?;
        } else {
            let tops: Vec<String> = self.tops.iter().map(|t| format!("`{t}`")).collect();
            write!(f, ", of which {} are depended on by none", tops.join(", "))?;
        }
        write!(
            f,
            ": name the one to release as `{}`, or put each other on a line of its own with `{} = \
             false` in the `{}` of its directory",
            self.repo,
            lines::SHARED_VERSION,
            lines::DECLARATION
        )
    }
}

impl std::error::Error for NoPrimary {}

/// Whether the root manifest at `root` is a virtual workspace: a
/// `[workspace]` with no `[package]` and no `[workspace.package] version`.
pub fn is_virtual(text: &str) -> bool {
    let Ok(doc) = toml::from_str::<toml::Value>(text) else {
        return false;
    };
    let ws = doc.get("workspace");
    ws.is_some()
        && doc.get("package").is_none()
        && ws
            .and_then(|w| w.get("package"))
            .and_then(|p| p.get("version"))
            .is_none()
}

/// The layout at `root`, the repository the workspace manifest names `repo`.
/// The primary of a set is the member named `repo`, else the one publishable
/// member on the repo's line that no other of them depends on; the clone's
/// directory name says nothing.
pub fn layout(root: &Path, kind: RepoKind, repo: &str) -> Result<Layout, NoPrimary> {
    let text = std::fs::read_to_string(root.join("Cargo.toml")).unwrap_or_default();
    if !kind.has_crate() || !is_virtual(&text) {
        return Ok(Layout::Single);
    }
    let repo = repo.to_string();
    let mut members: Vec<Member> = packages::members(root)
        .into_iter()
        .map(|(name, manifest)| {
            Member {
                name,
                manifest,
            }
        })
        .collect();
    if let Some(i) = members.iter().position(|m| m.name == repo) {
        let primary = members.remove(i);
        return Ok(Layout::Set {
            primary,
            riders: members,
        });
    }
    let tops = tops(root, &members);
    let at = match tops.as_slice() {
        [top] => members.iter().position(|m| m.name == *top),
        _ => None,
    };
    match at {
        Some(i) => {
            let primary = members.remove(i);
            Ok(Layout::Set {
                primary,
                riders: members,
            })
        },
        None => {
            Err(NoPrimary {
                repo,
                members: members.into_iter().map(|m| m.name).collect(),
                tops,
            })
        },
    }
}

/// The members on the repo's line, not on a line of their own, that no other
/// of them depends on, by the edges the publish order reads, in member order.
fn tops(root: &Path, members: &[Member]) -> Vec<String> {
    // a `release.toml` that does not read declares nothing here; the plan
    // refuses it by name before anything moves
    let own = lines::own(root).unwrap_or_default();
    let shared: Vec<String> = members
        .iter()
        .filter(|m| !own.iter().any(|o| o.name == m.name))
        .map(|m| m.name.clone())
        .collect();
    let deps = publish::crate_deps(root, &shared);
    shared
        .iter()
        .filter(|n| !deps.values().any(|on| on.contains(n)))
        .cloned()
        .collect()
}

/// `[package] version` of a member manifest's text.
pub fn package_version(text: &str) -> Option<Version> {
    let doc = toml::from_str::<toml::Value>(text).ok()?;
    doc.get("package")?.get("version")?.as_str()?.parse().ok()
}

/// The version a member's manifest carries at `rev`, or none where it is not
/// there or carries none.
pub fn version_at(root: &Path, rev: &str, manifest: &str) -> Result<Option<Version>, GitError> {
    Ok(git::show(root, rev, manifest)?.and_then(|t| package_version(&t)))
}

/// The version a member's manifest carries in the tree.
pub fn version_in_tree(root: &Path, member: &Member) -> Option<Version> {
    std::fs::read_to_string(root.join(&member.manifest))
        .ok()
        .and_then(|t| package_version(&t))
}

/// Write `version` into a member's `[package] version`, in place.
pub fn write_version(root: &Path, member: &Member, version: &Version) -> std::io::Result<()> {
    let path = root.join(&member.manifest);
    let text = std::fs::read_to_string(&path)?;
    let mut doc: toml_edit::DocumentMut = text
        .parse()
        .map_err(|e: toml_edit::TomlError| std::io::Error::other(e.to_string()))?;
    let item = doc
        .get_mut("package")
        .and_then(|p| p.get_mut("version"))
        .ok_or_else(|| std::io::Error::other(format!("{}: no version", member.manifest)))?;
    let decor = item.as_value().map(|v| v.decor().clone());
    let mut value = toml_edit::Value::from(version.to_string());
    if let Some(d) = decor {
        *value.decor_mut() = d;
    }
    *item = toml_edit::Item::Value(value);
    std::fs::write(&path, doc.to_string())
}

#[cfg(test)]
#[path = "workspace_primary_tests.rs"]
mod primary_tests;
