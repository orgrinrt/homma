//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma.toml` schema and parser.
//!
//! Workspace-level configuration for homma: workspace name, defaults, forge
//! profiles, and per-repo entries. Parsed from the workspace root's
//! `homma.toml` via [`Config::from_str`] or [`Config::from_path`].

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Parsed `homma.toml` contents.
///
/// No `Default` impl: a homma workspace without a name is meaningless, and
/// silently defaulting `workspace.name` to the empty string would poison
/// downstream code that reads it as a display label.
/// Construct via [`Config::parse`] / [`Config::from_path`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub workspace:    WorkspaceConfig,
    #[serde(default)]
    pub defaults:     Defaults,
    #[serde(default)]
    pub forges:       BTreeMap<String, ForgeConfig>,
    /// The member repositories, detected from the tree rather than parsed.
    ///
    /// Empty until [`Config::detect_members`] has run, which
    /// [`Config::from_path`] does at the load.
    ///
    /// `skip_deserializing` rather than `default`, so a manifest still
    /// carrying a `[repos]` table has it named in [`Config::unread`] rather
    /// than quietly half-read. Not `skip`, which would take the
    /// serialising half with it, and that half is what the template context
    /// reads: a document looping over the workspace's repositories would find
    /// none and render an empty list rather than an error.
    #[serde(skip_deserializing)]
    pub repos:        BTreeMap<String, RepoConfig>,
    /// The repository holding workspace metadata and content.
    ///
    /// Required by `homma_api::Workspace`, which parses the same file. Optional
    /// here because a workspace predating the registry has none, and because
    /// two parsers over one file must not deny each other's fields.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_repo: Option<String>,

    /// Where homma keeps things. Read by `homma_api::Workspace`; carried here so
    /// `deny_unknown_fields` does not reject it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paths: Option<toml::Value>,

    /// The registry. Same reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub org: Option<toml::Value>,

    /// The registry's offices. Same reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offices: Option<toml::Value>,

    /// The lease's table. Same reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lease: Option<toml::Value>,

    /// Where `homma search` finds the indexes. Read as `homma_api::SearchConfig`; same reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search: Option<toml::Value>,

    /// The summarising pass. Read as `homma_api::SummaryConfig`; same reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<toml::Value>,

    /// What `homma ask` keeps. Read as `homma_api::AskConfig`; same reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ask: Option<toml::Value>,

    /// What bounds a call taken up by the next. Read as `homma_api::MoreConfig`; same reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub more: Option<toml::Value>,

    /// How often a save tries. Read as `homma_api::SaveConfig`; same reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub save: Option<toml::Value>,

    /// What bounds a wait. Read as `homma_api::WaitConfig`; same reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait: Option<toml::Value>,

    /// What a replace may not write. Read as `homma_api::ReplaceConfig`; same reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replace: Option<toml::Value>,
    /// What `homma read` gives first. Read as `homma_api::ReadConfig`; same reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read:    Option<toml::Value>,
    /// Where the pages of the web are kept. Read as `homma_api::FetchConfig`; same reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fetch:   Option<toml::Value>,

    /// A workspace's own words for `homma what`. Read as `homma_api::WhatConfig`
    /// by that verb alone; same reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub what: Option<toml::Value>,

    /// What a release may do for the workspace, whether it attaches the files it
    /// builds. Read as `homma_api::ReleaseConfig` by the release alone; same reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release: Option<toml::Value>,

    /// Places homma may not write, beyond the ones it derives.
    ///
    /// Read here as well as by `homma_api::Workspace`, which parses the same
    /// file: this parser denies unknown fields, so a key one of them accepts and
    /// the other does not is a manifest neither can be sure of.
    #[serde(default)]
    pub deny: Vec<homma_api::DenyEntry>,

    /// Where forge credentials come from when no environment variable holds
    /// one. See [`AuthConfig`].
    #[serde(default)]
    pub auth: AuthConfig,

    /// `[session]`: how a session is told apart, and the role a start binds.
    #[serde(default)]
    pub session: homma_api::SessionConfig,

    /// `[start]`: the words of the host's events and the programs and limits a
    /// session's start runs with.
    #[serde(default)]
    pub start: homma_api::StartConfig,

    /// `[surface]`: the entries a workspace adds to the guarded list, the
    /// guarded lists by name, and the words of the blessing.
    #[serde(default)]
    pub surface: homma_api::SurfaceConfig,

    /// `[markers]`: the files that mark a repository root and what each
    /// signals, `cargo`, `deno` or `content`. The gate reads a repo's kind off
    /// these. `Cargo.toml` and `deno.json` are present whether or not the table
    /// is written; see `homma_api::Markers`.
    #[serde(default)]
    pub markers: homma_api::Markers,

    /// `[hooks]`: one array of entries per git event, what each entrypoint
    /// homma installs runs. The release gate on `pre-push` is present whether
    /// or not the table is written; see `homma_api::Hooks`.
    #[serde(default)]
    pub hooks: homma_api::Hooks,

    /// `layers`: the overlay files beside the manifest that `[hooks]`,
    /// `[agent.hooks]` and `[agent.nudges]` are also read from, appended after this file's own in
    /// list order. A declared list and not a glob of `homma.*.toml`; see
    /// [`crate::layers`]. [`Config::from_path`] applies them, so a caller
    /// reading `hooks` or `agent` from a loaded config has the merged tables.
    #[serde(default)]
    pub layers: homma_api::Layers,

    /// The overlays `layers` names that could not be read, one line each, set
    /// by [`Config::from_path`]. The load goes on past them, so a broken
    /// `homma.local.toml` does not lock out `homma local`; a hook run and a
    /// hook install refuse while any is here.
    #[serde(skip)]
    pub layer_errors: Vec<String>,

    /// The entries of the top level and of `[agent]` this engine reads no key
    /// under, by dotted name and sorted, taken out by [`Config::parse`] so the
    /// rest is read. See [`unread`].
    #[serde(skip)]
    pub unread: Vec<String>,

    /// The directory the layers were read from: beside the manifest, set by
    /// [`Config::from_path`] and empty for a config built from a string. What
    /// `homma hook doctor` surveys for overlays nobody named.
    #[serde(skip)]
    pub layers_dir: PathBuf,

    /// The repositories the work is for, read by [`crate::scope::Scope`] from
    /// the local file beside the manifest and applied by
    /// [`Config::detect_members`], so `repos` holds none outside it. Everything
    /// for a config built from a string.
    #[serde(skip)]
    pub scope: crate::scope::Scope,

    /// `[agent]`: the hooks a workspace declares for the agent host, one array
    /// per host event under `[agent.hooks]`. `homma agent regen` writes a
    /// wrapper for each row; see `homma_api::AgentHooks`. The
    /// nudges under `[agent.nudges]`, run by `homma agent nudge`; see
    /// `homma_api::Nudges`.
    #[serde(default)]
    pub agent: homma_api::AgentTable,

    /// `[registries.<key>]`: the package registries a release publishes to,
    /// keyed `crates-io`, `jsr` and `npm`, each with the same two credential
    /// fields a forge has. The three exist whether or not the manifest names
    /// them, so the inherited `[auth]` command reaches them the way it reaches
    /// a forge, with `{forge}` standing for the registry key.
    #[serde(default)]
    pub registries: BTreeMap<String, RegistryConfig>,

    /// `[status]`: the workspace tools whose output `homma status` carries.
    ///
    /// See [`crate::inject`], which holds the shape and the runner both. Here
    /// so `deny_unknown_fields` accepts the table, and so a caller reaching for
    /// it has it on the config it already loaded.
    #[serde(default)]
    pub status: crate::inject::StatusConfig,

    /// The manifest file this config was loaded from, made absolute, set by
    /// [`Config::from_path`] and empty for a config built from a string. What
    /// is said of an unread entry reads the engine pin out of it, with its
    /// layers, as the launcher does.
    #[serde(skip)]
    pub manifest: PathBuf,

    /// The engine pin and the table of built files, which belong to the
    /// launcher and not to this program.
    ///
    /// The launcher reads this same file to decide which engine to build and
    /// run, and it looks for exactly these five pin keys and for the table of
    /// built files beside them. They are declared here so `deny_unknown_fields`
    /// does not reject the file the launcher just used to find this binary,
    /// which is the same reason `paths` and `org` are above.
    ///
    /// Nothing here reads them, and the table is held as the value it was
    /// written as. They are the launcher's answer to a question that was
    /// already settled by the time a command body runs; what is said of the
    /// pin is read through the launcher library's own reader of the manifest,
    /// and the table is only refused where [`Config::from_path`] loads it and
    /// the launcher library's readers refuse a row of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub homma_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub homma_rev:     Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub homma_branch:  Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub homma_tag:     Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub homma_git:     Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub homma_built:   Option<toml::Value>,
}

impl Config {
    /// Parse `homma.toml` contents from a string.
    ///
    /// Named `parse` rather than `from_str` to avoid shadowing
    /// [`core::str::FromStr::from_str`]; a matching `FromStr` impl is also
    /// provided, so `"...".parse::<Config>()` works too.
    pub fn parse(s: &str) -> Result<Self, ConfigError> {
        unread::parse(s)
    }

    /// Parse `homma.toml` from a filesystem path.
    ///
    /// A relative `workspace.path` is resolved against the directory holding
    /// the config, not against the working directory. The config file sits at
    /// the workspace root by definition, so that is the one anchor that is
    /// right whatever directory homma was invoked from and wherever the
    /// workspace was spawned.
    pub fn from_path(path: &Path) -> Result<Self, ConfigError> {
        // a local file that cannot be read widens the scope to everything; `status` reports
        // the file itself, so the error is not kept here
        Self::load_in_scope(path, |beside| crate::scope::Scope::load(beside).0)
    }

    /// [`Config::from_path`] with every clone under the workspace root a member, whatever
    /// `repos` the local file names.
    ///
    /// For the verbs that act on one repository by name, the release ones: which repositories
    /// a clone is for says nothing about which of them can be released from it. The scope the
    /// config reports is everything, so the members and the scope agree and no name the load
    /// holds is refused as outside a scope it did not apply.
    pub fn from_path_whole(path: &Path) -> Result<Self, ConfigError> {
        Self::load_in_scope(path, |_| crate::scope::Scope::everything())
    }

    /// The load both entries share, with the scope taken as a function of the manifest's
    /// directory so that neither entry picks it with a flag.
    fn load_in_scope(
        path: &Path,
        scope_of: impl FnOnce(&Path) -> crate::scope::Scope,
    ) -> Result<Self, ConfigError> {
        let s = std::fs::read_to_string(path).map_err(|e| {
            ConfigError::Io {
                path:   path.to_path_buf(),
                source: e,
            }
        })?;
        let mut cfg = Self::parse(&s)?;
        // The config path is made absolute first, and that is the whole of
        // this. `Path::new("homma.toml").parent()` is `Some("")` rather than
        // `None`, so a fallback to `.` never fires for the spelling an operator
        // actually types, `-c homma.toml`, and every join below then leaves a
        // relative path behind. Everything anchored on it inherits that:
        // `resolve_local_path` gives up and returns `./<repo>`, the aggregated
        // hooks compare a relative root against the absolute path the host
        // supplies and never match, and a relative token-command program
        // anchors to nothing.
        //
        // The working directory is the right base rather than an invented one:
        // a relative path handed to a command means relative to where the
        // caller is.
        //
        // Computed once, before either use, because both want the same anchor
        // and the two arriving at different ones is the shape of a defect
        // nobody would look for.
        let here = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let absolute = if path.is_absolute() { path.to_path_buf() } else { here.join(path) };
        let beside = absolute.parent().unwrap_or(Path::new("."));
        // The table of built files is read as the launcher reads it, every layer beside the
        // manifest included, so a row the launcher refuses stops the load of whoever loads it.
        // Nothing of a row is kept: the type holds the table as the value it was written as.
        if let Some(line) = built::refusal(&absolute) {
            return Err(ConfigError::Built(line));
        }
        if cfg.workspace.path.is_relative() {
            cfg.workspace.path = normalise(&beside.join(&cfg.workspace.path));
        }
        cfg.settle_token_commands(beside);
        cfg.settle_deny(beside);
        // beside the manifest, since the overlays are files next to it
        let failed = crate::layers::apply(
            beside,
            &cfg.layers,
            &mut cfg.hooks,
            &mut cfg.agent,
            &mut cfg.session,
        );
        cfg.layer_errors = failed
            .iter()
            .map(crate::layers::LayerError::report)
            .collect();
        cfg.layers_dir = beside.to_path_buf();
        cfg.manifest = absolute.clone();
        // The workspace root rather than the manifest's own directory. The two
        // are the same thing whenever `workspace.path` is left at `.`, which is
        // the ordinary case, and they are not when it is set. Detecting beside
        // the manifest while `resolve_local_path` anchors on the root would
        // hand every consumer a member whose path points at a directory that
        // was never looked in.
        let root = cfg.workspace.path.clone();
        // The root rather than `beside`, which the two calls above take. A
        // workspace's own tools are addressed from the root and the child runs
        // there, so one anchor that is also the working directory beats two
        // that disagree about which `tools/` was meant. The two are the same
        // wherever `workspace.path` is left at `.`, which is the ordinary case.
        crate::inject::settle(&mut cfg.status, &root);
        let scope = scope_of(beside);
        cfg.detect_members(&root, &crate::repo::GixGit, &scope);
        cfg.scope = scope;
        Ok(cfg)
    }

    /// Fill [`Config::repos`] by walking `root` for member repositories.
    ///
    /// A member is a directory one level under the root whose `.git` is a
    /// directory. One level, because a repository nested inside a member is
    /// that member's business and the convention is that clones are root-level
    /// siblings. A `.git` that is a **file** points at another repository's
    /// object store, which makes it a worktree or a submodule, and a worktree
    /// of a member is not a second member.
    ///
    /// Separate from parsing on purpose. [`Config::parse`] takes a string and
    /// has no filesystem, so it cannot detect anything and must not pretend
    /// to: a `parse` whose result depended on the process's working directory
    /// would be the worst of both. A caller holding a config built from a
    /// string calls this with the root it means.
    ///
    /// Replaces whatever is there, so calling it twice with different roots
    /// gives the second root's answer rather than the union.
    pub fn detect_members<G: homma_api::Git>(
        &mut self,
        root: &Path,
        git: &G,
        scope: &crate::scope::Scope,
    ) {
        self.repos = BTreeMap::new();
        let Ok(entries) = std::fs::read_dir(root) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            // Asked on the name alone, before the directory is touched: a clone
            // out of scope is skipped, never opened and then dropped.
            if !scope.admits(name) || !path.join(".git").is_dir() {
                continue;
            }
            let origin = self.read_origin_of(git, &path);
            self.repos.insert(name.to_string(), RepoConfig {
                forge:      origin.as_ref().and_then(|o| self.forge_at(&o.host)),
                owner:      origin.map(|o| o.owner),
                local_path: PathBuf::from(name),
            });
        }
    }

    /// The `origin` remote of a clone, through the git the caller supplied.
    ///
    /// Through the trait rather than a subprocess. A fork per directory under
    /// the root, on every config load, is the smaller half of it: the larger is
    /// that a machine without `git` on its path answers nothing and every
    /// member silently loses its forge, which reads as a workspace of clones
    /// that live nowhere.
    ///
    /// Best effort by design: a repository whose remote cannot be read is
    /// still a member, so the failure is an absent forge rather than an absent
    /// member.
    fn read_origin_of<G: homma_api::Git>(
        &self,
        git: &G,
        path: &Path,
    ) -> Option<crate::forge::url::RemoteOrigin> {
        // The trait takes an absolute path and says so in the type. A relative
        // root reaches here from a caller that built one, and canonicalising is
        // the answer rather than refusing: the directory exists, since it was
        // just read out of the tree.
        let absolute = path.canonicalize().ok()?;
        let absolute = homma_api::AbsPath::new(absolute).ok()?;
        let url = git.origin_url(&absolute).ok().flatten()?;
        crate::forge::url::read_origin(&url)
    }

    /// Which configured forge serves `host`, if any.
    ///
    /// Matched through the same [`host_of`] the composers use, so the
    /// direction that reads a remote and the direction that writes one agree
    /// by construction rather than by two spellings of one rule.
    ///
    /// [`host_of`]: crate::forge::url::host_of
    fn forge_at(&self, host: &str) -> Option<String> {
        self.forges
            .iter()
            .find(|(_, f)| crate::forge::url::host_of(&f.base_url) == host)
            .map(|(name, _)| name.clone())
    }

    /// Anchor every relative `deny` entry against the directory the manifest
    /// sits in, once, at the load.
    ///
    /// That directory is the anchor the entries are documented to have, and it
    /// is the one `workspace.path` and the token commands already take. Doing it
    /// here means nothing relative survives the load, so a later caller's own
    /// idea of the base cannot disagree with any of them. It could disagree:
    /// `workspace.path` may point away from the manifest, and the aggregation
    /// hands the workspace root down where the registry hands the manifest's own
    /// directory.
    ///
    /// A `~/` entry is left alone. Its anchor is the home rather than the
    /// manifest, resolving it is what `DenyEntry::resolve` does when a home is
    /// known, and doing that in two places is how the two come to disagree.
    ///
    /// Public for the same reason [`Config::settle_token_commands`] is: a caller
    /// that parsed a string rather than read a file is the only thing that knows
    /// which directory the text belongs to. Idempotent, since an entry made
    /// absolute here is absolute the second time through.
    pub fn settle_deny(&mut self, config_dir: &Path) {
        for entry in &mut self.deny {
            if entry.path.is_relative() && !entry.path.starts_with("~") {
                entry.path = normalise(&config_dir.join(&entry.path));
            }
        }
    }

    /// Inherit, substitute and anchor every forge's token command, once.
    ///
    /// Here rather than at the point of use so that nothing is spawned by a
    /// command that never asks a forge anything. `status` and `verify` without
    /// `--forge` are offline and stay offline, and the substitution is pure and
    /// therefore checkable without running any of it.
    ///
    /// Public so a caller that built a [`Config`] by parsing a string rather
    /// than reading a file can settle it against a directory of its choosing.
    /// Idempotent: substituting an argument list that holds no placeholder
    /// leaves it as it was.
    pub fn settle_token_commands(&mut self, config_dir: &Path) {
        let inherited = self.auth.token_cmd.clone();
        for (name, forge) in &mut self.forges {
            let Some(argv) = forge.token_cmd.take().or_else(|| inherited.clone()) else {
                continue;
            };
            let host = crate::forge::url::host_of(&forge.api_url).to_string();
            let mut argv: Vec<String> = argv
                .into_iter()
                .map(|a| a.replace("{forge}", name).replace("{host}", &host))
                .collect();
            if let Some(first) = argv.first_mut() {
                let p = Path::new(first.as_str());
                // A bare program name is left alone so `PATH` finds it, the way
                // it would if typed. Anything carrying a separator is a path,
                // and a relative one is relative to the workspace root rather
                // than to whatever directory homma was invoked from.
                if p.is_relative() && p.components().count() > 1 {
                    *first = normalise(&config_dir.join(p)).display().to_string();
                }
            }
            forge.token_cmd = Some(argv);
        }
        for (key, host) in RegistryConfig::KNOWN {
            self.registries.entry(key.to_string()).or_default();
            let reg = self.registries.get_mut(*key).expect("just inserted");
            let Some(argv) = reg.token_cmd.take().or_else(|| inherited.clone()) else {
                continue;
            };
            let mut argv: Vec<String> = argv
                .into_iter()
                .map(|a| a.replace("{forge}", key).replace("{host}", host))
                .collect();
            if let Some(first) = argv.first_mut() {
                let p = Path::new(first.as_str());
                if p.is_relative() && p.components().count() > 1 {
                    *first = normalise(&config_dir.join(p)).display().to_string();
                }
            }
            reg.token_cmd = Some(argv);
        }
    }

    /// Look up a registry by its key, `crates-io`, `jsr` or `npm`.
    pub fn registry(&self, key: &str) -> Option<&RegistryConfig> {
        self.registries.get(key)
    }

    /// Look up a repo by name.
    pub fn repo(&self, name: &str) -> Option<&RepoConfig> {
        self.repos.get(name)
    }

    /// Look up a forge profile by name.
    pub fn forge(&self, name: &str) -> Option<&ForgeConfig> {
        self.forges.get(name)
    }
}

impl std::str::FromStr for Config {
    type Err = ConfigError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

/// `[workspace]` section. `name` is parse-required.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkspaceConfig {
    /// One plain path component, refused otherwise: a session's role file
    /// lives in a directory of this name.
    pub name: homma_api::WorkspaceName,
    #[serde(default = "default_workspace_path")]
    pub path: PathBuf,
}

fn default_workspace_path() -> PathBuf {
    PathBuf::from(".")
}

/// Drop `.` components and collapse `x/..` pairs, so a path joined from a
/// config's own directory reads as the directory it names.
///
/// Purely lexical, and deliberately so: it must answer for a workspace that
/// has not been created yet, which `canonicalize` cannot. A `..` following
/// something that is a symlink is therefore resolved the way the shell prints
/// it rather than the way the kernel walks it, which is the accepted cost.
fn normalise(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::CurDir => {},
            std::path::Component::ParentDir
                if out
                    .components()
                    .next_back()
                    .is_some_and(|c| matches!(c, std::path::Component::Normal(_))) =>
            {
                out.pop();
            },
            other => out.push(other),
        }
    }
    if out.as_os_str().is_empty() {
        out.push(".");
    }
    out
}

/// `[defaults]` section.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Defaults {
    #[serde(default = "default_license")]
    pub license:        String,
    #[serde(default = "default_public_branch")]
    pub public_branch:  String,
    #[serde(default = "default_working_branch")]
    pub working_branch: String,
}

impl Default for Defaults {
    fn default() -> Self {
        Self {
            license:        default_license(),
            public_branch:  default_public_branch(),
            working_branch: default_working_branch(),
        }
    }
}

fn default_license() -> String {
    "MPL-2.0".into()
}
fn default_public_branch() -> String {
    "main".into()
}
fn default_working_branch() -> String {
    "dev".into()
}

/// `[forges.<name>]` entry. References a hosting service.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForgeConfig {
    pub kind:      ForgeKind,
    pub base_url:  String,
    pub api_url:   String,
    #[serde(default)]
    pub token_env: Option<String>,
    /// A command that prints this forge's token on stdout, asked when
    /// [`Self::token_env`] names no variable or that variable is empty.
    ///
    /// Inherited from [`AuthConfig::token_cmd`] when unset here, with the
    /// placeholders already substituted: by the time anything reads this it is
    /// a concrete argument list. Set it per forge for a credential a particular
    /// tool owns, which is the case for anything the operator logs into
    /// separately.
    #[serde(default)]
    pub token_cmd: Option<Vec<String>>,
}

/// `[registries.<key>]` entry: where a package registry's publish token
/// comes from, the same two fields as a forge and resolved the same way.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegistryConfig {
    #[serde(default)]
    pub token_env: Option<String>,
    /// Inherited from [`AuthConfig::token_cmd`] when unset, with `{forge}`
    /// replaced by the registry key and `{host}` by its host.
    #[serde(default)]
    pub token_cmd: Option<Vec<String>>,
    /// The scope whose packages are this workspace's, for a registry that
    /// scopes names (jsr's `@scope/name`); unset, every name counts.
    #[serde(default)]
    pub scope:     Option<String>,
}

impl RegistryConfig {
    /// The registries a release knows, with the host each is reached at.
    pub const KNOWN: &'static [(&'static str, &'static str)] =
        &[("crates-io", "crates.io"), ("jsr", "jsr.io"), ("npm", "registry.npmjs.org")];
}

/// `[auth]`: where a forge credential comes from when the environment holds
/// none.
///
/// A command rather than a file, because a credential lives wherever whatever
/// minted it put it: a keychain, a password manager, or a tool's own store. The
/// only thing they have in common is that something can be run to print one.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuthConfig {
    /// The default token command for every forge that names none of its own.
    ///
    /// An argument list, never a shell string. A shell would make a
    /// substituted placeholder into something that can be quoted out of, and
    /// nothing here needs a pipeline.
    ///
    /// Two placeholders are substituted in every element:
    ///
    /// - `{forge}`, the profile's own key in `[forges.*]`.
    /// - `{host}`, the host part of that profile's `api_url`.
    ///
    /// A first element that is a relative path containing a separator is
    /// resolved against the directory holding `homma.toml`, which is the
    /// workspace root. A bare program name is left alone, so it is found on
    /// `PATH` the way it would be if typed.
    #[serde(default)]
    pub token_cmd:      Option<Vec<String>>,
    /// Where `homma release auth npmrc` writes the npmrc a publish hands
    /// npm, relative to the workspace root where relative; unset, `homma/npmrc`
    /// under the user's cache directory, never inside a repository.
    #[serde(default)]
    pub npmrc:          Option<PathBuf>,
    /// The prefix of the keychain service a publish credential is kept
    /// under, `<prefix>-<registry>`. Unset, [`AuthConfig::service_prefix`]
    /// gives the prefix homma has always used.
    #[serde(default)]
    pub service_prefix: Option<String>,
}

/// FIXME(homma_live_defaults_still_name_its_workspace_maintainer_and): the
/// prefix homma has always used, kept until every manifest that relies on it
/// sets `[auth] service_prefix`; then it becomes neutral.
const DEFAULT_SERVICE_PREFIX: &str = "hiisi-release";

impl AuthConfig {
    /// The keychain service prefix in force.
    pub fn service_prefix(&self) -> &str {
        self.service_prefix
            .as_deref()
            .unwrap_or(DEFAULT_SERVICE_PREFIX)
    }
}

/// Hosting service type. Drives client selection in [crate::forge].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ForgeKind {
    Github,
    Forgejo,
}

/// One member repository, as detected rather than as declared.
///
/// Produced by [`Config::detect_members`] from the tree, never parsed. A
/// workspace that renames a repository, clones a new one or drops one is
/// correct the moment the tree is, and there is nothing left to disagree with
/// it. The list this replaced spent a month naming a crate that had been
/// renamed, and every reference in the workspace followed the list.
#[derive(Debug, Clone, Serialize)]
pub struct RepoConfig {
    /// Which key in [`Config::forges`] this member's remote host matched.
    ///
    /// `None` where the clone has no `origin`, where its remote is a local
    /// path, or where its host matches no configured forge. All three are
    /// ordinary and none of them stops the directory being a member: what a
    /// repository is does not depend on anybody having a profile for its host.
    /// Never guessed, because a guess here decides where a push lands.
    pub forge:      Option<String>,
    /// The namespace the remote puts it in, on the same terms as `forge`.
    pub owner:      Option<String>,
    /// The directory name, relative to the workspace root.
    pub local_path: PathBuf,
}

/// Parse / IO error surfaced by [`Config::from_str`] and [`Config::from_path`].
#[derive(Debug)]
pub enum ConfigError {
    Parse(toml::de::Error),
    Io {
        path:   PathBuf,
        source: std::io::Error,
    },
    /// The table of built files, read as the launcher reads it, holds a row the launcher refuses:
    /// the line names the file and the key.
    Built(String),
}

impl std::fmt::Display for ConfigError {
    /// What went wrong, and not what the thing under it said.
    ///
    /// Both variants used to interpolate their source here as well as
    /// returning it from [`Error::source`], and anything walking the chain
    /// printed it twice. For the parse variant that is a nine-line diagnostic
    /// with caret art, rendered twice in one message.
    ///
    /// [`Error::source`]: std::error::Error::source
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Parse(_) => write!(f, "homma.toml does not parse"),
            Self::Io {
                path,
                ..
            } => {
                write!(f, "failed to read {}", path.display())
            },
            Self::Built(line) => f.write_str(line),
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Parse(e) => Some(e),
            Self::Io {
                source,
                ..
            } => Some(source),
            Self::Built(_) => None,
        }
    }
}

#[cfg(test)]
mod built_tests;
#[cfg(test)]
mod keys_tests;
#[cfg(test)]
mod pin_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod unread_tests;

pub(crate) mod built;
mod keys;
pub(crate) mod pin;
mod unread;
pub use keys::{KeysUnread, keys};
