//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The release itself, in the nine steps of the deep dive, stopping at the
//! first refusal. Each step is a function so a test can call one alone.

use std::fmt;
use std::path::Path;

use homma_api::{Finding, GateRun, Markers, Verdict};

use super::check::{self, Published};
use super::gate::Runner;
use super::git::GitError;
use super::landing::{self, Landed, Pending};
use super::plan::{self, Aim, Plan, PlanError};
use super::publish::{self, PublishError, Served, TokenSource};
use super::registry::Registry;
use super::workspace::{self, Layout};
use super::writes::ReleaseForge;
use super::{badges, changelog, git, version, version_lines};
use crate::forge::ForgeError;

/// Everything a release needs to know that is not in the tree.
pub struct Setup<'a> {
    pub runner:    &'a dyn Runner,
    /// The repository as the workspace manifest names it.
    pub repo:      &'a str,
    /// The forge writes of steps 6 and 7, the tag and the release; the engine
    /// picks which way they go for the repo.
    pub forge:     &'a dyn ReleaseForge,
    pub remote:    &'a str,
    /// The working trunk, `dev`.
    pub trunk:     &'a str,
    /// The release line, `main`. Where it equals the trunk there is no
    /// merge, and the tag lands on the bump commit.
    pub release:   &'a str,
    pub date:      &'a str,
    pub token:     TokenSource<'a>,
    pub served:    Served<'a>,
    pub published: &'a Published,
    /// The workspace's root markers, which decide what the repo is.
    pub markers:   &'a Markers,
}

/// Why the release stopped, and at which step.
#[derive(Debug)]
pub enum ReleaseError {
    /// The check found something that blocks.
    Blocked(Vec<Finding>),
    /// No green gate run on the tip of the trunk.
    NoGreenRun {
        sha:   String,
        found: Option<Verdict>,
    },
    /// The tree is not on the trunk.
    NotOnTrunk(Option<String>),
    Plan(PlanError),
    Git(GitError),
    Version(version::VersionError),
    Io(std::io::Error),
    Forge(ForgeError),
    Publish(PublishError),
    /// A line naming the version that could not be written.
    VersionLines(version_lines::LinesError),
    /// The workspace's forge route made neither the tag nor the release by
    /// any of its routes, or could not be run; its own words.
    Route(String),
    /// The tag the remote holds names another commit than the one the
    /// release tagged.
    TagElsewhere {
        tag: String,
        at:  String,
        sha: String,
    },
    /// The forge refused a push to the release line, and the forge writes in
    /// use open no pull request.
    NoPullRequest(String),
    /// After a pull request into `base` was landed, the bump's into the
    /// trunk or the release's into the release line, the remote's `base` at
    /// `at` is not a merge of `tip` onto where it was.
    NotLanded {
        base: String,
        at:   String,
        /// What was landed, untagged: the bump, or the trunk's tip for the
        /// release line, which is not moved.
        tip:  String,
    },
    /// A bump set aside before step 1 that could not be put back on the trunk.
    NotPutBack {
        sha:     String,
        why:     String,
        /// The refusal that had stopped the run, where one had.
        stopped: Option<Box<ReleaseError>>,
    },
    /// A bump a stopped run left on the trunk is for another version than
    /// the plan.
    PendingBump {
        found:   String,
        planned: String,
    },
}

impl fmt::Display for ReleaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReleaseError::Blocked(findings) => {
                writeln!(f, "the check blocks the release:")?;
                for x in findings.iter().filter(|x| x.severity.blocks()) {
                    writeln!(f, "  {} {}", x.id, x.message)?;
                }
                Ok(())
            },
            ReleaseError::NoGreenRun {
                sha,
                found,
            } => {
                match found {
                    Some(v) => {
                        write!(
                            f,
                            "the newest gate run on {sha} is {v}; a green one is needed"
                        )
                    },
                    None => {
                        write!(
                            f,
                            "no gate run recorded on {sha}; push it through the hook or run `homma release gate`"
                        )
                    },
                }
            },
            ReleaseError::NotOnTrunk(b) => {
                write!(
                    f,
                    "the tree is on {}, and a release runs from the trunk",
                    b.as_deref().unwrap_or("a detached head")
                )
            },
            ReleaseError::Plan(e) => write!(f, "{e}"),
            ReleaseError::Git(e) => write!(f, "{e}"),
            ReleaseError::Version(e) => write!(f, "{e}"),
            ReleaseError::Io(e) => write!(f, "{e}"),
            ReleaseError::Forge(e) => write!(f, "{e}"),
            ReleaseError::Publish(e) => write!(f, "{e}"),
            ReleaseError::VersionLines(e) => write!(f, "{e}"),
            ReleaseError::Route(said) => write!(f, "{said}"),
            ReleaseError::TagElsewhere {
                tag,
                at,
                sha,
            } => {
                write!(
                    f,
                    "the remote's {tag} names {at}, and the release tagged {sha}"
                )
            },
            ReleaseError::NoPullRequest(base) => {
                write!(
                    f,
                    "the forge takes no push to {base}, only a pull request, and those go through the workspace's `forge_route`, which it does not name"
                )
            },
            ReleaseError::NotLanded {
                base,
                at,
                tip,
            } => {
                write!(
                    f,
                    "the pull request into {base} left the forge's {base} at {at}, which is not a merge of {tip} onto where {base} was, so nothing is tagged; the forge's {base} is left as it is, for a human to settle"
                )
            },
            ReleaseError::NotPutBack {
                sha,
                why,
                stopped,
            } => {
                write!(
                    f,
                    "the bump {sha} a stopped run left was set aside and could not be put back on the trunk ({why}); `git reset --hard {sha}` on the trunk puts it back"
                )?;
                match stopped {
                    Some(refusal) => write!(f, "\nthe run had stopped on: {refusal}"),
                    None => Ok(()),
                }
            },
            ReleaseError::PendingBump {
                found,
                planned,
            } => {
                write!(
                    f,
                    "the trunk carries `{found}` from a run that stopped, and this run plans {planned}; it is left on the trunk"
                )
            },
        }
    }
}

impl std::error::Error for ReleaseError {}

macro_rules! from_err {
    ($($t:ty => $v:ident),*) => {$(
        impl From<$t> for ReleaseError {
            fn from(e: $t) -> Self { ReleaseError::$v(e) }
        }
    )*};
}

from_err!(PlanError => Plan, GitError => Git, version::VersionError => Version, std::io::Error => Io, ForgeError => Forge, PublishError => Publish, version_lines::LinesError => VersionLines);

/// What a finished release did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Released {
    pub plan:       Plan,
    pub bump_sha:   String,
    pub tag_sha:    String,
    pub badges_sha: String,
}

/// Step 1: the check, refusing on anything blocking.
pub fn step_check(setup: &Setup<'_>, root: &Path, aim: &Aim) -> Result<Vec<Finding>, ReleaseError> {
    let findings = check::check(&check::Inputs {
        root,
        repo: setup.repo,
        remote: setup.remote,
        trunk: setup.trunk,
        release: setup.release,
        target: match aim {
            Aim::Repo(t) => Some(t.clone()),
            Aim::OwnLines => None,
        },
        published: setup.published,
        markers: setup.markers,
    })?;
    if check::blocked(&findings) {
        return Err(ReleaseError::Blocked(findings));
    }
    Ok(findings)
}

/// Step 2: a green gate run on exactly the trunk's tip.
pub fn step_gate_run(
    root: &Path,
    trunk: &str,
    newest: Option<&GateRun>,
) -> Result<(), ReleaseError> {
    let sha = git::sha(root, trunk)?;
    match newest {
        Some(run) if run.sha == sha && run.verdict == Verdict::Green => Ok(()),
        Some(run) if run.sha == sha => {
            Err(ReleaseError::NoGreenRun {
                sha,
                found: Some(run.verdict),
            })
        },
        _ => {
            Err(ReleaseError::NoGreenRun {
                sha,
                found: None,
            })
        },
    }
}

/// Step 4: bump the manifest and prepend the changelog on the trunk, as one
/// commit of what the trunk lacks, and push it; a push the forge refuses is
/// landed through a pull request, merged with a merge commit, and one the forge
/// cannot land stops the run, the commit left on the trunk. A `pending` bump a
/// stopped run left, or a pull request landed, is taken back instead of a
/// second being written. Returns the bump as the trunk holds it.
pub fn step_bump(
    setup: &Setup<'_>,
    root: &Path,
    plan: &Plan,
    pending: Option<&Pending>,
) -> Result<String, ReleaseError> {
    match git::current_branch(root)? {
        Some(b) if b == setup.trunk => {},
        other => return Err(ReleaseError::NotOnTrunk(other)),
    }
    match pending {
        Some(p) => landing::resume_bump(setup, root, p, &plan.name()),
        None => {
            let sha = write_bump(setup, root, plan)?;
            landing::push_bump(setup, root, &sha, &plan.name())
        },
    }
}

/// The bump commit itself: the manifest and the changelog, as one commit of
/// what the trunk lacks. A trunk already at the planned version, with the
/// changelog already holding its heading, gets no commit, and its tip is what
/// is returned; a trunk with one half gets the other half alone. The block's
/// own text is never compared, since the commits since the last tag include the
/// bump itself once a run is resumed.
fn write_bump(setup: &Setup<'_>, root: &Path, plan: &Plan) -> Result<String, ReleaseError> {
    // a repo whose line stays writes nothing of its own, its version or block
    let has_block = !plan.repo_moves || changelog::holds(root, &plan.next)?;
    let mut own_paths: Vec<String> = Vec::new();
    for l in &plan.lines {
        let dir = root.join(l.dir());
        if !changelog::holds(&dir, &l.to)? {
            changelog::prepend(&dir, &l.changelog)?;
            own_paths.push(format!("{}/CHANGELOG.md", l.dir()));
        }
    }
    if plan.current == plan.next && has_block && own_paths.is_empty() {
        return Ok(git::head(root)?);
    }
    // the lines naming the version move with the manifest, and every file of
    // them the trunk does not hold as it is now is committed with it, so a
    // file a stopped run moved and never committed goes in too, beside every
    // file this run wrote
    let moved: Vec<String> = if plan.current != plan.next {
        let mut moved = version_lines::apply(root, &plan.version_lines)?;
        let modified = git::modified(root)?;
        for f in &plan.version_files {
            if modified.contains(f) && !moved.contains(f) {
                moved.push(f.clone());
            }
        }
        moved
    } else {
        Vec::new()
    };
    let mut paths: Vec<&str> = own_paths.iter().chain(&moved).map(String::as_str).collect();
    if plan.current != plan.next {
        match &plan.layout {
            Layout::Single => version::write(root, plan.repo_kind, &plan.next)?,
            Layout::Set {
                primary,
                ..
            } => workspace::write_version(root, primary, &plan.next)?,
        }
        if plan.repo_kind.has_crate() {
            paths.push(match &plan.layout {
                Layout::Single => "Cargo.toml",
                Layout::Set {
                    primary,
                    ..
                } => primary.manifest.as_str(),
            });
            if root.join("Cargo.lock").is_file() {
                // the lock names the workspace's own versions
                let _ =
                    setup
                        .runner
                        .run(root, "cargo", &["update", "--workspace", "--offline"], &[]);
                paths.push("Cargo.lock");
            }
        }
        // the cargo manifest is named above, by the layout
        for file in version::manifests(plan.repo_kind).filter(|f| *f != "Cargo.toml") {
            paths.push(file);
        }
    }
    if !has_block {
        changelog::prepend(root, &plan.changelog)?;
        paths.push("CHANGELOG.md");
    }
    Ok(git::commit_paths(
        root,
        &paths,
        &landing::bump_subject(&plan.name()),
    )?)
}

/// Steps 5 and 6: merge the trunk into the release line with a merge commit
/// and tag that, or tag the bump where the two are one branch; push both.
/// A release merge the forge already holds, `landed`, is taken and tagged
/// where its tree is the one the gate measured, and refused where it is not.
pub fn step_merge_and_tag(
    setup: &Setup<'_>,
    root: &Path,
    plan: &Plan,
    landed: Option<&Landed>,
) -> Result<String, ReleaseError> {
    let sha = if setup.trunk == setup.release {
        git::head(root)?
    } else if let Some(Landed::Release(merge)) = landed {
        git::set_branch(root, setup.release, merge)?;
        merge.clone()
    } else if let Some(Landed::Unmeasured(merge)) = landed {
        return Err(ReleaseError::NotLanded {
            base: setup.release.to_string(),
            at:   merge.clone(),
            tip:  git::head(root)?,
        });
    } else {
        git::switch(root, setup.release)?;
        // a failure here hands the tree back to the trunk before it is
        // reported, and the release line back to where it was: a merge that
        // landed and did not push cannot be aborted, only reset, and left
        // there it makes the next run refuse on the wrong cause
        let before = git::head(root)?;
        let local = git::merge_no_ff(root, setup.trunk, &format!("release: {}", plan.name()))
            .and_then(|sha| git::push(root, setup.remote, setup.release, false).map(|_| sha));
        match local {
            Ok(sha) => sha,
            Err(e) => {
                let _ = git::abort_merge(root);
                let _ = git::reset_hard(root, &before);
                let _ = git::switch(root, setup.trunk);
                if !landing::refused(&e) {
                    return Err(e.into());
                }
                // the release line takes changes only through a pull request:
                // the release pull request makes the same merge on the forge
                landing::land_release(setup, root, &plan.name())?
            },
        }
    };
    // every line the release moves is tagged on the one commit, the repo's first
    let tagged = plan.tags().iter().try_for_each(|tag| {
        setup
            .forge
            .tag(root, tag, &sha, tag)
            .and_then(|_| step_hold_tag(setup, root, tag, &sha))
    });
    if setup.trunk != setup.release {
        let back = git::switch(root, setup.trunk);
        tagged?;
        back?;
    } else {
        tagged?;
    }
    Ok(sha)
}

/// After step 6: the tag the remote now holds, read from the remote and
/// refused where it names another commit than `sha`, then written into the
/// clone where the clone does not hold it yet. A tag made on the remote alone,
/// as a route makes it, would leave the clone's newest version tag the one
/// before, and the next plan would release this version again; and a tag on
/// the wrong commit is compared before it is written, so a refusal leaves the
/// clone no version tag on the wrong commit.
pub fn step_hold_tag(
    setup: &Setup<'_>,
    root: &Path,
    tag: &str,
    sha: &str,
) -> Result<(), ReleaseError> {
    let elsewhere = |at: String| {
        ReleaseError::TagElsewhere {
            tag: tag.to_string(),
            at,
            sha: sha.to_string(),
        }
    };
    let object = git::fetch_tag_object(root, setup.remote, tag)?;
    let at = git::sha(root, &object)?;
    if at != sha {
        return Err(elsewhere(at));
    }
    match git::tag_target(root, tag) {
        Ok(local) if local == sha => Ok(()),
        Ok(local) => Err(elsewhere(local)),
        Err(_) => Ok(git::create_tag_ref(root, tag, &object)?),
    }
}

/// Step 7: the forge release on each tag, with its block as its body, the
/// repo's first.
pub fn step_forge_release(setup: &Setup<'_>, root: &Path, plan: &Plan) -> Result<(), ReleaseError> {
    // the block the file holds is the release's body: where the trunk already
    // carried it the plan's own was rebuilt over more commits and another date
    let release = |dir: &Path, version: &homma_api::Version, planned: &str, tag: &str| {
        let held = changelog::block_of(dir, version)?;
        let body = held.as_deref().unwrap_or_else(|| planned.trim_end());
        setup.forge.release(root, tag, body)
    };
    if plan.repo_moves {
        release(root, &plan.next, &plan.changelog, &plan.tag)?;
    }
    for l in &plan.lines {
        release(&root.join(l.dir()), &l.to, &l.changelog, &l.tag)?;
    }
    Ok(())
}

/// Step 8: publish everything the plan names, in its order.
pub fn step_publish(setup: &Setup<'_>, root: &Path, plan: &Plan) -> Result<(), ReleaseError> {
    for (reg, name, version) in &plan.publishes {
        match reg {
            Registry::CratesIo => {
                publish::publish_crate(
                    setup.runner,
                    root,
                    name,
                    version,
                    setup.token,
                    setup.served,
                )?
            },
            Registry::Jsr => {
                publish::publish_jsr(setup.runner, root, name, version, setup.token, setup.served)?
            },
            Registry::Npm => {
                publish::publish_npm(setup.runner, root, name, version, setup.token, setup.served)?
            },
        }
    }
    Ok(())
}

/// Step 9: the badges branch, from the run that gated the release.
pub fn step_badges(
    setup: &Setup<'_>,
    root: &Path,
    run: &GateRun,
    plan: &Plan,
) -> Result<String, ReleaseError> {
    let files = badges::files(run, &plan.next);
    let sha = badges::write(root, &files)?;
    git::push(
        root,
        setup.remote,
        &format!("refs/heads/{}", badges::BRANCH),
        true,
    )?;
    Ok(sha)
}

/// Where step 2 gets the gate run for the trunk, asked by the sha it measures.
pub trait GateRuns {
    /// The newest recorded run for the repo on exactly `sha`, or none.
    fn on(&self, sha: &str) -> Result<Option<GateRun>, ReleaseError>;
}

/// A run the caller already holds: step 2 compares its sha with the trunk's.
impl GateRuns for Option<&GateRun> {
    fn on(&self, _sha: &str) -> Result<Option<GateRun>, ReleaseError> {
        Ok(self.cloned())
    }
}

/// A lookup by sha, which the caller backs with the store, so the core stays
/// free of it.
pub struct ByLookup<F>(pub F);

impl<F: Fn(&str) -> Result<Option<GateRun>, ReleaseError>> GateRuns for ByLookup<F> {
    fn on(&self, sha: &str) -> Result<Option<GateRun>, ReleaseError> {
        (self.0)(sha)
    }
}

/// The whole release. `runs` gives the gate run for the sha step 2 measures,
/// which is the trunk after a leftover bump is set aside, not the one the
/// caller saw before.
pub fn release(
    setup: &Setup<'_>,
    root: &Path,
    aim: impl Into<Aim>,
    runs: impl GateRuns,
    dry_run: bool,
) -> Result<Result<Released, Plan>, ReleaseError> {
    let aim = aim.into();
    // a bump a stopped run left is set aside, so the first three steps see
    // the commit the gate measured, and put back wherever the run stops short
    // of taking it
    let pending = landing::set_aside(setup, root)?;
    let mut newest_run = None;
    let planned = step_check(setup, root, &aim)
        .and_then(|_| {
            newest_run = runs.on(&git::sha(root, setup.trunk)?)?;
            step_gate_run(root, setup.trunk, newest_run.as_ref())
        })
        .and_then(|_| {
            Ok(plan::plan(
                root,
                setup.repo,
                setup.markers,
                setup.trunk,
                aim,
                setup.date,
            )?)
        });
    let plan = match planned {
        Ok(plan) if !dry_run => plan,
        other => {
            return landing::put_back_after(root, pending.as_ref(), other.map(Err));
        },
    };
    let run = newest_run.as_ref().expect("step two established it");
    let bump_sha = step_bump(setup, root, &plan, pending.as_ref())?;
    let landed = pending.as_ref().map(|p| &p.landed);
    let tag_sha = step_merge_and_tag(setup, root, &plan, landed)?;
    step_forge_release(setup, root, &plan)?;
    step_publish(setup, root, &plan)?;
    let badges_sha = step_badges(setup, root, run, &plan)?;
    Ok(Ok(Released {
        plan,
        bump_sha,
        tag_sha,
        badges_sha,
    }))
}

#[cfg(test)]
#[path = "run_tests.rs"]
mod tests;
