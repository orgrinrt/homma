//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The bump commit: every manifest, line, lock and changelog a release moves, and what the
//! repository makes from them, as one commit of what the trunk lacks. It is made whole or the tree
//! is as it was.

use std::path::Path;

use super::as_found::AsFound;
use super::plan::Plan;
use super::run::{ReleaseError, Setup};
use super::workspace::{self, Layout};
use super::{changelog, git, landing, lines, locks, pre_release, version, version_lines};

/// The bump commit on the checked-out trunk, and its sha. A trunk already at the planned version,
/// with the changelog already holding its heading, gets no commit, and its tip is what is returned;
/// a trunk with one half gets the other half alone. The block's own text is never compared, since
/// the commits since the last tag include the bump itself once a run is resumed. Where anything
/// refuses before the commit is made, the tree and the index are put back as they were found.
pub fn write(setup: &Setup<'_>, root: &Path, plan: &Plan) -> Result<String, ReleaseError> {
    let untracked = plan.locks.iter().any(|lock| lock == lines::LOCK)
        && git::tracked(root, &[lines::LOCK])?.is_empty();
    let beside = untracked.then_some(lines::LOCK);
    refuse_uncommittable(root, plan, beside)?;
    let found = AsFound::read(root, beside)?;
    found.unless(written(setup, root, plan, &found, beside))
}

/// The bump written and committed, over the tree `found`, the lock `untracked`, which git
/// does not track, left out of it.
fn written(
    setup: &Setup<'_>,
    root: &Path,
    plan: &Plan,
    found: &AsFound<'_>,
    untracked: Option<&str>,
) -> Result<String, ReleaseError> {
    // a repo whose line stays writes nothing of its own, its version or block
    let has_block = !plan.repo_moves || changelog::holds(root, &plan.next)?;
    let mut paths: Vec<String> = Vec::new();
    for l in &plan.lines {
        let dir = root.join(l.dir());
        if !changelog::holds(&dir, &l.to)? {
            changelog::prepend(&dir, &l.changelog)?;
            paths.push(format!("{}/CHANGELOG.md", l.dir()));
        }
    }
    let version_moves = plan.current != plan.next;
    if !version_moves && has_block && paths.is_empty() {
        return Ok(git::head(root)?);
    }
    if version_moves {
        // the lines naming the version move with the manifest, and every file of
        // them the trunk does not hold as it is now is committed with it, so a
        // file a stopped run moved and never committed goes in too, beside every
        // file this run wrote
        let moved = version_lines::apply(root, &plan.version_lines)?;
        let modified = git::modified(root)?;
        paths.extend(
            plan.version_files
                .iter()
                .filter(|f| modified.contains(f) && !moved.contains(f))
                .cloned(),
        );
        paths.extend(moved);
        match &plan.layout {
            Layout::Single => version::write(root, plan.repo_kind, &plan.next)?,
            Layout::Set {
                primary,
                ..
            } => workspace::write_version(root, primary, &plan.next)?,
        }
        paths.extend(manifests(plan));
        for lock in &plan.locks {
            locks::update(setup.runner, root, lock)?;
            if untracked != Some(lock.as_str()) {
                paths.push(lock.clone());
            }
        }
    }
    if !has_block {
        changelog::prepend(root, &plan.changelog)?;
        paths.push("CHANGELOG.md".to_string());
    }
    for hook in &plan.hooks {
        pre_release::run(setup.runner, root, hook, &plan.current, &plan.next)?;
        if let Some(said) = found.moved()? {
            return Err(ReleaseError::PreRelease {
                hook: hook.to_string(),
                said,
            });
        }
    }
    // what a command staged is read as what it changed, and a file written through a link is
    // committed where it lies
    found.set_index()?;
    for made in found.changed_since()? {
        if !paths.contains(&made) {
            paths.push(made);
        }
    }
    let paths: Vec<String> = paths.iter().map(|p| git::literal(p)).collect();
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
    Ok(git::commit_paths(
        root,
        &paths,
        &landing::bump_subject(&plan.name()),
    )?)
}

/// The manifests that carry the version the plan moves, relative to the root.
fn manifests(plan: &Plan) -> Vec<String> {
    let set = match &plan.layout {
        Layout::Single => None,
        Layout::Set {
            primary,
            ..
        } => Some(primary.manifest.clone()),
    };
    // a set's cargo manifest is its primary's
    let own = version::manifests(plan.repo_kind).filter(|f| set.is_none() || *f != "Cargo.toml");
    set.clone()
        .into_iter()
        .chain(own.map(str::to_string))
        .collect()
}

/// Nothing where the bump can commit every file it may write and leave each as its owner has it;
/// else the first git ignores, or was told to pass over a change in. The lock `untracked` is
/// written and not committed.
fn refuse_uncommittable(
    root: &Path,
    plan: &Plan,
    untracked: Option<&str>,
) -> Result<(), ReleaseError> {
    let mut files: Vec<String> = plan
        .lines
        .iter()
        .map(|l| format!("{}/CHANGELOG.md", l.dir()))
        .collect();
    if plan.repo_moves {
        files.push("CHANGELOG.md".to_string());
    }
    if plan.current != plan.next {
        files.extend(manifests(plan));
        files.extend(plan.version_files.iter().cloned());
        files.extend(
            plan.locks
                .iter()
                .filter(|l| untracked != Some(l.as_str()))
                .cloned(),
        );
    }
    let specs: Vec<String> = files.iter().map(|f| git::literal(f)).collect();
    let specs: Vec<&str> = specs.iter().map(String::as_str).collect();
    let refused = |file: String, why: &'static str| {
        Err(ReleaseError::NotCommittable {
            file,
            why,
        })
    };
    if let Some(file) = git::passed_over(root, &specs)?.into_iter().next() {
        return refused(file, "git is told to pass over a change in it");
    }
    let named: Vec<&str> = files.iter().map(String::as_str).collect();
    let taken = git::not_ignored(root, &named)?.unwrap_or_default();
    match files.into_iter().find(|f| !taken.contains(f)) {
        Some(file) => refused(file, "git ignores it"),
        None => Ok(()),
    }
}
