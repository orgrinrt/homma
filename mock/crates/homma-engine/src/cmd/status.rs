//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma status`: what state the workspace is in.
//!
//! Covers every population homma can report without touching the network: the
//! manifest and its forges, the agent surfaces including whether each repo's
//! git hooks are wired, the shared tool configs, and the working tree.
//!
//! By default it prints only what is not in the state it should be in. That is
//! what the question is usually asking, and it is what keeps the answer
//! readable across a workspace of thirty members. `--full` prints every
//! population it reads whole.
//!
//! A call that names populations has those read and no other.
//!
//! The narrower verbs stay the place to see one population entirely, healthy
//! entries included. What this buys is not having to know which of them to
//! reach for.
//!
//! The doc surfaces are deliberately not here. `homma docs status` reports what
//! each repo ships, and a repo missing a `CHANGELOG.md` is not in a state that
//! stops anything: it is a survey rather than a fault.

use std::io::Write;
#[cfg(unix)]
use std::process::Stdio;
#[cfg(unix)]
use std::time::Duration;

use anyhow::Result;
#[cfg(unix)]
use homma_core::engine_behind::{Behind, Told};
#[cfg(unix)]
use homma_core::engine_pin::{ENGINE_COMMIT, ENGINE_URL};
use homma_core::local::{Local, LocalError};
use homma_core::{Config, ForgeKind, Injected};
use serde::Serialize;

use crate::cli::OutputFormat;
use crate::cmd::agent::status::RepoAgentState;
use crate::cmd::config::ConfigReport;
use crate::cmd::stray_targets::{self, StrayTarget};
#[cfg(unix)]
use crate::cmd::util::bounded;
use crate::cmd::{Outcome, config, util};
use crate::output::{HumanRender, emit};

pub mod only;

use only::{Population, Selection};

/// Top-level success payload for `homma status`.
///
/// Fields are added rather than restructured as populations join, so anything
/// reading this document keeps working and simply ignores what it does not
/// know. A population is `None` where the call named others, and the document then
/// has no key for it: an empty one would say it was read.
#[derive(Debug, Serialize)]
pub struct StatusReport {
    pub workspace:      WorkspaceLine,
    /// What this clone is for, out of `homma.local.toml`. `null` where the
    /// clone has no such file, or has one that does not load.
    pub instance:       Option<homma_core::local::Instance>,
    /// Why `homma.local.toml` did not load, where it is there and does not.
    /// The one place a broken file is reported; the loader reads only `repos` from it and widens the scope.
    pub instance_error: Option<String>,
    /// Where the instance's values came from, where the file names a project: the
    /// project, and the dotted paths inherited, set here, overridden and unset.
    pub project:        Option<homma_core::inherit::Provenance>,
    /// The stored config a clone holds a full copy of, with no project line, so
    /// a change to the store will not reach it. `homma local install` migrates.
    pub holds_copy_of:  Option<String>,
    /// Repositories the instance's scope names that no clone provides. Not an error: a
    /// container that has not attached one yet is ordinary. Empty with no scope.
    pub not_cloned:     Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forges:         Option<Vec<ForgeLine>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repos:          Option<Vec<RepoLine>>,
    /// What the workspace's own tools said, in the order `[[status.inject]]`
    /// declares them. Empty where the manifest declares none, which is most of
    /// them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub injected:       Option<Vec<Injected>>,
    /// The agent surfaces, per repo, including the git hooks wiring.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent:          Option<Vec<RepoAgentState>>,
    /// The shared tool configs, per repo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub configs:        Option<ConfigReport>,
    /// The working tree, per repo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub worktrees:      Option<Vec<WorktreeLine>>,
    /// Build directories other than the workspace's one `target/`, with their
    /// sizes. Empty is the healthy state, and it is the one thing here that
    /// is walked from the disk rather than read from a repository.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stray_targets:  Option<Vec<StrayTarget>>,
}

#[derive(Debug, Serialize)]
pub struct WorkspaceLine {
    pub name:                   String,
    pub path:                   String,
    pub default_public_branch:  String,
    pub default_working_branch: String,
    /// Every manifest key this engine reads, as a dotted path with a map's
    /// keys `*`, derived from the types that read the manifest.
    pub reads:                  Vec<String>,
    /// Why `reads` is empty where the key probe could not read a manifest
    /// type; none where it could.
    pub reads_unknown:          Option<String>,
    /// The keys under `[paths]` this engine does not read, sorted; empty
    /// where there is none, or where `[paths]` is not a table.
    pub unread_paths:           Vec<String>,
    /// The entries of the manifest's top level and of `[agent]` this engine
    /// does not read, sorted; empty where there is none. An engine older than
    /// this field refuses a manifest with such an entry, so the field being
    /// there is what a manifest's owner checks before adding one.
    pub unread:                 Vec<String>,
    /// What to do about `unread`, by the manifest's engine pin; none where
    /// nothing is unread.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unread_advice:          Option<String>,
    /// What is newer of the engine pin than the engine its lock holds, by the launcher's last ask;
    /// none where nothing is, and where the lock is not the one this engine runs from.
    #[cfg(unix)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub behind:                 Option<Behind>,
}

#[derive(Debug, Serialize)]
pub struct ForgeLine {
    pub name:      String,
    pub kind:      String,
    pub base_url:  String,
    pub api_url:   String,
    pub token_env: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct RepoLine {
    pub name:           String,
    /// Absent where the clone's remote names no configured forge, which is a
    /// real state rather than a gap: a member with a local remote has none.
    pub forge:          Option<String>,
    /// Absent on the same terms.
    pub owner:          Option<String>,
    pub local_path:     String,
    pub public_branch:  String,
    pub working_branch: String,
}

/// One repo's working tree.
#[derive(Debug, Serialize)]
pub struct WorktreeLine {
    pub repo:    String,
    /// `None` where the path is not a repository, or is not there at all.
    pub branch:  Option<String>,
    pub clean:   bool,
    pub changes: usize,
    /// Set where the tree could not be read, which is a state rather than a
    /// failure of the command: a member the workspace declares and nobody has
    /// cloned reads exactly like this.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unread:  Option<String>,
}

impl WorktreeLine {
    /// Whether this has nothing worth printing in a summary.
    fn is_quiet(&self) -> bool {
        self.clean && self.unread.is_none()
    }
}

/// The populations read from beside the manifest, each where it was asked for.
#[derive(Debug, Default)]
struct Read {
    injected:      Option<Vec<Injected>>,
    agent:         Option<Vec<RepoAgentState>>,
    configs:       Option<ConfigReport>,
    worktrees:     Option<Vec<WorktreeLine>>,
    stray_targets: Option<Vec<StrayTarget>>,
}

pub fn run(
    cfg: &Config,
    local: Result<Option<Local>, LocalError>,
    manifest_dir: &std::path::Path,
    only: &Selection,
    full: bool,
    format: OutputFormat,
) -> Result<Outcome> {
    // Every population is gathered here rather than inside `build_report`, so
    // that stays a pure function of what it is handed and can be tested without
    // spawning or touching a disk.
    let read = Read {
        injected:      only.read(Population::Injected, || {
            homma_core::inject::run_all(&cfg.status, &cfg.workspace.path)
        }),
        agent:         only
            .read(Population::Agent, || {
                crate::cmd::agent::status::collect(cfg, None)
            })
            .transpose()?,
        configs:       only
            .read(Population::Configs, || config::collect(cfg, None))
            .transpose()?,
        worktrees:     only.read(Population::Worktrees, || worktrees(cfg)),
        stray_targets: only.read(Population::StrayTargets, || {
            stray_targets::collect(&cfg.workspace.path, &cfg.scope)
        }),
    };
    let mut report = build_report(cfg, only, read);
    report.carry_local(local);
    report.note_copy(manifest_dir);
    #[cfg(unix)]
    if only.is_whole() {
        report.workspace.behind = behind(cfg);
    }
    // The human rendering summarises and the document does not, so the flag
    // reaches only the first. A machine handed a document with the healthy
    // members dropped would be reading a lie about the population, and it has
    // no way to notice, where a person reading a terminal does.
    match format {
        OutputFormat::Human => {
            let mut out = std::io::stdout().lock();
            report.render(&mut out, only, full)?;
        },
        OutputFormat::Json => emit(&report, format)?,
    }
    Ok(Outcome::Ok)
}

/// What is newer of the workspace's engine pin than this engine, where the launcher told it what it is
/// and answers within the bound the manifest gives it.
#[cfg(unix)]
fn behind(cfg: &Config) -> Option<Behind> {
    let commit = std::env::var(ENGINE_COMMIT).ok()?;
    let url = std::env::var(ENGINE_URL).ok()?;
    let limit = Duration::from_millis(cfg.status.pin_limit_millis.get());
    let told = Told {
        commit: &commit,
        url:    &url,
    };
    homma_core::engine_behind::behind(&cfg.manifest, told, |query| {
        query
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let ran = bounded::run(bounded::spawn(query).ok()?, "", limit).ok()?;
        ran.status.success().then(|| ran.text().0)
    })
}

/// The working tree of every member.
fn worktrees(cfg: &Config) -> Vec<WorktreeLine> {
    use homma_core::{GixRepo, RepoOps};

    cfg.repos
        .iter()
        .map(|(name, r)| {
            let local = util::resolve_local_path(&cfg.workspace.path, &r.local_path);
            let read = GixRepo::open(&local)
                .map_err(|e| e.to_string())
                .and_then(|repo| {
                    let status = repo.status().map_err(|e| e.to_string())?;
                    let branch = repo.current_branch().map_err(|e| e.to_string())?;
                    Ok((status, branch))
                });
            match read {
                Ok((status, branch)) => {
                    WorktreeLine {
                        repo: name.clone(),
                        branch,
                        clean: status.is_clean,
                        changes: status.worktree_changes,
                        unread: None,
                    }
                },
                Err(e) => {
                    WorktreeLine {
                        repo:    name.clone(),
                        branch:  None,
                        clean:   true,
                        changes: 0,
                        unread:  Some(e),
                    }
                },
            }
        })
        .collect()
}

fn build_report(cfg: &Config, only: &Selection, read: Read) -> StatusReport {
    let (reads, reads_unknown) = match homma_core::config::keys() {
        Ok(keys) => (keys.read().iter().cloned().collect(), None),
        Err(e) => (Vec::new(), Some(e.to_string())),
    };
    // A probe that cannot read `Paths` is the fault `reads_unknown` already names.
    let unread_paths = cfg
        .paths
        .as_ref()
        .and_then(|raw| homma_api::Paths::unread(raw).ok())
        .unwrap_or_default();
    let workspace = WorkspaceLine {
        name: cfg.workspace.name.to_string(),
        path: cfg.workspace.path.display().to_string(),
        default_public_branch: cfg.defaults.public_branch.clone(),
        default_working_branch: cfg.defaults.working_branch.clone(),
        reads,
        reads_unknown,
        unread_paths,
        unread: cfg.unread.clone(),
        unread_advice: cfg.unread_advice(),
        #[cfg(unix)]
        behind: None,
    };
    let forges = only.read(Population::Forges, || {
        cfg.forges
            .iter()
            .map(|(name, f)| {
                ForgeLine {
                    name:      name.clone(),
                    kind:      forge_kind_str(f.kind).to_string(),
                    base_url:  f.base_url.clone(),
                    api_url:   f.api_url.clone(),
                    token_env: f.token_env.clone(),
                }
            })
            .collect()
    });
    let repos = only.read(Population::Repos, || {
        cfg.repos
            .iter()
            .map(|(name, r)| {
                RepoLine {
                    name:           name.clone(),
                    forge:          r.forge.clone(),
                    owner:          r.owner.clone(),
                    local_path:     r.local_path.display().to_string(),
                    public_branch:  cfg.defaults.public_branch.clone(),
                    working_branch: cfg.defaults.working_branch.clone(),
                }
            })
            .collect()
    });
    StatusReport {
        workspace,
        instance: None,
        instance_error: None,
        project: None,
        holds_copy_of: None,
        not_cloned: cfg
            .scope
            .unmet(cfg.repos.keys().map(String::as_str))
            .into_iter()
            .map(str::to_owned)
            .collect(),
        forges,
        repos,
        injected: read.injected,
        agent: read.agent,
        configs: read.configs,
        worktrees: read.worktrees,
        stray_targets: read.stray_targets,
    }
}

fn forge_kind_str(kind: ForgeKind) -> &'static str {
    match kind {
        ForgeKind::Github => "github",
        ForgeKind::Forgejo => "forgejo",
    }
}

impl StatusReport {
    /// Carry what reading `homma.local.toml` gave: the instance, or why not.
    fn carry_local(&mut self, local: Result<Option<Local>, LocalError>) {
        match local {
            Ok(l) => {
                self.project = l.as_ref().and_then(|l| l.provenance.clone());
                self.instance = l.map(|l| l.instance);
            },
            Err(e) => {
                // The whole chain, since the parse error under the file's name
                // is what says which line to fix.
                let msg = homma_core::resolve::chain(&e);
                self.instance_error = Some(msg);
            },
        }
    }

    /// Note a clone that holds a full copy of the stored config of its work,
    /// which `manifest_dir` holds the store of.
    fn note_copy(&mut self, manifest_dir: &std::path::Path) {
        let Some(i) = &self.instance else { return };
        if i.project.is_none() && homma_core::resolve::stored(manifest_dir, &i.work).is_ok() {
            self.holds_copy_of = Some(i.work.clone());
        }
    }

    /// Render for a person what was read. `full` prints it whole, and the forges and the
    /// repositories are printed under it or where `only` names them.
    pub fn render(&self, out: &mut dyn Write, only: &Selection, full: bool) -> std::io::Result<()> {
        writeln!(
            out,
            "workspace: {} ({})",
            self.workspace.name, self.workspace.path
        )?;
        writeln!(
            out,
            "  default public={}  working={}",
            self.workspace.default_public_branch, self.workspace.default_working_branch
        )?;
        if !self.workspace.reads.is_empty() {
            writeln!(
                out,
                "  reads: {} keys, listed in the json output",
                self.workspace.reads.len()
            )?;
        }
        if let Some(why) = &self.workspace.reads_unknown {
            writeln!(out, "  reads: not known, {why}")?;
        }
        if !self.workspace.unread_paths.is_empty() {
            writeln!(
                out,
                "  not read under [paths]: {}",
                self.workspace.unread_paths.join(" ")
            )?;
        }
        if !self.workspace.unread.is_empty() {
            writeln!(
                out,
                "  not read by this engine: {}",
                self.workspace.unread.join(" ")
            )?;
            if let Some(advice) = &self.workspace.unread_advice {
                writeln!(out, "  {advice}")?;
            }
        }
        #[cfg(unix)]
        if let Some(behind) = &self.workspace.behind {
            writeln!(out, "  {}", behind.line())?;
        }
        if let Some(i) = &self.instance {
            match &i.title {
                Some(title) => writeln!(out, "  this clone is for {} ({title})", i.work)?,
                None => writeln!(out, "  this clone is for {}", i.work)?,
            }
        }
        if let Some(p) = &self.project {
            writeln!(
                out,
                "  inherits {}: {} inherited, {} set here, {} overridden, {} unset",
                p.project,
                p.inherited.len(),
                p.local.len(),
                p.overridden.len(),
                p.unset.len()
            )?;
        }
        if let Some(w) = &self.holds_copy_of {
            writeln!(
                out,
                "  holds a copy of the stored {w}; `homma local install {w}` makes it inherit"
            )?;
        }
        if let Some(e) = &self.instance_error {
            writeln!(out, "  what this clone is for is unknown: {e}")?;
        }
        if !self.not_cloned.is_empty() {
            writeln!(
                out,
                "  in scope and not cloned: {}",
                self.not_cloned.join(", ")
            )?;
        }
        let forges = self.forges.as_deref().unwrap_or_default();
        if !forges.is_empty() && (full || only.names(Population::Forges)) {
            writeln!(out)?;
            writeln!(out, "forges:")?;
            for f in forges {
                let tok = f.token_env.as_deref().unwrap_or("<none>");
                writeln!(
                    out,
                    "  {} [{}] {} (api={}, token_env={})",
                    f.name, f.kind, f.base_url, f.api_url, tok
                )?;
            }
        }
        let repos = self.repos.as_deref().unwrap_or_default();
        if !repos.is_empty() && (full || only.names(Population::Repos)) {
            writeln!(out)?;
            writeln!(out, "repos:")?;
            for r in repos {
                // A member with no forge prints as one rather than as a blank
                // where a name should be, so the line says which state it is
                // in instead of leaving the reader to guess at an empty field.
                let on = match (&r.owner, &r.forge) {
                    (Some(owner), Some(forge)) => format!("{owner}/{} on {forge}", r.name),
                    (Some(owner), None) => format!("{owner}/{}, forge unknown", r.name),
                    (None, _) => format!("{}, no forge remote", r.name),
                };
                writeln!(
                    out,
                    "  {} -> {on} (path={}, public={}, working={})",
                    r.name, r.local_path, r.public_branch, r.working_branch
                )?;
            }
        }

        self.render_agent(out, full)?;
        self.render_configs(out, full)?;
        self.render_worktrees(out, full)?;
        self.render_stray_targets(out)?;

        for block in self.injected.iter().flatten() {
            // A tool with nothing to say prints no heading: a clone whose config
            // turns a tool off (the dashboard, where a console replaces it) shows
            // no line for it, rather than an empty one.
            if block.failed.is_none() && block.text.trim().is_empty() {
                continue;
            }
            writeln!(out)?;
            match &block.failed {
                // The failure goes on the heading rather than under it, so a
                // block with nothing in it does not read as a tool that had
                // nothing to say.
                Some(why) => writeln!(out, "{}: {why}", block.title)?,
                None => {
                    writeln!(out, "{}:", block.title)?;
                    // Indented here rather than by the tool, which does not
                    // know it is being embedded and prints the same either way
                    // when run by hand. A blank line stays blank; two spaces on
                    // it would be trailing whitespace in somebody's terminal.
                    for line in block.text.lines() {
                        if line.is_empty() {
                            writeln!(out)?;
                        } else {
                            writeln!(out, "  {line}")?;
                        }
                    }
                },
            }
        }
        Ok(())
    }

    fn render_agent(&self, out: &mut dyn Write, full: bool) -> std::io::Result<()> {
        use crate::cmd::agent::status::AgentState;

        // A repo with no mockspace is not short of anything, so it is listed
        // under `--full` as what it is and never in the summary.
        let show: Vec<&RepoAgentState> = self
            .agent
            .iter()
            .flatten()
            .filter(|a| {
                match a.state {
                    AgentState::Configured | AgentState::NotConfigured => full,
                    AgentState::Partial | AgentState::Missing => true,
                }
            })
            .collect();
        if show.is_empty() {
            return Ok(());
        }
        writeln!(out)?;
        writeln!(out, "agent surfaces:")?;
        let mut short = false;
        for a in show {
            if matches!(a.state, AgentState::Missing) {
                writeln!(out, "  {} not on disk", a.repo)?;
                continue;
            }
            if matches!(a.state, AgentState::NotConfigured) {
                writeln!(out, "  {} no mockspace", a.repo)?;
                continue;
            }
            let missing = missing_surfaces(a);
            if missing.is_empty() {
                writeln!(out, "  {} ok", a.repo)?;
            } else {
                short = true;
                writeln!(out, "  {} missing {}", a.repo, missing.join(", "))?;
            }
        }
        if short {
            writeln!(out, "  run `homma agent regen` to render what is missing")?;
        }
        Ok(())
    }

    fn render_configs(&self, out: &mut dyn Write, full: bool) -> std::io::Result<()> {
        let Some(configs) = &self.configs else {
            return Ok(());
        };
        if let Some(why) = &configs.unreadable {
            writeln!(out)?;
            writeln!(out, "shared configs: could not be read: {why}")?;
            return Ok(());
        }
        let show: Vec<_> = configs
            .repos
            .iter()
            .filter(|r| full || !r.is_quiet())
            .collect();
        if show.is_empty() {
            return Ok(());
        }
        writeln!(out)?;
        writeln!(out, "shared configs:")?;
        for r in show {
            if r.findings.is_empty() {
                writeln!(out, "  {} ok", r.repo)?;
                continue;
            }
            writeln!(out, "  {}", r.repo)?;
            for f in &r.findings {
                writeln!(out, "    {}", f.says)?;
            }
        }
        if configs.blocked {
            writeln!(
                out,
                "  run `homma repo config init` to place what is missing"
            )?;
        }
        Ok(())
    }

    fn render_stray_targets(&self, out: &mut dyn Write) -> std::io::Result<()> {
        let stray = self.stray_targets.as_deref().unwrap_or_default();
        if stray.is_empty() {
            return Ok(());
        }
        writeln!(out)?;
        writeln!(
            out,
            "build directories other than the workspace's one target/:"
        )?;
        for s in stray {
            writeln!(out, "  {}  {}", stray_targets::human(s.bytes), s.path)?;
        }
        Ok(())
    }

    fn render_worktrees(&self, out: &mut dyn Write, full: bool) -> std::io::Result<()> {
        let show: Vec<&WorktreeLine> = self
            .worktrees
            .iter()
            .flatten()
            .filter(|w| full || !w.is_quiet())
            .collect();
        if show.is_empty() {
            return Ok(());
        }
        writeln!(out)?;
        writeln!(out, "working trees:")?;
        for w in show {
            match (&w.unread, &w.branch) {
                (Some(e), _) => writeln!(out, "  {} not read: {e}", w.repo)?,
                (None, branch) => {
                    let on = branch.as_deref().unwrap_or("<detached>");
                    if w.clean {
                        writeln!(out, "  {} clean on {on}", w.repo)?;
                    } else {
                        writeln!(out, "  {} {} changes on {on}", w.repo, w.changes)?;
                    }
                },
            }
        }
        Ok(())
    }
}

/// Which agent surfaces an adopted repo does not have.
fn missing_surfaces(a: &RepoAgentState) -> Vec<String> {
    let s = &a.surfaces;
    let mut out = Vec::new();
    for (present, name) in [
        (s.mock_dir, format!("{}/", s.mock_dir_name)),
        (s.claude_dir, ".claude/".to_string()),
        (s.github_instructions, ".github/instructions/".to_string()),
        (s.git_hooks_path, "git-hooks".to_string()),
    ] {
        if !present {
            out.push(name);
        }
    }
    out
}

impl HumanRender for StatusReport {
    /// The summarised form, which is what every caller through `emit` wants.
    ///
    /// `run` bypasses this for the human path so `--full` and `--only` can
    /// reach the renderer; the trait has nowhere to carry a flag.
    fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
        self.render(out, &Selection::default(), false)
    }
}

#[cfg(test)]
#[path = "status_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "status_unread_tests.rs"]
mod unread_tests;
