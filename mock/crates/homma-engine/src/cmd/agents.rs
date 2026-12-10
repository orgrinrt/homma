//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma agents ...`: the workspace's own personas.
//!
//! `list` says what exists and what each one is for. `render` writes one agent
//! file a class with an agent facet, from the template the class names.

use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use homma_core::Config;
use homma_org::agents::Personas;
use serde::Serialize;

use crate::cli::OutputFormat;
use crate::output::{HumanRender, emit};

/// Where the corpus is authored, relative to the workspace root.
pub const AUTHORED: &str = ".shared/agents";
/// Where the generated agent files go, relative to the workspace root.
pub const GENERATED: &str = ".claude/agents";

pub(crate) mod generation;
mod record;

/// The authored corpus of the workspace `cfg` resolved.
pub fn authored_dir(cfg: &Config) -> PathBuf {
    cfg.workspace.path.join(AUTHORED)
}

/// Every persona under `dir`, with the directory named in the error when one
/// of them does not read.
pub fn load(dir: &Path) -> Result<Personas> {
    Personas::load(dir).with_context(|| format!("reading the agent corpus at {}", dir.display()))
}

/// The names of the templates the corpus of the workspace `cfg` resolved holds, none where its
/// directory is absent.
pub fn held(cfg: &Config) -> Result<Vec<String>> {
    let dir = authored_dir(cfg);
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    Ok(load(&dir)?.personas.into_iter().map(|p| p.name).collect())
}

pub mod list {
    use super::*;

    /// Every persona and what it is for.
    #[derive(Debug, Serialize)]
    pub struct ListReport {
        pub agents: Vec<Entry>,
    }

    /// One persona.
    #[derive(Debug, Serialize)]
    pub struct Entry {
        pub name:        String,
        pub description: String,
    }

    impl HumanRender for ListReport {
        fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
            if self.agents.is_empty() {
                return write!(out, "no personas are authored here");
            }
            for (i, a) in self.agents.iter().enumerate() {
                if i > 0 {
                    writeln!(out)?;
                }
                writeln!(out, "  {}", a.name)?;
                write!(out, "    {}", a.description)?;
            }
            Ok(())
        }
    }

    pub fn run(cfg: &Config, format: OutputFormat) -> Result<()> {
        let corpus = load(&authored_dir(cfg))?;
        emit(
            &ListReport {
                agents: corpus
                    .personas
                    .iter()
                    .map(|p| {
                        Entry {
                            name:        p.name.clone(),
                            description: p.description.clone(),
                        }
                    })
                    .collect(),
            },
            format,
        )?;
        Ok(())
    }
}

pub mod render {
    use homma_org::agents::{How, compare};
    use homma_org::seats;

    use super::*;
    use crate::cmd::Outcome;

    /// What the generation by class wrote.
    #[derive(Debug, Serialize)]
    pub struct RenderReport {
        pub authored:  String,
        pub generated: String,
        /// The agent files written, one a class with an agent facet.
        pub agents:    Vec<String>,
        /// The templates no class names, not generated.
        pub unnamed:   Vec<String>,
        /// Generated files no class names or whose template is gone, left
        /// where they are.
        pub unclaimed: Vec<String>,
        /// The files rendered by this run: every file for a full one, only those that moved
        /// otherwise, none where everything is as the tree's generation record holds it.
        pub made:      Vec<String>,
        /// Whether every file was made again: no record, or one that something moved under.
        pub full:      bool,
        /// The files whose bytes differed from what was rendered, and so were written.
        pub written:   Vec<String>,
        /// The files taken away: the record held them as written by the generation and no class
        /// names them any more.
        pub removed:   Vec<String>,
    }

    impl HumanRender for RenderReport {
        fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
            write!(
                out,
                "{} agent files, from {} into {}",
                self.agents.len(),
                self.authored,
                self.generated
            )?;
            if !self.unnamed.is_empty() {
                write!(
                    out,
                    "\n\nauthored and named by no class, not generated: {}",
                    self.unnamed.join(", ")
                )?;
            }
            if !self.removed.is_empty() {
                write!(
                    out,
                    "\n\ngenerated earlier by a class that names it no more, taken away: {}",
                    self.removed.join(", ")
                )?;
            }
            if !self.unclaimed.is_empty() {
                // Named rather than removed: on disk one is the same as a file
                // somebody put there.
                write!(
                    out,
                    "\n\nin the generated directory and generated by no class, left alone: {}",
                    self.unclaimed.join(", ")
                )?;
            }
            Ok(())
        }
    }

    /// `homma agents render`: the class rows of the content repository at
    /// the manifest `manifest` say which personas are generated. With `against`, nothing is
    /// written and the files the classes give are compared with that directory instead.
    pub fn run(
        cfg: &Config,
        manifest: &Path,
        against: Option<&Path>,
        format: OutputFormat,
    ) -> Result<Outcome> {
        let src = authored_dir(cfg);
        let dst = cfg.workspace.path.join(GENERATED);
        let corpus = load(&src)?;
        // An identity's definition sits in the same directory and is neither a
        // persona's to overwrite nor stray.
        let (identities, hands) = crate::cmd::identity::with_layout(cfg, |layout| {
            crate::cmd::identity::refuse_collisions(layout, &corpus)?;
            let hands = layout.hands().ok().map(|h| h.as_path().to_path_buf());
            Ok((homma_org::character::claimed_names(layout), hands))
        })?;
        let rows = match seats::load(&crate::cmd::seat::content(cfg, manifest)?) {
            Ok(rows) => rows,
            Err(refused) => {
                for r in &refused {
                    println!("{r}");
                }
                return Ok(Outcome::Exit(1));
            },
        };
        if let Some(dir) = against {
            return compared(cfg, &corpus, &rows, &identities, dir);
        }
        let root = &cfg.workspace.path;
        let clone = homma_api::AbsPath::new(std::path::absolute(root)?)?;
        let denied = crate::cmd::agent::denied_for_aggregating(cfg, &clone)?;
        // The record of a tree lies in its own git directory; a tree that is no git work tree
        // keeps none.
        let record = homma_core::release::git::git_dir(root)
            .ok()
            .map(|dir| dir.join(record::RECORD));
        let at = generation::Where {
            root,
            corpus: &src,
            dst: &dst,
            record: record.as_deref(),
            identities: &identities,
            denied: &denied,
        };
        let report = generation::generate(&at, || {
            let read = files_read(cfg, manifest, &rows);
            let dirs = dirs_listed(root, &src, &dst, hands, manifest, cfg);
            Ok(generation::Loaded {
                rows,
                read,
                dirs,
            })
        })?;
        emit(
            &RenderReport {
                authored:  src.display().to_string(),
                generated: dst.display().to_string(),
                agents:    report.files,
                unnamed:   report.unnamed,
                unclaimed: report.unclaimed,
                made:      report.made,
                full:      report.full,
                written:   report.written,
                removed:   report.removed,
            },
            format,
        )?;
        Ok(Outcome::Ok)
    }

    /// The files the generation reads to know which files there are: the manifest, each layer and
    /// each row file of the classes.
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

    /// The directories whose entries decide which files there are: every directory of the
    /// registry's rows, the agent corpus's, the agents directory itself, the identities'
    /// characters' and each directory a layer of the manifest lies in.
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

    /// The files the classes give compared with the agent files of `dir`, which lies under the
    /// workspace root or the host's config directory: one line a file that differs, its name and
    /// `differs`, `missing` or `extra`, no text of a file, exit 1 where any is printed. An
    /// identity's definition in `dir` is not extra.
    fn compared(
        cfg: &Config,
        corpus: &Personas,
        rows: &seats::Rows,
        identities: &[String],
        dir: &Path,
    ) -> Result<Outcome> {
        let Some(dir) = crate::cmd::seat::contained(cfg, dir)? else {
            println!(
                "{} lies under neither the workspace root nor the host's config directory",
                dir.display()
            );
            return Ok(Outcome::Exit(1));
        };
        if !dir.as_path().is_dir() {
            println!("{dir} is not a directory");
            return Ok(Outcome::Exit(1));
        }
        let (files, _) = corpus
            .files(rows)
            .context("rendering the agent files the classes give")?;
        let differences = compare(&files, dir.as_path(), |stem| {
            identities.iter().any(|n| n == stem)
        })
        .with_context(|| format!("comparing the agent files with {dir}"))?;
        for d in &differences {
            let word = match d.how {
                How::Differs => "differs",
                How::Missing => "missing",
                How::Extra => "extra",
            };
            println!("{} {word}", d.file);
        }
        Ok(if differences.is_empty() { Outcome::Ok } else { Outcome::Exit(1) })
    }
}
