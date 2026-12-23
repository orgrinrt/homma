//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma agent ...`: workspace-level mockspace agent-template orchestration.
//!
//! Each member repo renders its own `.claude/` + `.github/instructions/` +
//! `.github/skills/` with `cargo mock`, from the builtin rules mockspace
//! ships and whatever `agent/` templates it adds under its mock directory. A repo without a
//! `mockspace.toml` has not adopted mockspace and is not asked for any of it.
//! `homma agent` is the workspace-level orchestrator: it discovers per-repo
//! state (`status`) or drives the per-repo regen end-to-end (`regen`).
//!
//! The mockspace generator itself stays the source of truth for what each
//! repo's agent surface looks like; homma only sequences the invocation.

use std::io::Write;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, anyhow};
use homma_core::Config;
use serde::Serialize;

use crate::cli::OutputFormat;
use crate::cmd::{Outcome, util};
use crate::output::{HumanRender, emit};

pub mod status {
    use super::*;

    /// Per-repo agent-surface report.
    #[derive(Debug, Serialize)]
    pub struct AgentStatusReport {
        pub repos: Vec<RepoAgentState>,
    }

    /// Discovery result for one repo.
    #[derive(Debug, Serialize)]
    pub struct RepoAgentState {
        pub repo:       String,
        pub local_path: String,
        pub state:      AgentState,
        pub surfaces:   Surfaces,
    }

    /// Roll-up state.
    #[derive(Debug, Clone, Copy, Serialize)]
    #[serde(rename_all = "snake_case")]
    pub enum AgentState {
        /// The mock directory is there and rendered into both `.claude/` and
        /// `.github/instructions/`, and the git hooks are wired.
        Configured,
        /// Adopted, but some surfaces are missing. Worth running `homma agent
        /// regen`.
        Partial,
        /// No `mockspace.toml`. The repo has not adopted mockspace, whether or
        /// not it has a mock directory.
        NotConfigured,
        /// `local_path` does not exist on the filesystem.
        Missing,
    }

    /// Individual surface probes.
    #[derive(Debug, Serialize)]
    pub struct Surfaces {
        /// Whether the repo carries a `mockspace.toml`, which is what adopting
        /// mockspace means. A repo without one has not adopted it, and nothing
        /// else here is asked of it.
        pub mockspace_toml:      bool,
        /// The directory `mockspace.toml` declares as `mock_dir`, `mock` when
        /// it declares none.
        pub mock_dir_name:       String,
        /// Whether the directory named by `mock_dir_name` exists.
        pub mock_dir:            bool,
        /// Whether the toml carries a launcher pin at its top level. The commit
        /// gate counts it; the summary and the roll-up do not ask for it.
        pub launcher_pin:        bool,
        pub claude_dir:          bool,
        pub github_instructions: bool,
        /// Whether `core.hooksPath` is set, which is whether any per-repo git
        /// hook fires at all.
        ///
        /// A repo with every other surface present and this one absent has the
        /// hooks on disk and git never invokes them. Nothing about the tree
        /// looks different, so without this probe that repo reported as
        /// configured while every gate it carries was inert.
        pub git_hooks_path:      bool,
        /// Whether the hooks path is one of mockspace's surfaces, which the commit gate counts: one is
        /// set, and it is not git-shook's directory in a repo with neither the mock directory nor the
        /// launcher pin. Not asked of a repo that has not adopted mockspace.
        pub mockspace_hooks:     bool,
        /// Why the hooks path was not read, git's own words, where it was asked and git failed.
        #[serde(skip)]
        pub hooks_unread:        Option<String>,
    }

    pub fn run(cfg: &Config, repo: Option<&str>, format: OutputFormat) -> Result<()> {
        let report = AgentStatusReport {
            repos: collect(cfg, repo)?,
        };
        // An answer without the hooks would say that there are none.
        for r in &report.repos {
            if let Some(why) = &r.surfaces.hooks_unread {
                return Err(anyhow!(
                    "the hooks path of `{}` does not read: {why}",
                    r.repo
                ));
            }
        }
        emit(&report, format)?;
        Ok(())
    }

    /// The agent surfaces of every member, or one.
    ///
    /// Public because `homma status` covers this population too, and reading it
    /// twice from two probes is how the two answers start disagreeing.
    pub fn collect(cfg: &Config, repo: Option<&str>) -> Result<Vec<RepoAgentState>> {
        let mut out = Vec::new();
        for (name, repo_cfg) in &cfg.repos {
            if let Some(filter) = repo {
                if filter != name {
                    continue;
                }
            }
            let local = util::resolve_local_path(&cfg.workspace.path, &repo_cfg.local_path);
            out.push(probe(name, &local));
        }
        if out.is_empty() {
            if let Some(name) = repo {
                return Err(util::no_such_member(cfg, name));
            }
        }
        Ok(out)
    }

    pub(crate) fn probe(name: &str, local: &Path) -> RepoAgentState {
        let mock_dir_name = declared_mock_dir(local);
        let mockspace_toml = mockspace_toml_path(local).is_some();
        let mock_dir = local.join(&mock_dir_name).is_dir();
        let launcher_pin = has_launcher_pin(local);
        let (mockspace_hooks, hooks_unread) = if mockspace_toml {
            match counted_hooks(local, mock_dir || launcher_pin) {
                Ok(counted) => (counted, None),
                Err(why) => (false, Some(why.to_string())),
            }
        } else {
            (false, None)
        };
        let surfaces = Surfaces {
            mockspace_toml,
            mock_dir,
            mock_dir_name,
            launcher_pin,
            claude_dir: local.join(".claude").is_dir(),
            github_instructions: local.join(".github/instructions").is_dir(),
            git_hooks_path: homma_core::repo::hooks_are_wired(local),
            mockspace_hooks,
            hooks_unread,
        };
        let state = roll_up(local, &surfaces);
        RepoAgentState {
            repo: name.into(),
            local_path: local.display().to_string(),
            state,
            surfaces,
        }
    }

    /// Whether the hooks path of the repo at `local` is a surface of mockspace's. In a repo with
    /// another surface, as `adopted` says, any is: mockspace's hooks reach git through git-shook's
    /// dispatcher too. With neither, git-shook's directory is git-shook's alone.
    fn counted_hooks(
        local: &Path,
        adopted: bool,
    ) -> Result<bool, homma_core::hooks::install::HookError> {
        let Some(path) = homma_core::hooks::install::hooks_path(local)? else {
            return Ok(false);
        };
        Ok(adopted || homma_core::hooks::shook::hooks_dir(local)? != path)
    }

    /// Where a repo's `mockspace.toml` is: at the root, or under `mock/`,
    /// which is where inlets keeps it and where the commit gate
    /// looks as well. Only those two places are looked in: a toml under any
    /// other directory is missed, and the root one wins where both exist.
    pub(super) fn mockspace_toml_path(local: &Path) -> Option<std::path::PathBuf> {
        ["mockspace.toml", "mock/mockspace.toml"]
            .iter()
            .map(|p| local.join(p))
            .find(|p| p.is_file())
    }

    /// The directory a repo's `mockspace.toml` names as `mock_dir`, `mock`
    /// when the file or the key is absent. Only the default is a name worth
    /// hard-coding: shingle declares `linux`.
    fn declared_mock_dir(local: &Path) -> String {
        read_mockspace_toml(local)
            .and_then(|t| {
                t.get("mock_dir")
                    .and_then(|v| v.as_str().map(str::to_string))
            })
            .unwrap_or_else(|| "mock".to_string())
    }

    /// Whether the toml carries a launcher pin, a top-level `mockspace_version`,
    /// `mockspace_branch`, `mockspace_rev` or `mockspace_tag` with a string value,
    /// the only value the launcher reads. A toml that does
    /// not parse carries none, and a key under a table is not a pin.
    fn has_launcher_pin(local: &Path) -> bool {
        read_mockspace_toml(local).is_some_and(|t| {
            ["mockspace_version", "mockspace_branch", "mockspace_rev", "mockspace_tag"]
                .iter()
                .any(|k| t.get(*k).is_some_and(toml::Value::is_str))
        })
    }

    /// The repo's `mockspace.toml` parsed as a toml, `None` where there is no
    /// file or it does not parse.
    fn read_mockspace_toml(local: &Path) -> Option<toml::Table> {
        let text = std::fs::read_to_string(mockspace_toml_path(local)?).ok()?;
        text.parse::<toml::Table>().ok()
    }

    /// A repo without a `mockspace.toml` has not adopted mockspace, which
    /// several repos here decided on purpose, and mockspace's own tree has a
    /// mock directory and no toml, so it is not configured rather than partly
    /// so. The rendered surfaces, and the wiring that makes the hooks fire,
    /// are asked of an adopted repo only. `mock/agent/` is not one of them:
    /// the builtin rules ship inside mockspace, and that directory holds only
    /// what a repo adds itself. The `cargo mock` alias is not either, since
    /// the launcher answers `cargo mock` from where it is installed.
    fn roll_up(local: &Path, s: &Surfaces) -> AgentState {
        if !local.exists() {
            return AgentState::Missing;
        }
        if !s.mockspace_toml {
            return AgentState::NotConfigured;
        }
        let core = s.mock_dir && s.claude_dir && s.github_instructions && s.git_hooks_path;
        if core { AgentState::Configured } else { AgentState::Partial }
    }

    impl HumanRender for AgentStatusReport {
        fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
            for r in &self.repos {
                let label = state_str(r.state);
                writeln!(out, "{}  [{label}]", r.repo)?;
                writeln!(out, "  path: {}", r.local_path)?;
                writeln!(
                    out,
                    "  {}/={} .claude={} .github/instructions={} git-hooks={}",
                    r.surfaces.mock_dir_name,
                    yn(r.surfaces.mock_dir),
                    yn(r.surfaces.claude_dir),
                    yn(r.surfaces.github_instructions),
                    yn(r.surfaces.git_hooks_path),
                )?;
            }
            Ok(())
        }
    }

    fn state_str(s: AgentState) -> &'static str {
        match s {
            AgentState::Configured => "configured",
            AgentState::Partial => "partial",
            AgentState::NotConfigured => "no mockspace",
            AgentState::Missing => "missing",
        }
    }

    fn yn(b: bool) -> &'static str {
        if b { "yes" } else { "no" }
    }

    #[cfg(test)]
    mod tests;
}

pub mod regen {
    use super::*;
    use crate::cmd::aggregate;

    /// Roll-up regen report across all repos.
    #[derive(Debug, Serialize)]
    pub struct RegenReport {
        pub results:              Vec<RegenResult>,
        pub ok:                   bool,
        /// Configs that differ from the shared copy, across the whole run.
        /// **A warning, never a failure**: a difference may be deliberate.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pub diverged:             Vec<String>,
        /// Configs nothing could place, and why the stage could not run at all.
        /// These want somebody to act.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pub needs_a_human:        Vec<String>,
        /// Agent hooks no session opened at the root will run: a repository
        /// hook nothing registers or the host could not run, a declared row
        /// naming nothing it can run, and a hook whose wrapper would land on a
        /// file homma did not write. **Each fails the run.**
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pub hooks_not_carried:    Vec<String>,
        /// Each registration of the regen's own found in the tracked shared settings
        /// file by a run without `--sweep-shared`, which wrote nothing there: one line
        /// each, saying what takes it out. A warning, never a failure.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        pub shared_registrations: Vec<String>,
        /// The workspace's own rules, skills and personas, rendered by the
        /// command `agent_surfaces` under `[paths]` names.
        pub surfaces:             StageStatus,
    }

    /// Per-repo regen outcome covering both pipeline stages.
    #[derive(Debug, Serialize)]
    pub struct RegenResult {
        pub repo:             String,
        pub cargo_mock:       StageStatus,
        pub configs:          Vec<String>,
        pub aggregate:        StageStatus,
        pub aggregated_hooks: usize,
    }

    /// Per-stage status, carrying a one-line reason or message when
    /// skipped or failed.
    #[derive(Debug, Clone, Serialize)]
    #[serde(rename_all = "snake_case", tag = "status", content = "detail")]
    pub enum StageStatus {
        Success,
        Skipped(String),
        Failed(String),
    }

    impl StageStatus {
        fn is_failure(&self) -> bool {
            matches!(self, StageStatus::Failed(_))
        }
    }

    /// Options for the regen pipeline.
    #[derive(Debug, Clone, Copy, Default)]
    pub struct Opts {
        pub continue_on_error: bool,
        pub skip_cargo_mock:   bool,
        pub skip_configs:      bool,
        pub skip_aggregate:    bool,
        pub skip_surfaces:     bool,
        /// Sweep homma's registrations out of the tracked shared settings file.
        pub sweep_shared:      bool,
    }

    /// Full pipeline runner. Stage 1 runs `cargo mock` in each member
    /// repo; stage 2 compares and places the shared tool configs; stage 3
    /// aggregates per-repo rules and hooks into the workspace `.claude/`.
    /// After the per-repo loop it writes the workspace gate and the manifest's
    /// own rows.
    pub fn run_with(
        cfg: &Config,
        repo: Option<&str>,
        opts: Opts,
        format: OutputFormat,
    ) -> Result<Outcome> {
        let report = regen(cfg, repo, opts)?;
        let ok = report.ok;
        emit(&report, format)?;
        Ok(if ok { Outcome::Ok } else { Outcome::ReportedFailure })
    }

    /// The pipeline itself, returning what it found rather than printing it.
    ///
    /// Split out from [`run_with`] so a test can assert on the per-repo results
    /// instead of parsing them back out of stdout.
    pub fn regen(cfg: &Config, repo: Option<&str>, opts: Opts) -> Result<RegenReport> {
        // The registrations are written from the whole of `[agent]`; written without an
        // entry this engine does not know, they would drop what a newer engine registered.
        if let Some(why) = cfg.unread_refusal("agent") {
            anyhow::bail!("{why}");
        }
        if let Some(name) = repo {
            if cfg.repo(name).is_none() {
                return Err(util::no_such_member(cfg, name));
            }
        }
        // **Every stage, not two of them.** This guard was written when there
        // were two, and adding a third made it refuse a run that does real
        // work: comparing the shared configs is useful on its own, and is the
        // fast way to sweep a workspace without rebuilding anything.
        if opts.skip_cargo_mock && opts.skip_configs && opts.skip_aggregate && opts.skip_surfaces {
            return Err(anyhow!(
                "`--skip-cargo-mock`, `--skip-configs`, `--skip-aggregate` and \
                 `--skip-surfaces` together would do nothing"
            ));
        }
        // The aggregate writes back only the rows it is handed, so a layer that
        // could not be read would take its guards out of the clone and say
        // nothing. The hook verbs refuse the same way; `homma local` and
        // `hook doctor` still run, which is how the file is found and repaired.
        if !opts.skip_aggregate && !cfg.layer_errors.is_empty() {
            return Err(anyhow!(
                "{}\nthe agent hooks are incomplete without it, so nothing is regenerated",
                cfg.layer_errors.join("\n")
            ));
        }

        let workspace = &cfg.workspace.path;

        // **A `Root` over the workspace, so every write below is proven against
        // the filesystem rather than checked as a prefix.** A previous round
        // checked `<workspace>/.claude` as one string while every path under it
        // was built with `Path::join`, which resolves nothing; a symlink one
        // component down carried the writes into the operator's own `.claude`,
        // deleting files there and installing executables, at exit 0.
        //
        // **The deny list is derived from the registry**, and no entry in it is
        // an absolute. What is forbidden is writing into somebody else's
        // workspace, so each one is denied to every participant for the same
        // reason and permitted to its owner, because nobody is denied their own.
        // Every workspace is a clone of the same shape, so regenerating one's
        // own is the ordinary path.
        //
        // The previous round refused the operator's own workspace by accident
        // through `Denied::from_env` and broke `agent regen` on the ordinary
        // configuration.
        let ws_abs = homma_api::AbsPath::new(
            std::path::absolute(workspace).unwrap_or_else(|_| workspace.clone()),
        )
        .map_err(|e| anyhow!("{e}"))?;
        let denied = denied_for_aggregating(cfg, &ws_abs)?;

        // **Refused here as well as per write, and the reason is the message
        // rather than the safety.** The `Root` below is what actually stops the
        // write, and it stops it correctly: nothing is created. But it fails
        // once per repository, inside the results table, where each line is
        // truncated, so an operator pointing homma at their own home saw several
        // clipped sentences instead of one reason.
        //
        // A denied aggregation target is a fact about the whole run, so it is
        // reported once, before any of it.
        denied
            .check(&ws_abs.join(".claude"), "workspace")
            .map_err(|e| anyhow!("{e}"))?;

        let root = homma_api::Root::new(&ws_abs, denied)
            .with_context(|| format!("aggregating into {}", ws_abs))?;

        // **Git is asked of the local file before the regen writes anything**, and of each
        // wrapper before it is written: a path git does not ignore is refused, with the same line
        // every writer of these paths gives.
        if !opts.skip_aggregate {
            crate::cmd::ignored::require(ws_abs.as_path(), &[".claude/settings.local.json"])?;
        }
        // **The wrappers are written and the stale ones taken away after the last of them is
        // asked of git.** Each writer below keeps its steps in this hold, and the release asks of
        // every wrapper in one run before it does the first, so a refusal of a later wrapper
        // leaves the earlier ones unwritten and no stale one taken away.
        let hold = (!opts.skip_aggregate).then(crate::cmd::hold::Hold::enter);

        // **Read once, before the loop.** The canonical configs are one
        // directory and every repo is compared against the same bytes; reading
        // them per repo would let a mid-run edit give two repos different
        // answers in one pass.
        //
        // Their absence is not a failure of the run. A workspace may not have
        // the directory yet, and `agent regen`'s other two stages are useful
        // without it, so the stage reports that it could not run and the rest
        // proceeds.
        let (templates, templates_err) = if opts.skip_configs {
            (Vec::new(), None)
        } else {
            match homma_org::configs::templates(&ws_abs) {
                Ok(t) => (t, None),
                Err(e) => (Vec::new(), Some(e.to_string())),
            }
        };

        let mut settings_entries: Vec<aggregate::HookEntry> = Vec::new();
        // The `<repo>` side of every wrapper name this run writes again. A
        // registration of a wrapper under any other name, a repository this
        // run did not visit or failed on, keeps running while its file is
        // there.
        let mut rewritten: Vec<String> = Vec::new();
        let mut results = Vec::new();
        let mut had_failure = false;
        let mut needs_a_human: Vec<String> = Vec::new();
        let mut diverged: Vec<String> = Vec::new();
        let mut hooks_not_carried: Vec<String> = Vec::new();
        let mut shared_registrations: Vec<String> = Vec::new();

        for (name, repo_cfg) in &cfg.repos {
            if let Some(filter) = repo {
                if filter != name {
                    continue;
                }
            }
            let local = util::resolve_local_path(workspace, &repo_cfg.local_path);

            // A member that is not on disk is not a case any more: membership
            // is detected by walking the tree, so a directory that is not
            // there is not a member and never reaches here. The branch that
            // reported it as skipped went with the manifest that produced it.
            // Kept as a guard rather than as a report, because a clone deleted
            // between the detection and this loop is possible and a missing
            // directory must not read as a failed regeneration.
            if !local.exists() {
                continue;
            }

            // Stage 1: cargo mock.
            let cargo_mock = if opts.skip_cargo_mock {
                StageStatus::Skipped("--skip-cargo-mock".into())
            } else if status::mockspace_toml_path(&local).is_none() {
                // Adoption is the toml: mockspace's own tree has a mock
                // directory and no toml, and `cargo mock` answers "no
                // mockspace.toml found" there.
                StageStatus::Skipped("no mockspace.toml".into())
            } else {
                match invoke_cargo_mock(&local) {
                    Ok(()) => StageStatus::Success,
                    Err(e) => StageStatus::Failed(truncate(format!("{e:#}"), 256)),
                }
            };

            if cargo_mock.is_failure() {
                had_failure = true;
                results.push(RegenResult {
                    repo: name.clone(),
                    cargo_mock,
                    configs: Vec::new(),
                    aggregate: StageStatus::Skipped("cargo mock failed".into()),
                    aggregated_hooks: 0,
                });
                if !opts.continue_on_error {
                    break;
                }
                continue;
            }

            // Stage 2: the shared tool configs. A missing one whose home is
            // known is placed; one that differs is reported and left, because a
            // difference may be deliberate and nothing on disk says.
            let mut config_findings: Vec<String> = Vec::new();
            if !opts.skip_configs && !templates.is_empty() {
                match homma_api::AbsPath::new(
                    std::path::absolute(&local).unwrap_or_else(|_| local.clone()),
                )
                .map_err(|e| e.to_string())
                .and_then(|abs| root.contain(&abs).map_err(|e| e.to_string()))
                {
                    Ok(contained) => {
                        for f in homma_org::configs::ensure(&root, &contained, &templates) {
                            if f.needs_a_human() {
                                needs_a_human.push(format!("{name}: {f}"));
                            } else if matches!(f, homma_org::configs::ConfigFinding::Differs(_)) {
                                diverged.push(format!("{name}: {f}"));
                            }
                            config_findings.push(f.to_string());
                        }
                    },
                    // A repo the workspace root cannot contain is not one this
                    // stage may write into, and that is the containment
                    // mechanism working rather than a fault to report loudly.
                    Err(e) => config_findings.push(format!("not compared: {e}")),
                }
            }

            // Stage 3: aggregate. Only attempt if the repo has a
            // rendered .claude/ to read from.
            let claude_present = local.join(".claude").is_dir();
            let (aggregated_hooks, aggregate_stage, stage_failed) = if opts.skip_aggregate {
                (0, StageStatus::Skipped("--skip-aggregate".into()), false)
            } else if !claude_present {
                (
                    0,
                    StageStatus::Skipped("no .claude/ to aggregate".into()),
                    false,
                )
            } else {
                match aggregate::aggregate_repo(
                    &root,
                    cfg.start.project_variable(),
                    name,
                    &local,
                    &mut settings_entries,
                ) {
                    Ok(a) => {
                        rewritten.push(name.clone());
                        // Failed, and still not a reason to stop: the hooks
                        // that could be carried were, and stopping would leave
                        // the next repository's uncarried as well.
                        let stage = if a.problems.is_empty() {
                            StageStatus::Success
                        } else {
                            had_failure = true;
                            StageStatus::Failed(format!(
                                "{} hook(s) not carried, listed below",
                                a.problems.len()
                            ))
                        };
                        hooks_not_carried.extend(a.problems);
                        (a.hooks, stage, false)
                    },
                    Err(e) => {
                        had_failure = true;
                        (
                            0,
                            StageStatus::Failed(truncate(format!("{e:#}"), 256)),
                            true,
                        )
                    },
                }
            };

            results.push(RegenResult {
                repo: name.clone(),
                cargo_mock,
                configs: config_findings,
                aggregate: aggregate_stage,
                aggregated_hooks,
            });
            if stage_failed && !opts.continue_on_error {
                break;
            }
        }

        // After the loop: write the workspace-level mockspace gate hook and the
        // manifest's own rows.
        if !opts.skip_aggregate {
            // The manifest's own `local_path`, workspace-relative, rather than
            // the absolute form this run resolved. An absolute path in the
            // gate script names where the clone sat when it generated, and
            // stops matching the moment the clone is moved or renamed.
            let repo_paths: Vec<(String, String)> = cfg
                .repos
                .iter()
                .map(|(name, rc)| (name.clone(), rc.local_path.to_string_lossy().to_string()))
                .collect();
            match crate::cmd::gates::install_workspace_gate(
                &root,
                cfg.start.project_variable(),
                &repo_paths,
            ) {
                Ok(e) => {
                    settings_entries.push(e);
                    rewritten.push(side_of(crate::cmd::gates::GATE_SCRIPT_NAME));
                },
                Err(e) => {
                    had_failure = true;
                    results.push(RegenResult {
                        repo:             "(workspace gate)".into(),
                        cargo_mock:       StageStatus::Skipped("not a repo".into()),
                        configs:          Vec::new(),
                        aggregate:        StageStatus::Failed(truncate(format!("{e:#}"), 256)),
                        aggregated_hooks: 0,
                    });
                },
            }

            // The manifest's own rows, under the same mark as everything above,
            // so they are kept and removed by the same rule. Installed on every
            // run, a one-repository run included.
            //
            // A failure here leaves the settings as they were: the rows were not
            // read whole, so writing the registrations would take theirs away
            // with nothing to put back.
            let declared_ok = match crate::cmd::declared::install_declared(
                &root,
                cfg.start.project_variable(),
                &cfg.agent,
                &repo_paths,
                &cfg.scope,
            ) {
                Ok(d) => {
                    if !d.problems.is_empty() {
                        had_failure = true;
                    }
                    hooks_not_carried.extend(d.problems);
                    settings_entries.extend(d.entries);
                    rewritten.push(side_of(crate::cmd::declared::DECLARED_PREFIX));
                    rewritten.push(side_of(crate::cmd::nudge::NUDGES_PREFIX));
                    true
                },
                Err(e) => {
                    had_failure = true;
                    results.push(RegenResult {
                        repo:             "(declared hooks)".into(),
                        cargo_mock:       StageStatus::Skipped("not a repo".into()),
                        configs:          Vec::new(),
                        aggregate:        StageStatus::Failed(truncate(format!("{e:#}"), 256)),
                        aggregated_hooks: 0,
                    });
                    false
                },
            };

            if let Some(hold) = hold {
                hold.release(&root)?;
            }

            // The registrations go to the clone's local settings through the
            // place writer, its one writer, which leaves the surface keys
            // `homma surface` wrote there and the record of the file as they
            // are, and homma's are swept out of the shared file by a run of the
            // same writer. Written whether or not a seat is bound. What is
            // registered is read from the wrappers this run wrote, each
            // carrying the ways it is registered, and from nothing handed in.
            let registered = if declared_ok {
                crate::cmd::surface::register(cfg, rewritten, opts.sweep_shared)
            } else {
                Ok(Vec::new())
            };
            match registered {
                Ok(named) => shared_registrations = named,
                Err(e) => {
                    had_failure = true;
                    results.push(RegenResult {
                        repo:             "(registrations)".into(),
                        cargo_mock:       StageStatus::Skipped("not a repo".into()),
                        configs:          Vec::new(),
                        aggregate:        StageStatus::Failed(truncate(format!("{e:#}"), 256)),
                        aggregated_hooks: 0,
                    });
                },
            }
        }

        if let Some(e) = templates_err {
            needs_a_human.push(format!("(configs): {e}"));
        }

        // Last, after the aggregate: the workspace's own rules, skills and
        // personas, through the command the workspace stages them with. A
        // render the members' failures did not touch still runs, since the
        // surfaces are the workspace's and not any member's.
        let surfaces = surfaces_stage(cfg, opts)?;
        if surfaces.is_failure() {
            had_failure = true;
        }

        // **A divergence does not fail the run and a missing config does not
        // either.** Both are reported, and the exit status stays about whether
        // a stage failed to do its work. A tool that refuses to finish over a
        // workspace whose configs are merely unusual is a tool somebody starts
        // passing `--skip-configs` to, which loses the check entirely.
        let ok = !had_failure;
        Ok(RegenReport {
            results,
            ok,
            diverged,
            needs_a_human,
            hooks_not_carried,
            shared_registrations,
            surfaces,
        })
    }

    /// The `<repo>` side of a wrapper name or of a prefix of one, the part
    /// before its first `--`.
    fn side_of(name: &str) -> String {
        name.split_once("--")
            .map_or(name, |(side, _)| side)
            .to_string()
    }

    /// The surfaces stage: skipped under `--skip-surfaces` or where
    /// `agent_surfaces` is unset, otherwise `<command> regen` from the
    /// workspace root. A key naming nothing on disk is a failure rather than a
    /// skip, since the workspace said where its renderer is and it is not there.
    fn surfaces_stage(cfg: &Config, opts: Opts) -> Result<StageStatus> {
        if opts.skip_surfaces {
            return Ok(StageStatus::Skipped("--skip-surfaces".into()));
        }
        let Some(rel) = crate::cmd::identity::paths_of(cfg)?.agent_surfaces else {
            return Ok(StageStatus::Skipped(
                "no `agent_surfaces` under `[paths]`".into(),
            ));
        };
        // Absolute, since a relative program path beside `current_dir` is
        // resolved differently by different platforms.
        let workspace =
            std::path::absolute(&cfg.workspace.path).unwrap_or_else(|_| cfg.workspace.path.clone());
        let at = workspace.join(rel.as_path());
        if !at.is_file() {
            return Ok(StageStatus::Failed(format!(
                "`agent_surfaces` names {}, which is not there",
                at.display()
            )));
        }
        let mut cmd = Command::new(&at);
        cmd.arg("regen").current_dir(&workspace);
        Ok(match run_quiet(cmd, "`agent_surfaces regen`") {
            Ok(()) => StageStatus::Success,
            Err(e) => StageStatus::Failed(truncate(format!("{e:#}"), 256)),
        })
    }

    /// Run `cargo mock` from the repo root. Errors carry the exit status +
    /// scrubbed stderr summary.
    fn invoke_cargo_mock(dir: &Path) -> Result<()> {
        invoke_cargo_mock_with("cargo", dir)
    }

    /// The command line regen runs: `--generate-only` renders the agent
    /// files and skips the whole-workspace `cargo check` and the lints.
    fn cargo_mock_command(program: &str, dir: &Path) -> Command {
        let mut cmd = Command::new(program);
        cmd.arg("mock").arg("--generate-only").current_dir(dir);
        cmd
    }

    fn invoke_cargo_mock_with(program: &str, dir: &Path) -> Result<()> {
        run_quiet(cargo_mock_command(program, dir), "`cargo mock`")
    }

    /// Run a stage's command with its output captured: nothing on success, and
    /// the exit status with the last line of stderr on failure.
    fn run_quiet(mut cmd: Command, what: &str) -> Result<()> {
        let dir = cmd
            .get_current_dir()
            .map(|d| d.display().to_string())
            .unwrap_or_else(|| ".".into());
        let output = cmd
            .output()
            .with_context(|| format!("invoking {what} in {dir}"))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow!(
                "{what} exited {}: {}",
                output.status,
                last_meaningful_line(&stderr).unwrap_or("(no stderr)"),
            ));
        }
        Ok(())
    }

    /// Pick the last non-empty trimmed line from a chunk of output. Used for
    /// summary messages, not full diagnostics; full output stays in stderr
    /// of the parent process if a user runs with `-vv`.
    fn last_meaningful_line(s: &str) -> Option<&str> {
        s.lines().rev().map(str::trim).find(|l| !l.is_empty())
    }

    fn truncate(mut s: String, max: usize) -> String {
        if s.len() <= max {
            return s;
        }
        let mut cut = max;
        while !s.is_char_boundary(cut) && cut > 0 {
            cut -= 1;
        }
        s.truncate(cut);
        s.push_str("...");
        s
    }

    impl HumanRender for RegenReport {
        fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
            writeln!(out, "regen: {}", if self.ok { "ok" } else { "FAIL" })?;
            for r in &self.results {
                let mock_tag = stage_tag(&r.cargo_mock);
                let agg_tag = stage_tag(&r.aggregate);
                writeln!(
                    out,
                    "  {}: cargo_mock={} aggregate={} (hooks={})",
                    r.repo, mock_tag, agg_tag, r.aggregated_hooks,
                )?;
                if let StageStatus::Failed(m) = &r.cargo_mock {
                    writeln!(out, "    cargo_mock: {m}")?;
                }
                if let StageStatus::Failed(m) = &r.aggregate {
                    writeln!(out, "    aggregate: {m}")?;
                }
                for c in &r.configs {
                    writeln!(out, "    configs: {c}")?;
                }
            }
            match &self.surfaces {
                StageStatus::Success => writeln!(out, "  (workspace surfaces): ok")?,
                StageStatus::Skipped(why) => writeln!(out, "  (workspace surfaces): skip ({why})")?,
                StageStatus::Failed(m) => {
                    writeln!(out, "  (workspace surfaces): fail\n    surfaces: {m}")?
                },
            }
            // Repeated below the table, because a per-repo line scrolls past
            // and the whole point of the stage is the handful of lines an
            // operator has to do something about.
            if !self.diverged.is_empty() {
                writeln!(
                    out,
                    "\nconfigs that differ from the shared copy (left as they are):"
                )?;
                for d in &self.diverged {
                    writeln!(out, "  {d}")?;
                }
            }
            if !self.needs_a_human.is_empty() {
                writeln!(out, "\nconfigs somebody has to place:")?;
                for d in &self.needs_a_human {
                    writeln!(out, "  {d}")?;
                }
            }
            if !self.hooks_not_carried.is_empty() {
                writeln!(out, "\nagent hooks not carried:")?;
                for d in &self.hooks_not_carried {
                    writeln!(out, "  {d}")?;
                }
            }
            if !self.shared_registrations.is_empty() {
                writeln!(out)?;
                for d in &self.shared_registrations {
                    writeln!(out, "{d}")?;
                }
            }
            Ok(())
        }
    }

    fn stage_tag(s: &StageStatus) -> &'static str {
        match s {
            StageStatus::Success => "ok",
            StageStatus::Skipped(_) => "skip",
            StageStatus::Failed(_) => "fail",
        }
    }

    #[cfg(test)]
    mod tests;
}

/// The places this pass may not aggregate into.
///
/// A home's own `.claude`, which is never a workspace, plus **every
/// participant's workspace except the one being written into**, which is the
/// actor's by definition. That last exclusion is what keeps the list correct
/// rather than paralysing: a workspace is one participant's, denied to every
/// other and permitted to its owner.
///
/// The registry is optional in this configuration, and its absence means the
/// list is the home-derived pair alone. That is a real state rather than a gap:
/// a workspace with no participants has no participant workspaces to protect.
pub(crate) fn denied_for_aggregating(
    cfg: &Config,
    workspace: &homma_api::AbsPath,
) -> Result<homma_api::Denied> {
    // The manifest's own `deny` may name the workspace being aggregated into,
    // which is a thing an operator can reasonably write and which would then
    // refuse the aggregation it was asked for. So the permission the registry
    // loop below performs has to cover that list too, and it does because
    // `permitting` runs after everything is folded in rather than before.
    //
    // The workspace root is passed as the base and decides nothing. A config
    // read from a file has had its relative entries anchored to the manifest's
    // own directory already, which is the anchor `denying` documents, so nothing
    // relative is left for a base to disagree about. The two coincide in the
    // ordinary layout and part the moment `workspace.path` points elsewhere,
    // which is a manifest the parser accepts.
    let mut denied = homma_api::Denied::from_env()?
        .denying(
            &cfg.deny,
            workspace,
            homma_api::Denied::home().ok().as_ref(),
        )
        .permitting(workspace);
    let Some(org) = cfg.org.as_ref() else {
        return Ok(denied);
    };
    let Ok(ws) = org
        .clone()
        .try_into::<std::collections::BTreeMap<String, homma_api::Identity>>()
    else {
        return Ok(denied);
    };
    for id in ws.values() {
        let Some(w) = id.workspace.as_ref() else {
            continue;
        };
        let theirs = homma_api::AbsPath::resolve(workspace, w);
        if theirs == *workspace {
            continue;
        }
        denied = denied.and(theirs, "it is another participant's workspace");
    }
    Ok(denied)
}
