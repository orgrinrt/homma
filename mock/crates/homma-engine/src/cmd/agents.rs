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

/// The authored corpus of the workspace `cfg` resolved.
pub fn authored_dir(cfg: &Config) -> PathBuf {
    cfg.workspace.path.join(AUTHORED)
}

/// Every persona under `dir`, with the directory named in the error when one
/// of them does not read.
pub fn load(dir: &Path) -> Result<Personas> {
    Personas::load(dir).with_context(|| format!("reading the agent corpus at {}", dir.display()))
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
        /// Generated files whose template is gone, left where they are.
        pub unclaimed: Vec<String>,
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
            if !self.unclaimed.is_empty() {
                // Named rather than removed: on disk one is the same as a file
                // somebody put there.
                write!(
                    out,
                    "\n\nin the generated directory and authored nowhere, left alone: {}",
                    self.unclaimed.join(", ")
                )?;
            }
            Ok(())
        }
    }

    /// `homma agents render`: the class rows of the content repository at
    /// the manifest `manifest` say which personas are generated.
    pub fn run(cfg: &Config, manifest: &Path, format: OutputFormat) -> Result<Outcome> {
        let src = authored_dir(cfg);
        let dst = cfg.workspace.path.join(GENERATED);
        let corpus = load(&src)?;
        // An identity's definition sits in the same directory and is neither a
        // persona's to overwrite nor stray.
        let identities = crate::cmd::identity::with_layout(cfg, |layout| {
            crate::cmd::identity::refuse_collisions(layout, &corpus)?;
            Ok(homma_org::character::claimed_names(layout))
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
        let rendered = corpus
            .render(&rows, &dst)
            .with_context(|| format!("generating the agent files into {}", dst.display()))?;
        let mut unclaimed = corpus.unclaimed(&dst)?;
        unclaimed.retain(|name| !identities.contains(name));
        emit(
            &RenderReport {
                authored: src.display().to_string(),
                generated: dst.display().to_string(),
                agents: rendered
                    .written
                    .iter()
                    .filter_map(|p| p.file_stem()?.to_str().map(str::to_string))
                    .collect(),
                unnamed: rendered.unnamed,
                unclaimed,
            },
            format,
        )?;
        Ok(Outcome::Ok)
    }
}
