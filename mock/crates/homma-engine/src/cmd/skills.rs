//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma skills ...`: the workspace's own skill corpus.
//!
//! `list` says what exists and what each one is for. `render` writes the tree a
//! session finds, from the templates that are authored.

use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use homma_core::Config;
use homma_org::modes::Modes;
use homma_org::skills::Skills;
use serde::Serialize;

use crate::cli::{ModesArgs, OutputFormat, SessionArgs};
use crate::cmd::rules;
use crate::output::{HumanRender, emit};

/// Where the corpus is authored, relative to the workspace root.
pub const AUTHORED: &str = ".shared/skills";
/// Where the generated tree goes, relative to the workspace root.
pub const GENERATED: &str = ".claude/skills";

pub fn authored_dir(cfg: &Config) -> PathBuf {
    cfg.workspace.path.join(AUTHORED)
}

pub fn load(dir: &Path) -> Result<Skills> {
    Skills::load(dir).with_context(|| format!("reading the skill corpus at {}", dir.display()))
}

/// The skills authored where `skills render` reads them, none where there is no such directory: a
/// content repository may have rules and no skills.
pub(crate) fn authored(cfg: &Config) -> Result<Skills> {
    let dir = authored_dir(cfg);
    if !dir.is_dir() {
        return Ok(Skills::default());
    }
    load(&dir)
}

pub mod list {
    use super::*;

    /// Every skill and what it is for.
    #[derive(Debug, Serialize)]
    pub struct ListReport {
        pub skills: Vec<Entry>,
    }

    /// One skill.
    #[derive(Debug, Serialize)]
    pub struct Entry {
        pub name:        String,
        pub description: String,
    }

    impl HumanRender for ListReport {
        fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
            if self.skills.is_empty() {
                return write!(out, "no skills are authored here");
            }
            for (i, s) in self.skills.iter().enumerate() {
                if i > 0 {
                    writeln!(out)?;
                }
                writeln!(out, "  {}", s.name)?;
                write!(out, "    {}", s.description)?;
            }
            Ok(())
        }
    }

    pub fn run(cfg: &Config, format: OutputFormat) -> Result<()> {
        let corpus = load(&authored_dir(cfg))?;
        emit(
            &ListReport {
                skills: corpus
                    .skills
                    .iter()
                    .map(|s| {
                        Entry {
                            name:        s.name.clone(),
                            description: s.meta.description.clone(),
                        }
                    })
                    .collect(),
            },
            format,
        )?;
        Ok(())
    }
}

/// The modes the caller names, none where it names none.
pub fn modes(cfg: &Config, args: &ModesArgs) -> Result<Modes> {
    let (Some(dir), Some(prefix), Some(max)) = (&args.modes, &args.mode_prefix, args.mode_body_max)
    else {
        return Ok(Modes::default());
    };
    let dir = cfg.workspace.path.join(dir);
    Modes::load(&dir, prefix, max)
        .with_context(|| format!("reading the modes at {}", dir.display()))
}

pub mod render {
    use super::*;

    /// What the generation pass wrote.
    #[derive(Debug, Serialize)]
    pub struct RenderReport {
        pub authored:  String,
        pub generated: String,
        pub skills:    Vec<String>,
        /// The mode skills written, empty where the gate is off.
        pub modes:     Vec<String>,
        /// The skills and the mode skills this session does not load, no
        /// directory written for them.
        pub withheld:  Vec<String>,
        /// Whether the effort keys and the mode skills were kept.
        pub effort:    bool,
        pub files:     usize,
        /// Directories in the generated tree that no authored skill claims.
        pub unclaimed: Vec<String>,
    }

    impl HumanRender for RenderReport {
        fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
            write!(
                out,
                "{} skills, {} files, from {} into {}",
                self.skills.len(),
                self.files,
                self.authored,
                self.generated
            )?;
            if self.effort {
                write!(
                    out,
                    "\n\n{} mode skills, effort keys kept",
                    self.modes.len()
                )?;
            } else {
                write!(
                    out,
                    "\n\neffort keys taken out and no mode skill written, as --no-effort asked"
                )?;
            }
            if !self.withheld.is_empty() {
                write!(
                    out,
                    "\n\n{} skills not for this session, nothing written: {}",
                    self.withheld.len(),
                    self.withheld.join(", ")
                )?;
            }
            if !self.unclaimed.is_empty() {
                // Named rather than removed: one is either a skill not moved to
                // the authored side yet or something else entirely, and this
                // pass cannot tell which.
                write!(
                    out,
                    "\n\nin the generated tree and authored nowhere, left alone: {}",
                    self.unclaimed.join(", ")
                )?;
            }
            Ok(())
        }
    }

    /// Render the skills and the modes the caller names that the session loads,
    /// keeping the effort keys and the mode skills unless `--no-effort` asked
    /// for them out. A skill or a mode the session does not load is taken away
    /// where an earlier run wrote it.
    pub fn run(
        cfg: &Config,
        manifest: &Path,
        session: &SessionArgs,
        args: &ModesArgs,
        format: OutputFormat,
    ) -> Result<()> {
        let effort = !args.no_effort;
        let src = authored_dir(cfg);
        let dst = cfg.workspace.path.join(GENERATED);
        let corpus = load(&src)?;
        let modes = modes(cfg, args)?;
        if let Some(clash) = corpus.skills.iter().find(|s| modes.claims(&s.name)) {
            anyhow::bail!(
                "the skill `{}` and a mode's skill have the same name, and both would be written to \
                 one directory",
                clash.name
            );
        }
        let session = rules::current_session(cfg, manifest, session)?;
        // The role rows are read only where something names a role, so a
        // corpus that declares none needs no content repository to render.
        let names_a_role = session.role.is_some()
            || corpus.skills.iter().any(|s| !s.meta.roles.is_empty())
            || modes.modes.iter().any(|m| !m.meta.roles.is_empty());
        if names_a_role {
            let roles = rules::role_rows(cfg, manifest)?;
            rules::known_role(&session, &roles)?;
            let known: Vec<&str> = roles.iter().map(String::as_str).collect();
            corpus.check_roles(&known)?;
            modes.check_roles(&known)?;
        }
        let mut written = corpus
            .render(&dst, effort, &session)
            .with_context(|| format!("generating skills into {}", dst.display()))?;
        let mode_names = if effort {
            written.extend(
                modes
                    .render(&dst, &session)
                    .with_context(|| format!("generating mode skills into {}", dst.display()))?,
            );
            modes
                .admitted(&session)
                .map(|m| modes.skill_name(m))
                .collect()
        } else {
            modes.remove(&dst)?;
            Vec::new()
        };
        let withheld = corpus
            .withheld(&session)
            .map(|s| s.name.clone())
            .chain(
                modes
                    .modes
                    .iter()
                    .filter(|m| !homma_org::admit::admits(&session, &m.meta))
                    .map(|m| modes.skill_name(m)),
            )
            .collect();
        let mut unclaimed = corpus.unclaimed(&dst)?;
        unclaimed.retain(|n| !modes.claims(n));
        emit(
            &RenderReport {
                authored: src.display().to_string(),
                generated: dst.display().to_string(),
                skills: corpus
                    .skills
                    .iter()
                    .filter(|s| homma_org::admit::admits(&session, &s.meta))
                    .map(|s| s.name.clone())
                    .collect(),
                modes: mode_names,
                withheld,
                effort,
                files: written.len(),
                unclaimed,
            },
            format,
        )?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "skills_tests.rs"]
mod tests;
