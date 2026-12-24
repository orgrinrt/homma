//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The run that finishes a release its tag began: a run naming the version of a tag already on the
//! release line reads the rows from the tag, a row with no `url` among them, makes the forge
//! release where there is none, attaches each file the tag names that the release lacks, publishes
//! each package no registry serves at that version, and writes the badges. The tag and the release
//! line are never moved, and the clone's own tree and branches are left as they are: what is
//! planned and published is the tag's tree, checked out beside the clone for the run.

use std::num::NonZeroU64;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use homma_api::{GateRun, Markers, Verdict, Version};

use super::built::Built;
use super::built_build::{self, BuiltFile, sha256_hex};
use super::built_rows::Row;
#[cfg(not(unix))]
use super::built_rows::after_name;
#[cfg(unix)]
use super::built_rows::read::of_message;
use super::plan::{Aim, Plan, PlanError, plan_below};
use super::registry::Registry;
use super::run::{GateRuns, ReleaseError, Setup, step_badges, step_hold_tag, step_publish};
use super::writes::OnForge;
use super::{built_attach, changelog, check, git};

/// A file the tag names that this run left off the release, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeftOff {
    /// The name the file would have had as an asset of the release.
    pub name: String,
    /// What kept it off: the target this machine builds for, or the digest the build had.
    pub why:  String,
}

/// What a run that finished a release did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finished {
    /// The plan of the release, read at the tag's commit.
    pub plan:         Plan,
    /// The name of the tag the run finished the release of.
    pub tag:          String,
    /// The commit that tag names.
    pub tag_sha:      String,
    /// Whether this run made the forge release, which was not there.
    pub made_release: bool,
    /// The files this run attached.
    pub attached:     Vec<String>,
    /// The files the release held already.
    pub held:         Vec<String>,
    /// The files the tag names that were left off.
    pub left_off:     Vec<LeftOff>,
    /// What this run published, which no registry served.
    pub published:    Vec<(Registry, String, Version)>,
    /// The commit of the badges branch the run wrote.
    pub badges_sha:   String,
    /// The rows the tag holds, those with no `url` among them, in the order the files are declared.
    pub rows:         Vec<Row>,
}

/// The tag that names `version`, in the clone or on the remote: the one a run naming that version
/// finishes.
pub fn tag_of(
    root: &Path,
    remote: &str,
    version: &Version,
) -> Result<Option<String>, ReleaseError> {
    let same = |t: &str| check::tag_version(t).as_ref() == Some(version);
    if let Some(tag) = git::tags(root)?.into_iter().find(|t| same(t)) {
        return Ok(Some(tag));
    }
    // a remote that cannot be asked names no tag here; the release that follows asks it again and
    // says why it cannot
    Ok(git::remote_tags(root, remote).ok().and_then(|tags| {
        tags.into_iter()
            .map(|(name, _)| name)
            .find(|name| same(name))
    }))
}

/// The tag's tree checked out beside the clone, and taken away again when it goes out of scope.
struct Checkout<'a> {
    root: &'a Path,
    path: PathBuf,
}

impl<'a> Checkout<'a> {
    fn of(root: &'a Path, repo: &str, tag: &str, sha: &str) -> Result<Self, ReleaseError> {
        static MADE: AtomicUsize = AtomicUsize::new(0);
        let name = format!(
            "homma-finish-{repo}-{tag}-{}-{}",
            std::process::id(),
            MADE.fetch_add(1, Ordering::Relaxed)
        )
        .replace('/', "-");
        let path = std::env::temp_dir().join(name);
        git::worktree_add_detached(root, &path, sha)?;
        Ok(Checkout {
            root,
            path,
        })
    }
}

impl Drop for Checkout<'_> {
    fn drop(&mut self) {
        // there is nobody to tell where the system's own clearing of its temporary directory
        // has to do it
        let _ = git::worktree_remove(self.root, &self.path);
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// The green gate run that measured the release `tag_sha` is the tag of. The release merges the
/// bump into the release line, and the bump sits on the tip the gate measured, so the run is on
/// the commit under the bump, or on the bump where the trunk already carried it.
fn gate_run(root: &Path, tag_sha: &str, runs: &impl GateRuns) -> Result<GateRun, ReleaseError> {
    let bump = if git::parent_count(root, tag_sha)? == 2 {
        git::sha(root, &format!("{tag_sha}^2"))?
    } else {
        tag_sha.to_string()
    };
    let mut candidates = Vec::new();
    if git::parent_count(root, &bump)? > 0 {
        candidates.push(git::sha(root, &format!("{bump}^1"))?);
    }
    candidates.push(bump);
    let mut found: Option<Verdict> = None;
    for sha in &candidates {
        if let Some(run) = runs.on(sha)?.filter(|r| r.sha == *sha) {
            if run.verdict == Verdict::Green {
                return Ok(run);
            }
            found = Some(run.verdict);
        }
    }
    Err(ReleaseError::NoGreenRun {
        sha: candidates[0].clone(),
        found,
    })
}

/// The rows the message of `tag` holds after its name, under the key of each file declared, in
/// the order the files are declared. A tag that is not annotated holds none.
#[cfg(unix)]
fn rows_of(root: &Path, tag: &str, declared: &[Built]) -> Result<Vec<Row>, ReleaseError> {
    let refused = |why: String| {
        ReleaseError::TagRows {
            tag: tag.to_string(),
            why,
        }
    };
    let name = format!("refs/tags/{tag}");
    if !git::tag_is_annotated(root, &name)? {
        return Ok(Vec::new());
    }
    let message = git::tag_message(root, &name)?;
    let mut out = Vec::new();
    for b in declared {
        out.extend(of_message(&message, &b.pin_key).map_err(refused)?);
    }
    Ok(out)
}

/// Where the launcher library is not built the tag's rows cannot be read through its kinds, and a
/// tag that holds any is refused.
#[cfg(not(unix))]
fn rows_of(root: &Path, tag: &str, _declared: &[Built]) -> Result<Vec<Row>, ReleaseError> {
    let name = format!("refs/tags/{tag}");
    if !git::tag_is_annotated(root, &name)? {
        return Ok(Vec::new());
    }
    let message = git::tag_message(root, &name)?;
    if after_name(&message).trim().is_empty() {
        return Ok(Vec::new());
    }
    Err(ReleaseError::TagRows {
        tag: tag.to_string(),
        why: "the launcher library is not built for this target, so the rows cannot be read"
            .to_string(),
    })
}

/// What the attach is to do with each row's file.
struct Gathered {
    /// The files to attach, each with a copy kept whose digest is the tag's.
    ready:    Vec<BuiltFile>,
    held:     Vec<String>,
    left_off: Vec<LeftOff>,
}

/// The file each row names: held by the release already, kept with the tag's digest, or built
/// again from the tag's tree and kept only where its digest is the tag's.
fn gather(
    setup: &Setup<'_>,
    root: &Path,
    tag: &str,
    tag_sha: &str,
    declared: &[Built],
    rows: &[Row],
    on: &OnForge,
) -> Result<Gathered, ReleaseError> {
    let mut gathered = Gathered {
        ready:    Vec::new(),
        held:     Vec::new(),
        left_off: Vec::new(),
    };
    let kept = setup.cache.join("release").join(setup.repo).join(tag);
    let mut missing: Vec<(&Built, &Row, String)> = Vec::new();
    for row in rows {
        let Some(b) = declared.iter().find(|b| b.pin_key == row.pin_key()) else {
            continue;
        };
        let name = format!("{}-{tag}-{}", b.bin, row.target());
        if matches!(on, OnForge::Files(files) if files.contains(&name)) {
            gathered.held.push(name);
            continue;
        }
        let copy = kept.join(&name);
        match std::fs::read(&copy) {
            Ok(bytes) if sha256_hex(&bytes) == row.sha256() => {
                gathered.ready.push(file_of(b, row, &name, copy));
            },
            _ => missing.push((b, row, name)),
        }
    }
    if missing.is_empty() {
        return Ok(gathered);
    }
    let mut to_build: Vec<Built> = Vec::new();
    for (b, ..) in &missing {
        if !to_build.iter().any(|t| t.pin_key == b.pin_key) {
            to_build.push((*b).clone());
        }
    }
    let tree = git::tree(root, tag_sha)?;
    let built = built_build::build_tree(setup, root, tag, &to_build, &tree)?;
    for (b, row, name) in missing {
        let Some(file) = built.iter().find(|f| f.name == name) else {
            gathered.left_off.push(LeftOff {
                name,
                why: format!(
                    "the tag's row is for {}, and this machine builds for {}",
                    row.target(),
                    built
                        .iter()
                        .find(|f| f.pin_key == b.pin_key)
                        .map_or("another target", |f| f.target.as_str())
                ),
            });
            continue;
        };
        if file.sha256 == row.sha256() {
            gathered.ready.push(file.clone());
        } else {
            let _ = std::fs::remove_file(&file.kept);
            gathered.left_off.push(LeftOff {
                name,
                why: format!(
                    "the build of the tag's tree has the digest {}, and the tag's row has {}",
                    file.sha256,
                    row.sha256()
                ),
            });
        }
    }
    Ok(gathered)
}

/// The file a row names, kept at `copy`.
fn file_of(b: &Built, row: &Row, name: &str, copy: PathBuf) -> BuiltFile {
    BuiltFile {
        bin:     b.bin.clone(),
        pin_key: b.pin_key.clone(),
        target:  row.target().to_string(),
        name:    name.to_string(),
        sha256:  row.sha256().to_string(),
        kept:    copy,
    }
}

/// The plan of the release a tag already holds, read at the tag's commit `head`: the commits and
/// the last tag are those below the version the tag names, so naming that version is one step
/// above the tag before it, as it was when the tag was made.
fn plan_of_tag(
    root: &Path,
    repo: &str,
    markers: &Markers,
    head: &str,
    version: &Version,
    date: &str,
    body_max: NonZeroU64,
) -> Result<Plan, PlanError> {
    let plan = plan_below(
        root,
        repo,
        markers,
        head,
        Aim::Repo(version.clone().into()),
        date,
        Some(version),
    )?;
    Ok(Plan {
        body_max,
        ..plan
    })
}

/// What a run naming the version of a tag already made came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Finish {
    /// The run finished the release the tag began.
    Done(Box<Finished>),
    /// The run was a dry run: the plan of the release the tag began, and nothing moved.
    Planned(Box<Plan>),
}

/// The release a tag began, finished by a run naming `version`; with `dry_run` the plan of that
/// release and nothing moved. `runs` gives the gate run of the commit the release was made from.
///
/// Before the tag is held the run writes nothing the clone keeps but what its two fetches bring and
/// the checkout beside it, which goes when the run ends, and a dry run stops there. The tag is held
/// in the clone before its rows are read, since they are read through the clone's ref, so a tag
/// whose rows are refused is left held and nothing after it has run.
///
/// # Errors
/// The refusal of the step that stopped, with what the steps before it did left as it is.
pub fn finish(
    setup: &Setup<'_>,
    root: &Path,
    version: &Version,
    runs: impl GateRuns,
    dry_run: bool,
) -> Result<Finish, ReleaseError> {
    git::takes_one_ref(root, setup.remote)?;
    let tag = tag_of(root, setup.remote, version)?
        .ok_or_else(|| ReleaseError::NoTag(version.to_string()))?;
    let line = git::fetch_branch(root, setup.remote, setup.release)?;
    let object = git::fetch_tag_object(root, setup.remote, &tag)?;
    let tag_sha = git::sha(root, &object)?;
    if !git::is_ancestor(root, &tag_sha, &line)? {
        return Err(ReleaseError::NotOnTheLine {
            tag,
            line: setup.release.to_string(),
        });
    }
    let run = gate_run(root, &tag_sha, &runs)?;
    let checkout = Checkout::of(root, setup.repo, &tag, &tag_sha)?;
    let plan = plan_of_tag(
        &checkout.path,
        setup.repo,
        setup.markers,
        &tag_sha,
        version,
        setup.date,
        setup.body_max,
    )?;
    // the body is made from the block the tag's own file holds, the plan's where it holds none,
    // and a bound too small for that block is refused before the tag is held
    let held = changelog::block_of(&checkout.path, &plan.next)?;
    let block = held.as_deref().unwrap_or(&plan.changelog);
    let body = changelog::body(block, &changelog::file_in("."), &tag, setup.body_max)?;
    if dry_run {
        return Ok(Finish::Planned(Box::new(plan)));
    }
    step_hold_tag(setup, root, &tag, &tag_sha)?;
    let rows = rows_of(root, &tag, &plan.built)?;
    let on = setup.forge.on_forge(root, &tag)?;
    let made_release = !matches!(on, OnForge::Files(_));
    if made_release {
        setup.forge.release(root, &tag, version, &body.text)?;
    }
    let gathered = if setup.attach && !rows.is_empty() {
        gather(setup, root, &tag, &tag_sha, &plan.built, &rows, &on)?
    } else {
        Gathered {
            ready:    Vec::new(),
            held:     Vec::new(),
            left_off: Vec::new(),
        }
    };
    built_attach::step_attach(setup, root, &plan, &gathered.ready)?;
    let mut unserved = Vec::new();
    for (registry, name, v) in &plan.publishes {
        let served = (setup.served)(*registry, name, v)
            .map_err(|e| ReleaseError::Publish(super::publish::PublishError::Unreachable(e)))?;
        if !served {
            unserved.push((*registry, name.clone(), v.clone()));
        }
    }
    let mut to_publish = plan.clone();
    to_publish.publishes = unserved.clone();
    step_publish(setup, &checkout.path, &to_publish)?;
    let badges_sha = step_badges(setup, root, &run, &plan)?;
    Ok(Finish::Done(Box::new(Finished {
        attached: gathered.ready.iter().map(|f| f.name.clone()).collect(),
        held: gathered.held,
        left_off: gathered.left_off,
        plan,
        tag,
        tag_sha,
        made_release,
        published: unserved,
        badges_sha,
        rows,
    })))
}
