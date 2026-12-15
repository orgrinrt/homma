//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The registry's environment over the content repository, and homma's layer
//! of kinds.
//!
//! Its root is both the repository root and the directory the registry reads
//! rows under, so the rows of homma's kinds lie in `registry/` at the root, in
//! any file and under any subdirectory there. Its declarations are homma's
//! layer and then the content repository's own, the texts of its manifest's
//! layers, of which the registry reads only the `[[registry.namespace]]`
//! tables. It mounts no store. homma keeps no key of its own for where rows lie.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use mockspace_registry::{Kinds, Layer, RefDecl, RegistryEnv};

use super::check::Refusal;
use crate::surface_keys::Guarded;

/// homma's one declaration layer: `seat`, `seat_class`, `role`, `surface_key`,
/// `surface_value`, `start_step`, `repository`, `tool` and `denial`.
pub const KINDS: &str = include_str!("../../data/kinds.toml");

/// The directory the registry reads rows under, as git names a path in it:
/// the registry's own directory under its mock directory, which over the
/// content repository is the root.
pub const REGISTRY_DIR: &str = "registry/";

/// The label homma's layer is handed to the registry under.
pub const KINDS_LABEL: &str = "homma";

/// The kinds of homma's layer alone, over the registry's shipped kinds, or
/// every refusal of its fold.
pub fn kinds() -> Result<Kinds, Vec<Refusal>> {
    let (kinds, refused) = Kinds::from_layers(&[Layer {
        label: KINDS_LABEL,
        text:  KINDS,
    }]);
    if refused.is_empty() {
        return Ok(kinds);
    }
    Err(refused
        .iter()
        .map(|r| Refusal::new(format!("homma's own layer of kinds does not fold: {r}")))
        .collect())
}

/// The content repository, as the registry reads it.
#[derive(Debug, Clone)]
pub struct Content {
    root:       PathBuf,
    docs:       PathBuf,
    /// The manifest's layers, lowest first: a label and the whole text.
    layers:     Vec<(String, String)>,
    space:      Option<String>,
    none:       BTreeMap<String, String>,
    no_names:   BTreeSet<String>,
    /// The guarded lists `[surface] lists` names: each name and its file
    /// under the root.
    lists:      BTreeMap<String, String>,
    /// The guard a list's keys are read under.
    guarded:    Guarded,
    /// The words `[start] sources` lists, none where the key is unset.
    sources:    Option<Vec<String>>,
    /// The name the host gives its shell tool in a permission line, none where
    /// `[start] shell_tool` is unset.
    shell_tool: Option<String>,
    /// What the check of a removal reads beside the rows.
    facts:      super::removals::Facts,
}

impl Content {
    /// The content repository at `root`, its manifest's layers lowest first,
    /// each a label and its whole text.
    pub fn new(root: &Path, layers: Vec<(String, String)>) -> Self {
        Self {
            root: root.to_path_buf(),
            docs: root.join("docs"),
            layers,
            space: None,
            none: BTreeMap::new(),
            no_names: BTreeSet::new(),
            lists: BTreeMap::new(),
            guarded: Guarded::shipped().clone(),
            sources: None,
            shell_tool: None,
            facts: super::removals::Facts::default(),
        }
    }

    /// The same, read as the space of the workspace named `name`.
    #[must_use]
    pub fn named(mut self, name: &str) -> Self {
        self.space = Some(name.to_string());
        self
    }

    /// The repository's root.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The manifest's layers, lowest first.
    pub fn layers(&self) -> &[(String, String)] {
        &self.layers
    }

    /// The same, with the guarded lists `[surface] lists` names, each a name
    /// and its file under the root.
    #[must_use]
    pub fn lists(mut self, lists: BTreeMap<String, String>) -> Self {
        self.lists = lists;
        self
    }

    /// The same, with the words `[start] sources` lists, or none where the key
    /// is unset, which the check holds every step's `when` words to.
    #[must_use]
    pub fn sources(mut self, sources: Option<Vec<String>>) -> Self {
        self.sources = sources;
        self
    }

    /// The words `[start] sources` lists, or none where the key is unset.
    pub fn source_words(&self) -> Option<&[String]> {
        self.sources.as_deref()
    }

    /// The same, with the name the host gives its shell tool in a permission
    /// line, `[start] shell_tool`, or none where the key is unset, which the
    /// check holds every row whose lines are a shell rule to.
    #[must_use]
    pub fn shell_tool(mut self, name: Option<String>) -> Self {
        self.shell_tool = name;
        self
    }

    /// The name the host gives its shell tool, or none where the key is unset.
    pub fn shell_tool_name(&self) -> Option<&str> {
        self.shell_tool.as_deref()
    }

    /// The same, with the directories `[start] removal_roots` lists, or none where the key is
    /// unset, which the check holds every path of a removal under.
    #[must_use]
    pub fn removal_roots(mut self, roots: Option<Vec<String>>) -> Self {
        self.facts.roots = roots;
        self
    }

    /// The same, with the home of the process checking, which a path beginning `~/` is read under;
    /// none where the process has none.
    #[must_use]
    pub fn home(mut self, home: Option<PathBuf>) -> Self {
        self.facts.home = home;
        self
    }

    /// The same, with the host's configuration directory, which no removal may be, lie inside or
    /// hold.
    #[must_use]
    pub fn config_dir(mut self, dir: Option<PathBuf>) -> Self {
        self.facts.config_dir = dir;
        self
    }

    /// The same, with the files of the places the surface writes, which no removal may be, lie inside
    /// or hold.
    #[must_use]
    pub fn place_files(mut self, files: Vec<PathBuf>) -> Self {
        self.facts.place_files = files;
        self
    }

    /// The same, with the content repository's root the check of a removal protects, where the
    /// rows are read under another directory than the repository's own, as a commit's files are.
    #[must_use]
    pub fn repository_root(mut self, root: &Path) -> Self {
        self.facts.root = root.to_path_buf();
        self
    }

    /// What the check of a removal reads beside the rows: the repository's root is the one handed in
    /// or, with none, the one the rows are read under.
    pub(crate) fn removal_facts(&self) -> super::removals::Facts {
        let mut facts = self.facts.clone();
        if facts.root.as_os_str().is_empty() {
            facts.root = self.root.clone();
        }
        facts
    }

    /// The guarded lists, each a name and its file under the root.
    pub const fn list_files(&self) -> &BTreeMap<String, String> {
        &self.lists
    }

    /// The same, with the guard a list's keys are read under: homma's
    /// guarded list where none is given.
    #[must_use]
    pub fn guarded(mut self, guarded: Guarded) -> Self {
        self.guarded = guarded;
        self
    }

    /// The guard a list's keys are read under.
    pub const fn guard(&self) -> &Guarded {
        &self.guarded
    }
}

impl RegistryEnv for Content {
    fn repo_root(&self) -> &Path {
        &self.root
    }

    fn mock_dir(&self) -> &Path {
        &self.root
    }

    fn docs_dir(&self) -> &Path {
        &self.docs
    }

    fn declarations(&self) -> Vec<Layer<'_>> {
        let mut layers = vec![Layer {
            label: KINDS_LABEL,
            text:  KINDS,
        }];
        layers.extend(self.layers.iter().map(|(label, text)| {
            Layer {
                label,
                text,
            }
        }));
        layers
    }

    fn stores(&self) -> &[RefDecl] {
        &[]
    }

    fn roots(&self) -> &BTreeMap<String, String> {
        &self.none
    }

    fn frozen_roots(&self) -> &BTreeSet<String> {
        &self.no_names
    }

    fn prose_roots(&self) -> &BTreeMap<String, String> {
        &self.none
    }

    fn internal_roots(&self) -> &BTreeSet<String> {
        &self.no_names
    }

    fn space(&self) -> Option<&str> {
        self.space.as_deref()
    }
}
