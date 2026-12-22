//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! `homma release`: the gate, its record and status, and the release. The
//! logic lives in `homma_core::release`; this wires it to the manifest, the
//! store, the forge client and the terminal.

use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow};
use homma_api::{GateRun, Target};
use homma_core::forge::token;
use homma_core::release::built_build::RealBuild;
use homma_core::release::gate::{Real, Runner};
use homma_core::release::plan::Aim;
use homma_core::release::registry::Registry;
use homma_core::release::run::Setup;
use homma_core::release::writes::{ByClient, ByRoute, ReleaseForge};
use homma_core::release::{badges, built, check, plan, publish, resume, run};
use homma_core::{Config, Forge, ForgeConfig, ForgeKind, RepoConfig};
use homma_store::Store;
use serde::Serialize;

use crate::cli::{Cli, ReleaseOp};
use crate::cmd::util::{branches_for, resolve_repo};
use crate::cmd::{Outcome, config_path, load_config, load_config_whole};
use crate::output::{HumanRender, emit};

mod attach;
mod auth;
mod commands;
mod estate;
mod gating;
mod order;
mod sweep;
mod table;
mod versions;
use commands::{forge_route_of, history_refusal, history_scan_of};
use gating::gate_cmd;
use order::{release_order, sibling_dependency};

pub mod clock;
pub mod record;

/// What every subcommand prints: lines for a person, and the same lines with
/// a verdict for a pipe. Shared with the hook verbs, which report the same way.
#[derive(Debug, Serialize)]
pub(crate) struct Report {
    pub(crate) ok:    bool,
    pub(crate) lines: Vec<String>,
}

impl HumanRender for Report {
    fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
        write!(out, "{}", self.lines.join("\n"))
    }
}

pub(crate) fn finish(cli: &Cli, report: Report) -> Result<Outcome> {
    let ok = report.ok;
    emit(&report, cli.output)?;
    Ok(if ok { Outcome::Ok } else { Outcome::ReportedFailure })
}

/// The store the records go to: `.data/homma/` beside the manifest.
fn store(cli: &Cli) -> Store {
    let beside = config_path(cli);
    let dir = beside
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".data")
        .join("homma");
    Store::open(dir)
}

/// The branches, refusing where the working branch is on origin and not
/// here: the plan reads it and the run commits on it, so a clone that has
/// not checked it out is told to, rather than quietly released off `main`.
fn branches_checked<'a>(cfg: &'a Config, root: &Path) -> Result<(&'a str, &'a str)> {
    let (trunk, release) = branches_for(cfg, root);
    if trunk != release && homma_core::release::git::sha(root, trunk).is_err() {
        return Err(anyhow!(
            "`{trunk}` is on origin and not checked out here; run `git switch {trunk}` in the \
             clone first"
        ));
    }
    Ok((trunk, release))
}

/// One line saying which branches a release of `root` carries.
fn branches_line(cfg: &Config, root: &Path) -> String {
    let (trunk, release) = branches_for(cfg, root);
    if trunk == release {
        format!("`{release}` alone, no working branch here or on origin")
    } else {
        format!("`{trunk}` onto `{release}`")
    }
}

fn forge_for<'c>(
    cfg: &'c Config,
    repo: &RepoConfig,
) -> Result<(Box<dyn Forge>, String, &'c ForgeConfig)> {
    let name = repo
        .forge
        .as_deref()
        .ok_or_else(|| anyhow!("the repository's origin names no configured forge"))?;
    let owner = repo
        .owner
        .clone()
        .ok_or_else(|| anyhow!("the repository's origin names no owner"))?;
    let profile = crate::cmd::forge::resolve_forge(cfg, name)?;
    let forge = crate::cmd::forge::client_from_config(profile);
    Ok((forge, owner, profile))
}

/// The route a repo's release writes go through, where they go through one:
/// the workspace's `forge_route` for a repo on GitHub, the one forge it
/// reaches, and none for a repo on any other forge, whose tag git makes and
/// whose release its client does.
fn route_for(kind: ForgeKind, route: Option<&Path>) -> Option<&Path> {
    match kind {
        ForgeKind::Github => route,
        ForgeKind::Forgejo => None,
    }
}

/// The forge writes of a repo's release, by the way [`route_for`] picks.
fn release_forge<'a>(
    kind: ForgeKind,
    route: Option<&'a Path>,
    runner: &'a dyn Runner,
    client: ByClient<'a>,
) -> Box<dyn ReleaseForge + 'a> {
    match route_for(kind, route) {
        Some(route) => {
            Box::new(ByRoute {
                route,
                runner,
            })
        },
        None => Box::new(client),
    }
}

fn token_source(cfg: &Config) -> impl Fn(Registry) -> std::result::Result<String, String> + '_ {
    move |r: Registry| {
        let reg = cfg
            .registry(r.key())
            .ok_or_else(|| format!("no [registries.{}] in homma.toml", r.key()))?;
        token::resolve_registry(reg).ok_or_else(|| {
            format!(
                "neither the variable nor the command in [registries.{}] gave a token",
                r.key()
            )
        })
    }
}

/// The config a release verb works from.
///
/// Every clone under the workspace root is a member for a verb that acts on one repository, named or the
/// working directory's, since which repositories a clone is for says nothing about which can be released from
/// it. The sweep, `run` with no repository, keeps the scope: a container attaches clones it only reads, and a
/// sweep over every clone would try to release those.
fn config_for(cli: &Cli, op: &ReleaseOp) -> Result<Config> {
    match op {
        ReleaseOp::Run {
            repo: None,
            ..
        } => load_config(cli),
        _ => load_config_whole(cli),
    }
}

#[cfg(test)]
mod config_tests;

#[cfg(test)]
mod route_tests;

#[cfg(test)]
mod commands_tests;

/// The `homma release` entry: loads the workspace and dispatches one
/// subcommand, so every path below it starts from the same manifest.
pub fn run(cli: &Cli, op: &ReleaseOp) -> Result<Outcome> {
    let cfg = config_for(cli, op)?;
    match op {
        ReleaseOp::Check {
            repo,
        } => check_cmd(cli, &cfg, repo.as_deref()),
        ReleaseOp::Gate {
            repo,
            sha,
            hook,
            post,
            wait,
            git_args: _,
        } => {
            // under the hook the first positional is git's remote name, not
            // a repo; the repo is the one the working directory is in
            let repo = if *hook { None } else { repo.as_deref() };
            gate_cmd(
                cli,
                &cfg,
                repo,
                sha.as_deref(),
                *hook,
                post.as_deref(),
                *wait,
            )
        },
        ReleaseOp::Plan {
            repo,
            target,
        } => plan_cmd(cli, &cfg, repo.as_deref(), aimed(repo.as_deref(), target)?),
        ReleaseOp::Run {
            repo,
            target,
            dry_run,
            no_attach,
        } => {
            run_cmd(
                cli,
                &cfg,
                repo.as_deref(),
                aimed(repo.as_deref(), target)?,
                *dry_run,
                *no_attach,
            )
        },
        ReleaseOp::Badges {
            repo,
        } => badges_cmd(cli, &cfg, repo),
        ReleaseOp::Auth {
            op,
            no_browser,
        } => auth::run(cli, &cfg, op.as_ref(), *no_browser),
        ReleaseOp::Versions {
            op,
            repo,
            all,
            manifest,
        } => {
            versions::run(
                cli,
                &cfg,
                op.as_ref(),
                repo.as_deref(),
                *all,
                manifest.as_deref(),
            )
        },
        ReleaseOp::Estate {
            op,
            json,
        } => estate::run(cli, &cfg, op.as_ref(), json.as_deref()),
    }
}

fn published_for(cfg: &Config, root: &Path) -> Result<check::Published> {
    let kind = homma_core::release::kind::detect(root, &cfg.markers)?;
    let packages = check::packages(root, kind);
    Ok(check::fetch_published(&packages)?)
}

fn check_cmd(cli: &Cli, cfg: &Config, repo: Option<&str>) -> Result<Outcome> {
    let (name, _, root) = resolve_repo(cfg, repo)?;
    let root = &root;
    let table = table::declared(cfg.release.as_ref())?;
    let published = published_for(cfg, root)?;
    let findings = check::check(&check::Inputs {
        root,
        repo: name,
        remote: "origin",
        trunk: branches_checked(cfg, root)?.0,
        release: branches_checked(cfg, root)?.1,
        target: None,
        published: &published,
        markers: &cfg.markers,
        texts: &table.commit_texts,
    })?;
    let lines: Vec<String> = if findings.is_empty() {
        vec!["nothing to report".into()]
    } else {
        findings
            .iter()
            .map(|f| {
                format!(
                    "{:<5} {:<22} {}",
                    format!("{:?}", f.severity).to_ascii_lowercase(),
                    f.id,
                    f.message
                )
            })
            .collect()
    };
    finish(cli, Report {
        ok: !check::blocked(&findings),
        lines,
    })
}

/// What the command line asks to release: the level or version it named, or
/// with neither, for one repo, its members on lines of their own alone. A run
/// over every repo names a level.
fn aimed(repo: Option<&str>, t: &crate::cli::TargetArgs) -> Result<Aim> {
    match (t.target(), repo) {
        (Some(target), _) => Ok(Aim::Repo(target)),
        (None, Some(_)) => Ok(Aim::OwnLines),
        (None, None) => Err(anyhow!("name a `--level` or a `--version`")),
    }
}

fn plan_cmd(cli: &Cli, cfg: &Config, repo: Option<&str>, aim: Aim) -> Result<Outcome> {
    let (name, _, root) = resolve_repo(cfg, repo)?;
    let p = plan::plan_within(
        &root,
        name,
        &cfg.markers,
        branches_checked(cfg, &root)?.0,
        aim,
        &clock::today(),
        table::declared(cfg.release.as_ref())?.body_max_bytes,
    )?;
    finish(cli, Report {
        ok:    true,
        lines: vec![branches_line(cfg, &root), p.to_string()],
    })
}

fn run_cmd(
    cli: &Cli,
    cfg: &Config,
    repo: Option<&str>,
    aim: Aim,
    dry_run: bool,
    no_attach: bool,
) -> Result<Outcome> {
    // a version named outright is one repo's next version, never every repo's
    if repo.is_none() && matches!(aim, Aim::Repo(Target::Version(_))) {
        return Err(anyhow!(
            "`--version` names one repository's next version; name the repository, or \
             sweep with `--level`"
        ));
    }
    let store = store(cli);
    let table = table::declared(cfg.release.as_ref())?;
    let forge_route = forge_route_of(&config_path(cli))?;
    let history_scan = history_scan_of(&config_path(cli))?;
    let names: Vec<String> = match repo {
        Some(n) => vec![n.to_string()],
        None => release_order(cfg),
    };
    let mut lines = Vec::new();
    // a workspace-wide run first decides which repos it will release: a repo
    // the sweep passes over is named, with why, since a silent skip is how
    // three stack repos went unreleased without a word
    let names: Vec<String> = if repo.is_none() {
        let mut active = Vec::new();
        for name in &names {
            let (_, _, root) = resolve_repo(cfg, Some(name))?;
            let (trunk, _) = branches_checked(cfg, &root)?;
            let p = plan::plan(
                &root,
                name,
                &cfg.markers,
                trunk,
                aim.clone(),
                &clock::today(),
            );
            match sweep::verdict(name, p)? {
                sweep::Verdict::Take => active.push(name.clone()),
                sweep::Verdict::PassOver(line) => lines.push(line),
            }
        }
        // the sweep goes in name order, and a dependent released ahead of
        // what it depends on has its tag and forge release pushed before the
        // publish fails, so an edge between two repos it would release
        // refuses the run; an edge to a repo it passes over is no edge, and
        // a repo whose own member crate carries its name is not its own edge
        for name in &active {
            let (_, _, root) = resolve_repo(cfg, Some(name))?;
            let others: Vec<String> = active.iter().filter(|n| *n != name).cloned().collect();
            if let Some(dep) = sibling_dependency(&root, &others) {
                return Err(anyhow!(
                    "`{name}` depends on `{dep}`, and a workspace-wide release goes in name order; \
                     release `{dep}` first, then `{name}`, each by name"
                ));
            }
        }
        active
    } else {
        names
    };
    let mut ok = true;
    for name in &names {
        let (name, r, root) = resolve_repo(cfg, Some(name))?;
        let root = &root;
        // the history is read before anything moves or any registry is asked,
        // and a dry run reads it too: a plan of a release that cannot be made
        // says nothing
        if let Some(why) = history_scan
            .as_deref()
            .and_then(|scan| history_refusal(scan, root))
        {
            ok = false;
            lines.push(format!("{name}: {why}"));
            break;
        }
        let (trunk, release_line) = branches_checked(cfg, root)?;
        let (client, owner, profile) = forge_for(cfg, r)?;
        let kind = profile.kind;
        let published = published_for(cfg, root)?;
        // where a built file is kept; a repository declaring none needs none
        let cache = match crate::cmd::tools::cache::root() {
            Ok(cache) => cache,
            Err(why) if built::declared(root).is_ok_and(|d| !d.is_empty()) => {
                return Err(anyhow!(
                    "a built file is kept in homma's cache directory: {why}"
                ));
            },
            Err(_) => PathBuf::new(),
        };
        let forge = release_forge(kind, forge_route.as_deref(), &Real, ByClient {
            forge: client.as_ref(),
            owner: &owner,
            name,
            remote: "origin",
        });
        let setup = Setup {
            runner: &Real,
            forge: forge.as_ref(),
            repo: name,
            remote: "origin",
            trunk,
            release: release_line,
            date: &clock::today(),
            token: &token_source(cfg),
            served: &publish::registry_serves,
            published: &published,
            markers: &cfg.markers,
            texts: &table.commit_texts,
            builder: &RealBuild,
            cache: &cache,
            attach: attach::attaches(table.attach, no_attach),
            body_max: table.body_max_bytes,
            profile,
            owner: &owner,
        };
        // the one version a run may name that is not above the last tag is that tag's own, and
        // that run finishes the release the tag began
        if let Aim::Repo(Target::Version(version)) = &aim {
            match resume::tag_of(root, "origin", version) {
                Ok(None) => {},
                Ok(Some(_)) => {
                    let gates = run::ByLookup(|sha: &str| {
                        record::newest_for(&store, name, sha)
                            .map_err(|e| run::ReleaseError::from(std::io::Error::other(e)))
                    });
                    match resume::finish(&setup, root, version, gates, dry_run) {
                        Ok(resume::Finish::Done(done)) => {
                            lines.extend(attach::finished_lines(&done))
                        },
                        Ok(resume::Finish::Planned(p)) => {
                            lines.push(format!("{name}: {}\n{p}", branches_line(cfg, root)))
                        },
                        Err(e) => {
                            ok = false;
                            lines.push(format!("{name}: {e}"));
                            break;
                        },
                    }
                    continue;
                },
                Err(e) => {
                    ok = false;
                    lines.push(format!("{name}: {e}"));
                    break;
                },
            }
        }
        match run::release(
            &setup,
            root,
            aim.clone(),
            run::ByLookup(|sha: &str| {
                record::newest_for(&store, name, sha)
                    .map_err(|e| run::ReleaseError::from(std::io::Error::other(e)))
            }),
            dry_run,
        ) {
            Ok(Ok(done)) => {
                lines.push(format!(
                    "{name}: released {} as {} at {}",
                    done.plan.name(),
                    done.plan
                        .tags()
                        .iter()
                        .map(|t| format!("`{t}`"))
                        .collect::<Vec<_>>()
                        .join(", "),
                    &done.tag_sha[.. 7]
                ));
                lines.extend(attach::lines(&done, table.attach, no_attach));
            },
            Ok(Err(p)) => lines.push(format!("{name}: {}\n{p}", branches_line(cfg, root))),
            Err(e) => {
                ok = false;
                lines.push(format!("{name}: {e}"));
                break;
            },
        }
    }
    if lines.is_empty() {
        lines.push("nothing unreleased".into());
    }
    finish(cli, Report {
        ok,
        lines,
    })
}

fn badges_cmd(cli: &Cli, cfg: &Config, repo: &str) -> Result<Outcome> {
    let (name, _, root) = resolve_repo(cfg, Some(repo))?;
    let root = &root;
    let store = store(cli);
    // the newest record, whichever commit it measured: runs are recorded
    // for the checked-out head, which is the trunk, and the release line's
    // tip is a merge commit no gate ever ran on
    let run: GateRun = record::newest(&store, name)?.ok_or_else(|| {
        anyhow!("no gate run recorded for `{name}`; push it through the hook or run `homma release gate`")
    })?;
    let kind = homma_core::release::kind::detect(root, &cfg.markers)?;
    let layout = homma_core::release::workspace::layout(root, kind, name)?;
    let v = plan::working_version(root, kind, &layout)?;
    let files = badges::files(&run, &v);
    let sha = badges::write(root, &files)?;
    homma_core::release::git::push(
        root,
        "origin",
        &format!("refs/heads/{}", badges::BRANCH),
        true,
    )?;
    finish(cli, Report {
        ok:    true,
        lines: vec![format!(
            "wrote {} file(s) to `{}` at {}, from the run on {}",
            files.len(),
            badges::BRANCH,
            &sha[.. 7],
            &run.sha[.. 7]
        )],
    })
}
