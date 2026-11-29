//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! Which crates each release tag's tree holds, listed once per check, and so
//! which tags the registry rows read a package at: a crate at the tags whose
//! tree holds a publishable manifest of its name, a jsr or npm package at
//! every tag.

use std::collections::BTreeMap;
use std::path::Path;

use homma_api::Version;

use super::git::GitError;
use super::registry::Registry;

/// The crates each release tag's tree holds, by tag.
#[derive(Debug)]
pub struct Held {
    by_tag: BTreeMap<String, Vec<String>>,
}

impl Held {
    /// A listing of no tag, which reads every package at every tag: for the
    /// warn rows' own tests, written against that reading. Nothing outside
    /// the tests builds one; the check lists the tags.
    #[cfg(test)]
    pub fn reading_every_tag() -> Self {
        Self {
            by_tag: BTreeMap::new(),
        }
    }

    /// The crates each of `tags` holds, each tag's tree listed the way the
    /// working tree is. A repository that ships no crate lists nothing, and
    /// every package is then read at every tag.
    pub fn list(
        root: &Path,
        tags: &[(String, Version)],
        has_crate: bool,
    ) -> Result<Self, GitError> {
        let mut by_tag = BTreeMap::new();
        if has_crate {
            for (t, _) in tags {
                let at = super::tree::TreeAt::read(root, t)?;
                let names = super::packages::crates_in(&at)?
                    .into_iter()
                    .map(|c| c.name)
                    .collect();
                by_tag.insert(t.clone(), names);
            }
        }
        Ok(Self {
            by_tag,
        })
    }

    /// Whether the registry rows read `name` on `registry` at `tag`.
    pub fn reads(&self, registry: Registry, name: &str, tag: &str) -> bool {
        registry != Registry::CratesIo
            || self
                .by_tag
                .get(tag)
                .is_none_or(|names| names.iter().any(|n| n == name))
    }

    /// The versions of those of `tags` the registry rows read `name` on
    /// `registry` at, in the order given.
    pub fn versions(
        &self,
        registry: Registry,
        name: &str,
        tags: &[(String, Version)],
    ) -> Vec<Version> {
        tags.iter()
            .filter(|(t, _)| self.reads(registry, name, t))
            .map(|(_, v)| v.clone())
            .collect()
    }
}
