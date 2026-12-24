//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! `homma milestone`: where the current milestone began, the steps that record
//! it, and the reports over the range since. The logic lives in
//! `homma_core::milestone`; this wires it to the manifest and the terminal.

use std::io::Write;

use anyhow::Result;
use homma_core::milestone::branches::{Branch, branches};
use homma_core::milestone::range::{Partition, StandIn, partition, stand_ins};
use homma_core::milestone::record::{Mark, Row, Source, base};
use homma_core::milestone::steps::{Shown, freeze, latest, mark, pin, show};
use kolli::set;
use serde::Serialize;

use crate::cli::{Homma, OutputFormat, milestone as cli};
use crate::cmd::more::quoted::spelled;
use crate::cmd::more::{self, Answer, Cut, Line, Word};
use crate::cmd::util::{branches_for, resolve_repo};
use crate::cmd::{Globals, Outcome, config_path, load_config, tools};
use crate::output::{HumanRender, emit};

/// A `homma milestone` verb with what its line gave.
pub enum MilestoneOp {
    Base {
        repo: String,
    },
    Freeze {
        repo: String,
    },
    Pin {
        repo: String,
        sha:  Option<String>,
    },
    Mark {
        repo: String,
        sha:  String,
        tag:  bool,
    },
    Show {
        repo: String,
        n:    Option<usize>,
    },
    Partition {
        repo: String,
        base: String,
        head: String,
    },
    StandIns {
        repo: String,
        base: String,
        head: String,
    },
    Branches {
        repo:      String,
        /// Whether the files in conflict are named, or only counted.
        conflicts: bool,
    },
}

/// The base: the sha, and whether the record or a tag answered.
#[derive(Debug, Serialize)]
struct BaseReport {
    repo:   String,
    sha:    String,
    source: Source,
}

impl HumanRender for BaseReport {
    fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
        write!(out, "{}", self.sha)
    }
}

/// A mark made; a person is told nothing, a pipe gets the mark.
#[derive(Debug, Serialize)]
struct MarkReport {
    repo: String,
    sha:  String,
    at:   String,
}

impl HumanRender for MarkReport {
    fn render_human(&self, _out: &mut dyn Write) -> std::io::Result<()> {
        Ok(())
    }
}

/// A row written by `freeze` or `pin`: a person gets it as `show` prints it, a
/// pipe gets the row.
#[derive(Debug, Serialize)]
struct RowReport {
    repo:  String,
    row:   Row,
    shown: Option<Shown>,
}

impl HumanRender for RowReport {
    fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
        match &self.shown {
            Some(s) => write!(out, "{}", block(s)),
            None => Ok(()),
        }
    }
}

/// The recorded milestones with their ranges.
#[derive(Debug, Serialize)]
struct ShowReport {
    repo:       String,
    milestones: Vec<Shown>,
}

impl HumanRender for ShowReport {
    fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
        let blocks: Vec<String> = self.milestones.iter().map(block).collect();
        write!(out, "{}", blocks.join("\n\n"))
    }
}

/// One milestone as lines, each revision named and each unset one left out.
fn block(s: &Shown) -> String {
    let mut lines = vec![format!("milestone {}", s.n)];
    let mut line = |name: &str, value: &Option<String>, date: &Option<String>| {
        if let Some(v) = value {
            let day = date.as_ref().map_or(String::new(), |d| format!("  {d}"));
            lines.push(format!("  {name:<7} {v}{day}"));
        }
    };
    line("base", &s.base, &None);
    line("freeze", &s.freeze, &s.freeze_at);
    line("head", &s.head, &None);
    line("tip", &s.tip, &s.at);
    line("epoch", &s.epoch, &None);
    line("review", &s.review, &None);
    lines.join("\n")
}

#[derive(Debug, Serialize)]
struct PartitionReport {
    repo:       String,
    partitions: Vec<Partition>,
}

impl HumanRender for PartitionReport {
    fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
        let rows: Vec<String> = self
            .partitions
            .iter()
            .map(|p| {
                format!(
                    "{:>7}  {} {}  ({} {}, +{} -{})",
                    p.changed(),
                    p.unit,
                    p.kind.word(),
                    p.files,
                    if p.files == 1 { "file" } else { "files" },
                    p.added,
                    p.deleted
                )
            })
            .collect();
        write!(out, "{}", rows.join("\n"))
    }
}

#[derive(Debug, Serialize)]
struct StandInReport {
    repo:      String,
    stand_ins: Vec<StandIn>,
}

impl HumanRender for StandInReport {
    fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
        let rows: Vec<String> = self
            .stand_ins
            .iter()
            .map(|s| format!("{}:{}  {}  {}", s.file, s.line, s.marker, s.text))
            .collect();
        write!(out, "{}", rows.join("\n"))
    }
}

#[derive(Debug, Serialize)]
struct BranchReport {
    repo:     String,
    branches: Vec<Branch>,
}

impl BranchReport {
    /// A line a branch, the files it conflicts in counted on it, and named under it where `named`.
    fn lines(&self, named: bool) -> String {
        let mut text = String::new();
        for b in &self.branches {
            text.push_str(&format!(
                "{}  {}  {} lines  {} commits",
                b.name,
                b.call.word(),
                b.changed,
                b.commits
            ));
            if !b.conflicts.is_empty() {
                let count = b.conflicts.len();
                let files = if count == 1 { "file" } else { "files" };
                text.push_str(&format!("  conflicts: {count} {files}"));
            }
            if let Some(why) = &b.reason {
                // Git may say more than one line, and a branch is one.
                let why = why.lines().collect::<Vec<_>>().join("; ");
                text.push_str(&format!("  reason: {why}"));
            }
            text.push('\n');
            if named {
                for file in &b.conflicts {
                    text.push_str(&format!("    {}\n", spelled(file)));
                }
            }
        }
        text
    }

    /// What a person is answered: the lines, and where the files they leave out come to `cap`
    /// bytes, the line that names them.
    ///
    /// # Errors
    /// The name of the repository is no operand of a line.
    fn answer(&self, named: bool, cap: u64) -> Result<Answer> {
        let text = self.lines(named);
        let left_out = self.lines(true).len() - text.len();
        let answer = Answer::of(text);
        if u64::try_from(left_out).is_ok_and(|bytes| bytes < cap) {
            return Ok(answer);
        }
        let line = Line::<cli::Branches, set![cli::Milestone, Homma]>::new()
            .with::<cli::Conflicts, _>()
            .operand(Word::read(&self.repo)?);
        Ok(answer.choice("the files in conflict", line.typed()))
    }
}

/// What `emit` asks of every report. A person is answered by [`BranchReport::answer`], so nothing
/// reaches this.
impl HumanRender for BranchReport {
    fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
        write!(out, "{}", self.lines(false).trim_end())
    }
}

pub fn run(globals: &Globals, op: &MilestoneOp) -> Result<Outcome> {
    let cfg = load_config(globals)?;
    let repo_of = |name: &str| resolve_repo(&cfg, Some(name));
    match op {
        MilestoneOp::Base {
            repo,
        } => {
            let (name, _, root) = repo_of(repo)?;
            let (trunk, _) = branches_for(&cfg, &root);
            let (sha, source) = base(&root, trunk)?;
            emit(
                &BaseReport {
                    repo: name.to_string(),
                    sha,
                    source,
                },
                globals.output,
            )?;
        },
        MilestoneOp::Freeze {
            repo,
        } => {
            let (name, _, root) = repo_of(repo)?;
            let (trunk, _) = branches_for(&cfg, &root);
            let row = freeze(&root, trunk)?;
            emit(
                &RowReport {
                    repo: name.to_string(),
                    row,
                    shown: latest(&root)?,
                },
                globals.output,
            )?;
        },
        MilestoneOp::Pin {
            repo,
            sha,
        } => {
            let (name, _, root) = repo_of(repo)?;
            let (trunk, _) = branches_for(&cfg, &root);
            let row = pin(&root, trunk, sha.as_deref())?;
            emit(
                &RowReport {
                    repo: name.to_string(),
                    row,
                    shown: latest(&root)?,
                },
                globals.output,
            )?;
        },
        MilestoneOp::Show {
            repo,
            n,
        } => {
            let (name, _, root) = repo_of(repo)?;
            let (trunk, _) = branches_for(&cfg, &root);
            let milestones = show(&root, trunk, *n)?;
            emit(
                &ShowReport {
                    repo: name.to_string(),
                    milestones,
                },
                globals.output,
            )?;
        },
        MilestoneOp::Mark {
            repo,
            sha,
            tag,
        } => {
            let (name, _, root) = repo_of(repo)?;
            let (trunk, _) = branches_for(&cfg, &root);
            let Mark {
                sha,
                at,
            } = mark(&root, trunk, sha, *tag)?;
            // quiet on success for a person; a pipe is handed the mark
            if matches!(globals.output, OutputFormat::Json) {
                emit(
                    &MarkReport {
                        repo: name.to_string(),
                        sha,
                        at,
                    },
                    globals.output,
                )?;
            }
        },
        MilestoneOp::Partition {
            repo,
            base,
            head,
        } => {
            let (name, _, root) = repo_of(repo)?;
            let partitions = partition(&root, base, head)?;
            emit(
                &PartitionReport {
                    repo: name.to_string(),
                    partitions,
                },
                globals.output,
            )?;
        },
        MilestoneOp::StandIns {
            repo,
            base,
            head,
        } => {
            let (name, _, root) = repo_of(repo)?;
            let stand_ins = stand_ins(&root, base, head)?;
            emit(
                &StandInReport {
                    repo: name.to_string(),
                    stand_ins,
                },
                globals.output,
            )?;
        },
        MilestoneOp::Branches {
            repo,
            conflicts,
        } => {
            let (name, _, root) = repo_of(repo)?;
            let (trunk, release) = branches_for(&cfg, &root);
            let report = BranchReport {
                repo:     name.to_string(),
                branches: branches(&root, trunk, release)?,
            };
            if matches!(globals.output, OutputFormat::Json) {
                emit(&report, globals.output)?;
            } else {
                let settings = more::settings(Some(&cfg))?;
                let answer = report.answer(*conflicts, settings.cap_bytes.get())?;
                let kept_in = tools::root(&config_path(globals));
                return more::said(&kept_in, &settings, Cut::AtTheCap, &answer);
            }
        },
    }
    Ok(Outcome::Ok)
}
