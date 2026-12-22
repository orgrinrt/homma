//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The release itself, in the nine steps of the deep dive, stopping at the
//! first refusal. Each step is a function so a test can call one alone.

use std::num::NonZeroU64;
use std::path::Path;

use homma_api::{CommitTexts, Finding, GateRun, Markers, Verdict};

use super::built_build::{self, Builder, BuiltFile, BuiltRun};
use super::built_rows::{self, Row};
use super::check::{self, Published};
use super::gate::Runner;
use super::landing::{self, Landed, Pending};
use super::plan::{self, Aim, Plan};
use super::publish::{self, Served, TokenSource};
use super::registry::Registry;
use super::workspace::{self, Layout};
use super::writes::ReleaseForge;
use super::{badges, built_attach, changelog, git, version, version_lines};
use crate::config::ForgeConfig;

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
    /// What the check holds the messages of the commits a release carries to, the workspace's
    /// `[release.commit_texts]`.
    pub texts:     &'a CommitTexts,
    /// How the build of a declared file reaches a program.
    pub builder:   &'a dyn Builder,
    /// homma's cache directory, under which a built file is kept in
    /// `release/<repo>/<tag>/`.
    pub cache:     &'a Path,
    /// Whether step 7 attaches the built files: the workspace declares it and
    /// the run was not told not to.
    pub attach:    bool,
    /// The most bytes of a forge release's body, the workspace's `[release]` bound.
    pub body_max:  NonZeroU64,
    /// The forge profile the repository is on, whose web address a built file's address on a
    /// forge release is composed from.
    pub profile:   &'a ForgeConfig,
    /// The owner of the repository on that forge.
    pub owner:     &'a str,
}

pub use super::run_error::ReleaseError;

/// What a finished release did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Released {
    pub plan:       Plan,
    pub bump_sha:   String,
    pub tag_sha:    String,
    pub badges_sha: String,
    /// The files the release built, in declaration order. A copy is still
    /// kept only for a file not attached; where `attached` is set, each
    /// copy has been taken away.
    pub built:      Vec<BuiltFile>,
    /// Whether the files were attached to the forge release.
    pub attached:   bool,
    /// The rows of the built files, in declaration order, as the repo's tag holds them in its
    /// message after its name, and as the run prints them last.
    pub rows:       Vec<Row>,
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
        texts: setup.texts,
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
/// A merge whose tree is not `built`, the tree the declared files were built
/// from, is refused the same way, nothing tagged. The repo's tag is made with the rows of the
/// built files in its message after its name, and every other tag with its name alone.
pub fn step_merge_and_tag(
    setup: &Setup<'_>,
    root: &Path,
    plan: &Plan,
    landed: Option<&Landed>,
    built: Option<&BuiltRun>,
) -> Result<String, ReleaseError> {
    let tree = built.map(|b| b.tree.as_str());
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
        // the merge's tree is checked before the push, so a merge of another
        // tree than the one built never reaches the remote
        let local = git::merge_no_ff(root, setup.trunk, &format!("release: {}", plan.name()))
            .map_err(ReleaseError::from)
            .and_then(|sha| built_build::refuse_other_tree(root, &sha, tree).map(|_| sha))
            .and_then(|sha| {
                git::push(root, setup.remote, setup.release, false)
                    .map(|_| sha)
                    .map_err(ReleaseError::from)
            });
        match local {
            Ok(sha) => sha,
            Err(e) => {
                let _ = git::abort_merge(root);
                let _ = git::reset_hard(root, &before);
                let _ = git::switch(root, setup.trunk);
                if !matches!(&e, ReleaseError::Git(g) if landing::refused(g)) {
                    return Err(e);
                }
                // the release line takes changes only through a pull request:
                // the release pull request makes the same merge on the forge
                landing::land_release(setup, root, &plan.name())?
            },
        }
    };
    // every line the release moves is tagged on the one commit, the repo's first, whose tag's
    // message holds the rows of the built files after its name; the files are named for that tag
    let files = built.map_or(&[][..], |b| b.files.as_slice());
    let tagged = built_build::refuse_other_tree(root, &sha, tree)
        .and_then(|_| built_rows::rows(setup, plan, files, &sha))
        .and_then(|rows| {
            plan.tags().iter().try_for_each(|tag| {
                let message =
                    if *tag == plan.tag { built_rows::message(tag, &rows) } else { tag.clone() };
                setup
                    .forge
                    .tag(root, tag, &sha, &message)
                    .and_then(|_| step_hold_tag(setup, root, tag, &sha))
            })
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

/// Step 7: the forge release on each tag, with the body the changelog makes of its block, the
/// repo's first.
pub fn step_forge_release(setup: &Setup<'_>, root: &Path, plan: &Plan) -> Result<(), ReleaseError> {
    // the block the file holds is the release's body: where the trunk already
    // carried it the plan's own was rebuilt over more commits and another date
    let release = |dir: &str, version: &homma_api::Version, planned: &str, tag: &str| {
        let held = changelog::block_of(&root.join(dir), version)?;
        let block = held.as_deref().unwrap_or(planned);
        let file = changelog::file_in(dir);
        let body = changelog::body(block, &file, tag, setup.body_max)?;
        setup.forge.release(root, tag, &body.text)
    };
    if plan.repo_moves {
        release(".", &plan.next, &plan.changelog, &plan.tag)?;
    }
    for l in &plan.lines {
        release(l.dir(), &l.to, &l.changelog, &l.tag)?;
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
            Ok(plan::plan_within(
                root,
                setup.repo,
                setup.markers,
                setup.trunk,
                aim,
                setup.date,
                setup.body_max,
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
    let built = built_build::step_build(setup, root, &plan, landed)?;
    let tag_sha = step_merge_and_tag(setup, root, &plan, landed, built.as_ref())?;
    step_forge_release(setup, root, &plan)?;
    let files = built.map(|b| b.files).unwrap_or_default();
    // the rows the tag's message holds, made again from the same files and commit, which they
    // are a function of
    let rows = built_rows::rows(setup, &plan, &files, &tag_sha)?;
    // the files go on the release before anything is published, so a publish
    // that fails leaves them there
    let attached = built_attach::step_attach(setup, root, &plan, &files)?;
    step_publish(setup, root, &plan)?;
    let badges_sha = step_badges(setup, root, run, &plan)?;
    Ok(Ok(Released {
        plan,
        bump_sha,
        tag_sha,
        badges_sha,
        built: files,
        attached,
        rows,
    }))
}

#[cfg(test)]
#[path = "run_tests.rs"]
mod tests;
