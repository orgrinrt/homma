//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The content repository a seat is composed from: its layers, the head check over its files and
//! the rows read from them.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use homma_core::Config;
use homma_core::release::git;
use homma_org::seats::{self, Content, Rows};

/// The content repository as the registry reads it, with what git says of its
/// layers.
pub(crate) struct Source {
    pub(crate) content: Content,
    untracked:          Vec<String>,
}

/// The content repository with the manifest at `manifest` and every layer of
/// it that is there, lowest first, each labelled by its path under the
/// workspace's root, without asking git anything of them.
pub(crate) fn content(cfg: &Config, manifest: &Path) -> Result<Content> {
    let root = &cfg.workspace.path;
    let mut layers = Vec::new();
    for (file, label) in layer_files(cfg, manifest) {
        if file != manifest && !file.is_file() {
            continue;
        }
        let text = std::fs::read_to_string(&file)
            .with_context(|| format!("reading {}", file.display()))?;
        layers.push((label, text));
    }
    Ok(content_at(cfg, root, layers))
}

/// The manifest at `manifest` and every layer it may have, lowest first, each
/// with its label, its path under the workspace's root.
pub(crate) fn layer_files(cfg: &Config, manifest: &Path) -> Vec<(PathBuf, String)> {
    let root = &cfg.workspace.path;
    std::iter::once(manifest.to_path_buf())
        .chain(cfg.layers.names().iter().map(|n| cfg.layers_dir.join(n)))
        .map(|file| {
            let label = file
                .strip_prefix(root)
                .unwrap_or(&file)
                .to_string_lossy()
                .into_owned();
            (file, label)
        })
        .collect()
}

/// The content repository read from `root` with `layers`, under the config's
/// name, lists and guard.
pub(crate) fn content_at(cfg: &Config, root: &Path, layers: Vec<(String, String)>) -> Content {
    with_host(
        Content::new(root, layers)
            .named(cfg.workspace.name.as_str())
            .lists(cfg.surface.lists.clone())
            .sources(cfg.start.sources.clone())
            .shell_tool(cfg.start.shell_tool.clone())
            .removal_roots(cfg.start.removal_roots.clone())
            .guarded(crate::cmd::surface::guard(cfg)),
        root,
    )
}

/// `content` with the facts of the process the check of a removal reads: the home, the host's
/// configuration directory and the files of the places the surface writes, the settings files of the
/// tree at `tree` among them, so the check at a start and in a commit hook protect what each of them
/// runs with.
pub(crate) fn with_host(content: Content, tree: &Path) -> Content {
    let config = crate::cmd::surface::host_config().ok();
    let places: Vec<PathBuf> = config
        .iter()
        .map(|dir| dir.join("settings.json"))
        .chain(
            ["settings.json", "settings.local.json"]
                .iter()
                .map(|file| tree.join(".claude").join(file)),
        )
        .collect();
    content
        .repository_root(tree)
        .home(std::env::var_os("HOME").map(PathBuf::from))
        .config_dir(config)
        .place_files(places)
}

/// The manifest at `manifest` and every layer of it that is there, lowest
/// first, each labelled by its path under the workspace's root.
pub(crate) fn source(cfg: &Config, manifest: &Path) -> Result<Source> {
    let root = &cfg.workspace.path;
    let content = content(cfg, manifest)?;
    let labels: Vec<&str> = content.layers().iter().map(|(l, _)| l.as_str()).collect();
    let tracked = git::tracked(root, &labels)?;
    let untracked = labels
        .iter()
        .filter(|l| !tracked.iter().any(|t| t == *l))
        .map(|l| (*l).to_string())
        .collect();
    Ok(Source {
        content,
        untracked,
    })
}

/// The head check over the content repository, git read through its one
/// reader in `homma-core`.
fn head_check(content: &Content, lists: &[String]) -> Result<Vec<seats::Refusal>> {
    let root = content.root();
    let args = seats::head_status_args(content, lists);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let status = git::status_entries(root, &args)?;
    Ok(seats::head_check(
        content,
        lists,
        status
            .iter()
            .map(|e| (e.xy.as_str(), e.path.as_str(), e.from.as_deref())),
        |path| git::show(root, "HEAD", path),
    )?)
}

/// The content repository as the layers are read, or the refusal of an
/// untracked layer carrying what only a tracked one may.
pub(super) fn layers_checked(
    cfg: &Config,
    manifest: &Path,
) -> Result<Result<Source, Vec<seats::Refusal>>> {
    let src = source(cfg, manifest)?;
    let refused = seats::overlay_check(&src.content, &src.untracked);
    Ok(if refused.is_empty() { Ok(src) } else { Err(refused) })
}

/// The rows read, or the refusals of the read and of a row or list file
/// differing from the checked-out head.
pub(super) fn rows_at_head(
    cfg: &Config,
    src: &Source,
) -> Result<Result<Rows, Vec<seats::Refusal>>> {
    let rows = match seats::load(&src.content) {
        Ok(rows) => rows,
        Err(refused) => return Ok(Err(refused)),
    };
    let files: Vec<String> = cfg.surface.lists.values().cloned().collect();
    let refused = head_check(&src.content, &files)?;
    if !refused.is_empty() {
        return Ok(Err(refused));
    }
    Ok(Ok(rows))
}

/// The lines a bind refuses with where a layer of the config does not read.
pub(super) fn layer_lines(cfg: &Config) -> Vec<String> {
    let mut refused = vec![
        "a layer of the config does not read, so the role a start takes is not known: fix it and \
         bind again"
            .to_string(),
    ];
    refused.extend(cfg.layer_errors.iter().cloned());
    refused
}
