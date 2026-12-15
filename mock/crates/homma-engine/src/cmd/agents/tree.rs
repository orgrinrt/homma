//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The generation of the agent files of the tree a verb runs in, as `homma agents render` and a
//! start both run it: the paths and the record of the tree given, and the rows, the corpus and the
//! identities read only where the generation finds something moved, the rows first, then git asked
//! of every path they name, then the templates and the identities.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use homma_core::Config;
use homma_org::agents::Facets;
use homma_org::seats;

use super::generation::{self, Gathered, Loaded, Report, Where};
use super::{GENERATED, authored_dir, load};

/// The rows of the content repository do not load: one line a refusal.
#[derive(Debug)]
pub(crate) struct RowsRefused(pub(crate) Vec<String>);

impl std::fmt::Display for RowsRefused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0.join("\n"))
    }
}

impl std::error::Error for RowsRefused {}

/// What the generation did, and where the agents directory lies.
pub(crate) struct Generated {
    /// What the run did.
    pub report: Report,
    /// The corpus's directory.
    pub src:    PathBuf,
    /// The agents directory.
    pub dst:    PathBuf,
}

/// The files the generation reads to know which files there are: the manifest, each layer and each
/// row file of the classes.
fn files_read(cfg: &Config, manifest: &Path, rows: &seats::Rows) -> Vec<PathBuf> {
    let mut read: Vec<PathBuf> = crate::cmd::seat::layer_files(cfg, manifest)
        .into_iter()
        .map(|(file, _)| file)
        .collect();
    read.extend(
        crate::cmd::seat::row_files(rows)
            .into_iter()
            .map(|f| cfg.workspace.path.join(f)),
    );
    read
}

/// The directories whose entries decide which files there are: every directory of the registry's
/// rows, the agent corpus's, the agents directory itself, the identities' characters' and each
/// directory a layer of the manifest lies in.
fn dirs_listed(
    root: &Path,
    src: &Path,
    dst: &Path,
    hands: Option<PathBuf>,
    manifest: &Path,
    cfg: &Config,
) -> Vec<PathBuf> {
    let mut dirs = vec![src.to_path_buf(), dst.to_path_buf()];
    dirs.extend(hands);
    let mut registry = vec![root.join(homma_org::seats::REGISTRY_DIR.trim_end_matches('/'))];
    while let Some(dir) = registry.pop() {
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            if entry.path().is_dir() {
                registry.push(entry.path());
            }
        }
        dirs.push(dir);
    }
    for (file, _) in crate::cmd::seat::layer_files(cfg, manifest) {
        dirs.extend(file.parent().map(Path::to_path_buf));
    }
    dirs.sort();
    dirs.dedup();
    dirs
}

/// The files the seat bound in the clone at `root` is given: the classes it may dispatch and its
/// main thread's facet, from the binding record, and none where no seat is bound. A directory that
/// is no git work tree holds no binding record, so it is bound to no seat.
///
/// # Errors
/// The binding record does not read ([`crate::cmd::seat::RecordUnread`]), or git cannot say which
/// tree `root` is.
pub(crate) fn bound(root: &Path) -> Result<Facets> {
    let tree = homma_core::release::git::work_tree::locate(root)
        .with_context(|| format!("git cannot say which tree {} is", root.display()))?;
    if tree.is_none() {
        return Ok(Facets::default());
    }
    Ok(crate::cmd::seat::bound_record(root)?
        .map(|record| record.facets())
        .unwrap_or_default())
}

/// The files `seat` is given, composed as a bind composes it: the classes it may dispatch and its
/// main thread's facet.
pub(crate) fn of_seat(seat: &homma_org::seats::ComposedSeat) -> Facets {
    Facets::of(
        seat.dispatches().allowed.keys().cloned(),
        seat.agent().map(|a| a.value.clone()),
    )
}

/// The agent files of the tree of `cfg`'s workspace generated, the ones `given` names: only what
/// moved where the tree's generation record holds, every file otherwise. Where `write` is not set
/// the run reads, renders and asks git of every path, and writes, makes and takes away nothing.
///
/// # Errors
/// The rows do not load ([`RowsRefused`]), a path is not ignored (`NotIgnored`), a template does
/// not render, a class names a template that is not authored or two classes one, or a write is
/// refused.
pub(crate) fn generate(
    cfg: &Config,
    manifest: &Path,
    given: &Facets,
    write: bool,
) -> Result<Generated> {
    let src = authored_dir(cfg);
    let dst = cfg.workspace.path.join(GENERATED);
    let root = &cfg.workspace.path;
    let clone = homma_api::AbsPath::new(std::path::absolute(root)?)?;
    let denied = crate::cmd::agent::denied_for_aggregating(cfg, &clone)?;
    // The record of a tree lies in its own git directory; a tree git answers is no work tree keeps
    // none, and git failing there for a cause of its own refuses the run before anything is written.
    let record = homma_core::release::git::work_tree::locate(root)
        .with_context(|| format!("git cannot say which tree {} is", root.display()))?
        .map(|tree| tree.git_dir().join(homma_org::agents::RECORD));
    let at = Where {
        root,
        corpus: &src,
        dst: &dst,
        record: record.as_deref(),
        denied: &denied,
        given,
    };
    let report = generation::generate(
        &at,
        || {
            let rows = match seats::load(&crate::cmd::seat::content(cfg, manifest)?) {
                Ok(rows) => rows,
                Err(refused) => {
                    let lines = refused.iter().map(|r| r.to_string()).collect();
                    return Err(anyhow::Error::new(RowsRefused(lines)));
                },
            };
            let read = files_read(cfg, manifest, &rows);
            Ok(Loaded {
                rows,
                read,
            })
        },
        || {
            let corpus =
                if src.is_dir() { load(&src)? } else { homma_org::agents::Personas::default() };
            // An identity's definition sits in the same directory and is neither a persona's to
            // overwrite nor stray.
            let (identities, hands) = crate::cmd::identity::with_layout(cfg, |layout| {
                crate::cmd::identity::refuse_collisions(layout, &corpus)?;
                let hands = layout.hands().ok().map(|h| h.as_path().to_path_buf());
                Ok((homma_org::character::claimed_names(layout), hands))
            })?;
            let dirs = dirs_listed(root, &src, &dst, hands, manifest, cfg);
            Ok(Gathered {
                corpus,
                dirs,
                identities,
            })
        },
        write,
    )?;
    Ok(Generated {
        report,
        src,
        dst,
    })
}
