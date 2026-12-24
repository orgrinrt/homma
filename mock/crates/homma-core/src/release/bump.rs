//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The bump commit: every manifest, line, lock and changelog a release moves, and what the
//! repository makes from them, as one commit of what the trunk lacks. It is made whole or the tree
//! is as it was.

use std::path::Path;

use super::as_found::AsFound;
use super::locks::{Locks, Updated};
use super::plan::Plan;
use super::run::{ReleaseError, Setup};
use super::workspace::{self, Layout};
use super::{changelog, git, landing, leads, lines, plan, pre_release, version, version_lines};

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
    let locks = Locks::new(root, &plan.layout, &plan.current);
    let mut updated = Vec::new();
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
            updated.push(locks.update(setup.runner, lock)?);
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
        pre_release::run(setup, root, hook, &plan.current, &plan.next)?;
        let mut left = found.moved()?;
        if left.is_none() {
            left = found.left_open()?;
        }
        if left.is_none() {
            left = undone(setup, root, plan, &locks, &updated)?;
        }
        if let Some(left) = left {
            return Err(ReleaseError::PreReleaseLeft {
                hook: hook.to_string(),
                left,
            });
        }
    }
    // what a command staged is read as what it changed, and a file written through a link is
    // committed where it lies
    found.set_index()?;
    // of the list the commit is made from, which what the command staged can have hidden a part of
    if let (Some(hook), Some(left)) = (plan.hooks.last(), found.left_open()?) {
        return Err(ReleaseError::PreReleaseLeft {
            hook: hook.to_string(),
            left,
        });
    }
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

/// What of the bump written at `root` is no longer as `plan` has it, or none where all of it is:
/// the version, the lines that name it, the locks it `updated` and the blocks.
fn undone(
    setup: &Setup<'_>,
    root: &Path,
    plan: &Plan,
    locks: &Locks<'_>,
    updated: &[Updated],
) -> Result<Option<String>, ReleaseError> {
    match plan::working_version(root, plan.repo_kind, &plan.layout) {
        Ok(version) if version == plan.next => {},
        Ok(version) => {
            return Ok(Some(format!(
                "the manifest holds {version} and not {}",
                plan.next
            )));
        },
        Err(unread) => {
            let files = manifests(plan).join(" and ");
            return Ok(Some(format!("no version reads from {files}: {unread}")));
        },
    }
    let lines = version_lines::moving(root, plan.repo_kind, &plan.layout)
        .and_then(|moving| version_lines::planned(root, &moving, &plan.current, &plan.next));
    match lines.map(|lines| lines.moved.into_iter().next()) {
        Ok(None) => {},
        Ok(Some(line)) => {
            return Ok(Some(format!(
                "{}:{} names {} at {}, the version moved from",
                line.file, line.line, line.package, line.from
            )));
        },
        Err(unread) => return Ok(Some(unread.to_string())),
    }
    for lock in updated {
        if let Some(why) = locks.undone(setup.runner, lock)? {
            return Ok(Some(why));
        }
    }
    let own = plan.repo_moves.then_some((".", &plan.next));
    for (dir, version) in own
        .into_iter()
        .chain(plan.lines.iter().map(|l| (l.dir(), &l.to)))
    {
        if !changelog::holds(&root.join(dir), version)? {
            let file = changelog::file_in(dir);
            return Ok(Some(format!("{file} holds no block of {version}")));
        }
    }
    Ok(None)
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
/// else the first git ignores, or was told to pass over a change in, or that leads where git
/// commits nothing. A file is asked of by its name and by where that leads. The lock `untracked`
/// is written and not committed.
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
    let refused = |file: String, why: &str| {
        Err(ReleaseError::NotCommittable {
            file,
            why: why.to_string(),
        })
    };
    // each path git is asked of, and what it is called in a refusal
    let mut asked: Vec<(String, String)> = Vec::new();
    for file in files {
        match leads::end(root, &file) {
            // links in a circle among them, in the words the machine has for it
            Err(why) => return refused(file, &format!("where it leads cannot be read: {why}")),
            Ok(Err(why)) => return refused(file, why),
            Ok(Ok(end)) if end != file => {
                asked.push((end.clone(), format!("{file}, a link to {end}")));
            },
            Ok(Ok(_)) => {},
        }
        asked.push((file.clone(), file));
    }
    let specs: Vec<String> = asked.iter().map(|(at, _)| git::literal(at)).collect();
    let specs: Vec<&str> = specs.iter().map(String::as_str).collect();
    let passed = git::passed_over(root, &specs)?;
    let paths: Vec<&str> = asked.iter().map(|(at, _)| at.as_str()).collect();
    let taken = git::not_ignored(root, &paths)?.unwrap_or_default();
    for (at, called) in asked {
        if passed.contains(&at) {
            return refused(called, "git is told to pass over a change in it");
        }
        if !taken.contains(&at) {
            return refused(called, "git ignores it");
        }
    }
    Ok(())
}
