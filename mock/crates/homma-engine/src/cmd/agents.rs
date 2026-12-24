//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma agents ...`: the workspace's own personas.
//!
//! `list` says what exists and what each one is for. `render` writes the agent files of the bound
//! seat: one a class with an agent facet that the seat may dispatch or whose facet its main thread
//! runs, from the template the class names, and none for a session with no binding.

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
pub(crate) mod tree;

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
    use homma_org::agents::{Facets, How, compare};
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
        /// The tree's generation record did not read, by its path and cause, and was begun
        /// afresh.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub unread:    Option<String>,
        /// That no agent file is given, why, and what gives one, where there are templates to give one
        /// from: the whole of it, since a program prints this field alone.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub none:      Option<String>,
    }

    /// The line saying the generation record `why` names did not read and was begun afresh.
    pub(crate) fn unread_line(why: &str) -> String {
        format!(
            "{why}: it is begun afresh, so nothing is taken away this time and each file it held \
             that no class gives is named and left"
        )
    }

    impl HumanRender for RenderReport {
        fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
            match &self.none {
                Some(none) => write!(out, "{none}")?,
                None => {
                    write!(
                        out,
                        "{} agent files, from {} into {}",
                        self.agents.len(),
                        self.authored,
                        self.generated
                    )?;
                },
            }
            if let Some(why) = &self.unread {
                write!(out, "\n\n{}", unread_line(why))?;
            }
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

    /// `homma agents render`: the class rows of the content repository at the manifest `manifest`
    /// and the seat bound in the clone say which personas are generated, none where no seat is
    /// bound. Where there are templates and none is, the report says why and the exit is 1. With
    /// `against`, nothing is written and the files the bound seat is given, or those of the seat or
    /// role `seat` names, are compared with that directory instead.
    pub fn run(
        cfg: &Config,
        manifest: &Path,
        against: Option<&Path>,
        seat: Option<&str>,
        format: OutputFormat,
    ) -> Result<Outcome> {
        if let Some(dir) = against {
            return against_dir(cfg, manifest, dir, seat);
        }
        let bound = match tree::bound(&cfg.workspace.path) {
            Ok(bound) => bound,
            Err(failure) => return unread(failure),
        };
        let given = bound.clone().unwrap_or_default();
        let generated = match tree::generate(cfg, manifest, &given, true) {
            Ok(generated) => generated,
            Err(e) => {
                let Some(refused) = e.downcast_ref::<tree::RowsRefused>() else {
                    return Err(e);
                };
                for line in &refused.0 {
                    println!("{line}");
                }
                return Ok(Outcome::Exit(1));
            },
        };
        let (src, dst, report) = (generated.src, generated.dst, generated.report);
        let none = if report.files.is_empty() { none_given(cfg, bound.is_some())? } else { None };
        let ended = if none.is_some() { Outcome::Exit(1) } else { Outcome::Ok };
        emit(
            &RenderReport {
                authored: src.display().to_string(),
                generated: dst.display().to_string(),
                agents: report.files,
                unnamed: report.unnamed,
                unclaimed: report.unclaimed,
                made: report.made,
                full: report.full,
                written: report.written,
                removed: report.removed,
                unread: report.unread,
                none,
            },
            format,
        )?;
        Ok(ended)
    }

    /// That none of the templates that are there gave an agent file, why, a seat `bound` or none, and
    /// what gives one; nothing where there are no templates.
    fn none_given(cfg: &Config, bound: bool) -> Result<Option<String>> {
        let (who, gives) = if bound {
            (
                "the bound seat",
                "an agent facet of a class it holds or may dispatch gives one",
            )
        } else {
            (
                "no seat is bound here, and a session with none",
                "`homma seat bind` binds one",
            )
        };
        let templates = held(cfg)?.len();
        Ok((templates > 0).then(|| {
            format!(
                "no agent file is given: {who} is given none of the {templates} templates of {}; {gives}",
                authored_dir(cfg).display()
            )
        }))
    }

    /// A binding record that does not read is its one line and exit 1, any other failure is the
    /// failure.
    fn unread(failure: anyhow::Error) -> Result<Outcome> {
        if failure
            .downcast_ref::<crate::cmd::seat::RecordUnread>()
            .is_none()
        {
            return Err(failure);
        }
        println!("{failure}");
        Ok(Outcome::Exit(1))
    }

    /// The files of the bound seat, or of the seat or role `seat` names, compared with `dir`: the
    /// corpus, the identities and the rows read, and nothing written.
    fn against_dir(
        cfg: &Config,
        manifest: &Path,
        dir: &Path,
        seat: Option<&str>,
    ) -> Result<Outcome> {
        let given = match seat {
            None => {
                match tree::bound(&cfg.workspace.path) {
                    Ok(bound) => bound.unwrap_or_default(),
                    Err(failure) => return unread(failure),
                }
            },
            Some(id) => {
                let ws = crate::cmd::org::load(manifest)?;
                match crate::cmd::seat::named(cfg, manifest, &ws, id)? {
                    Ok((_, seat)) => tree::of_seat(&seat),
                    Err(lines) => {
                        for line in lines {
                            println!("{line}");
                        }
                        return Ok(Outcome::Exit(1));
                    },
                }
            },
        };
        let corpus = load(&authored_dir(cfg))?;
        match against(cfg, manifest, &corpus, dir, &given)? {
            Against::Refused(lines) => {
                for line in lines {
                    println!("{line}");
                }
                Ok(Outcome::Exit(1))
            },
            Against::Compared(differences) => {
                for (file, word) in &differences {
                    println!("{file} {word}");
                }
                Ok(if differences.is_empty() { Outcome::Ok } else { Outcome::Exit(1) })
            },
        }
    }

    /// What the files the classes give came to against a directory.
    pub(crate) enum Against {
        /// The rows do not load, or the directory is not one the comparison reads: the lines saying so.
        Refused(Vec<String>),
        /// Each file that differs, its name and `differs`, `missing` or `extra`.
        Compared(Vec<(String, &'static str)>),
    }

    /// The files `given` names compared with the agent files of `dir`, which lies under the
    /// workspace root or the host's config directory: each file that differs, its name and
    /// `differs`, `missing` or `extra`, no text of a file. An identity's definition in `dir` is not
    /// extra. The corpus, the identities and the rows are read, and nothing is written.
    pub(crate) fn against(
        cfg: &Config,
        manifest: &Path,
        corpus: &Personas,
        dir: &Path,
        given: &Facets,
    ) -> Result<Against> {
        // An identity's definition sits in the same directory and is neither a persona's to
        // overwrite nor stray.
        let identities = crate::cmd::identity::with_layout(cfg, |layout| {
            crate::cmd::identity::refuse_collisions(layout, corpus)?;
            Ok(homma_org::character::claimed_names(layout))
        })?;
        let rows = match seats::load(&crate::cmd::seat::content(cfg, manifest)?) {
            Ok(rows) => rows,
            Err(refused) => {
                return Ok(Against::Refused(
                    refused.iter().map(ToString::to_string).collect(),
                ));
            },
        };
        let Some(dir) = crate::cmd::seat::contained(cfg, dir)? else {
            return Ok(Against::Refused(vec![format!(
                "{} lies under neither the workspace root nor the host's config directory",
                dir.display()
            )]));
        };
        if !dir.as_path().is_dir() {
            return Ok(Against::Refused(vec![format!("{dir} is not a directory")]));
        }
        let (files, _) = corpus
            .files_of(&rows, given)
            .context("rendering the agent files the seat is given")?;
        let differences = compare(&files, dir.as_path(), |stem| {
            identities.iter().any(|n| n == stem)
        })
        .with_context(|| format!("comparing the agent files with {dir}"))?;
        Ok(Against::Compared(
            differences
                .into_iter()
                .map(|d| {
                    let word = match d.how {
                        How::Differs => "differs",
                        How::Missing => "missing",
                        How::Extra => "extra",
                    };
                    (d.file, word)
                })
                .collect(),
        ))
    }
}
