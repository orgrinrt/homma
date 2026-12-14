//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a start writes into the tree it runs in, in the order of the section on the tree's own
//! files: git asked of every path to be written, the surface's write, the agent files. A refusal of
//! any of the three is a refusal at the surface: its causes are written into the start record, its
//! lines printed, nothing after it runs, and the start exits 1.

use std::path::Path;

use anyhow::Result;
use homma_core::Config;
use homma_org::agents::Digest;

use super::record::{Record, Refused};
use crate::cmd::agents::tree::{self as agent_files, RowsRefused};
use crate::cmd::ignored::{self, NotIgnored, Scope};
use crate::cmd::seat::{self, RecordUnread};
use crate::cmd::{Outcome, surface};
use crate::files::NoDirectoryLock;

/// The causes an error gives, one line each.
fn lines(failure: &anyhow::Error) -> Vec<String> {
    if let Some(not) = failure.downcast_ref::<NotIgnored>() {
        return not.0.clone();
    }
    if let Some(rows) = failure.downcast_ref::<RowsRefused>() {
        return rows.0.clone();
    }
    format!("{failure:#}")
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

/// Whether `failure` is a platform that gives no lock on a directory, the one case a start goes on
/// over: no writer of homma's can write there, so the start is not refused for it.
fn no_lock(failure: &anyhow::Error) -> bool {
    failure.downcast_ref::<NoDirectoryLock>().is_some()
}

/// What a writer that cannot write says, and the start goes on over what the last write left, its
/// check naming each drift.
fn say_nothing_is_written(failure: &anyhow::Error) {
    for line in lines(failure) {
        println!("{line}");
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{NoDirectoryLock, no_lock};

    // Mutation: a start that takes a platform with no lock for any other refusal of a write refuses
    // where the design has it go on, and one that takes every refusal for it goes on over a write
    // that failed; the platform itself is not one a test can stand in for without a seam.
    #[test]
    fn only_a_platform_with_no_lock_is_a_refusal_a_start_goes_on_over() {
        let none = anyhow::Error::from(NoDirectoryLock::of(Path::new("/a/place"), "place writer"))
            .context("writing the place");
        assert!(no_lock(&none));
        assert!(!no_lock(&anyhow::anyhow!("a write that failed")));
    }
}

/// The start refused at the surface for `causes`: written into the record, printed, exit 1.
fn refuse(path: &Path, causes: Vec<String>) -> Result<Result<(), Outcome>> {
    for line in &causes {
        println!("{line}");
    }
    Record::update(path, |rec| {
        rec.refused = Some(Refused::Surface);
        rec.causes = causes;
    })?;
    Ok(Err(Outcome::Exit(1)))
}

/// Parts 3.1 to 3.3 of a start: the ask of git, the surface's write for the bound seat and the
/// agent files, each only once the one before passed. The binding record is read once and the very
/// bytes whose digest the start record names are laid. The surface's lines are gathered in `out`.
///
/// # Errors
/// A file of the start cannot be read or written.
pub(super) fn lay(
    cfg: &Config,
    manifest: &Path,
    path: &Path,
    out: &mut surface::Printer,
) -> Result<Result<(), Outcome>> {
    let root = &cfg.workspace.path;
    // The one run of git over every path of the start: what the writers below ask of again that was
    // answered here they do not ask twice.
    let asked = Scope::enter();
    let read = match seat::read_record(root) {
        Ok(read) => read,
        Err(failure) if failure.downcast_ref::<RecordUnread>().is_some() => {
            return refuse(path, lines(&failure));
        },
        Err(failure) => return Err(failure),
    };
    let held = Record::read(path)?.and_then(|r| r.binding);
    let now = read.as_ref().map(|(_, text)| Digest::of(text.as_bytes()));
    if now != held {
        return refuse(path, vec![
            "the clone was bound again elsewhere since this start bound it, so nothing is written \
             here: run `homma start` in this tree"
                .to_string(),
        ]);
    }
    // 3.1 Git is asked of every path the writes below would create or change and of every path the
    // generation record holds, in one run.
    // The generation's own ask runs first without writing, so it names every file a class gives and
    // asks of them with the local file; a refusal of any other kind waits for step 3, where it is
    // met again.
    let local: &[&str] = if read.is_some() { &[".claude/settings.local.json"] } else { &[] };
    asked.also(local);
    // The files this start gives: the bound seat's, read from the very record whose bytes were
    // digested above, and none for a start that binds nothing.
    let given = read
        .as_ref()
        .map(|(record, _)| record.facets())
        .unwrap_or_default();
    match agent_files::generate(cfg, manifest, &given, false) {
        Err(failure) if failure.downcast_ref::<NotIgnored>().is_some() => {
            return refuse(path, lines(&failure));
        },
        Ok(_) | Err(_) => {},
    }
    if let Err(failure) = ignored::require(root, local) {
        return refuse(path, lines(&failure));
    }
    // 3.2 The surface's write.
    let no_binding = read.is_none();
    let record = read.map(|(record, _)| record);
    match surface::write_recorded(cfg, manifest, out, record) {
        Ok(Outcome::Exit(_)) => {
            let mut causes = out.texts();
            if causes.is_empty() {
                causes.push("the surface's write was refused".to_string());
            }
            return refuse(path, causes);
        },
        Ok(_) => {},
        Err(failure) if no_lock(&failure) => say_nothing_is_written(&failure),
        Err(failure) => return refuse(path, lines(&failure)),
    }
    // 3.3 The agent files of the bound seat; a start with no binding writes none and takes away
    // the ones the record holds.
    match agent_files::generate(cfg, manifest, &given, true) {
        Err(failure) if no_lock(&failure) => say_nothing_is_written(&failure),
        Ok(generated) => {
            let report = generated.report;
            if let Some(why) = &report.unread {
                println!("{}", crate::cmd::agents::render::unread_line(why));
            }
            if report.created {
                println!(
                    "the agents directory was made, and this session's host lists what is in it \
                     only after a restart"
                );
            }
            for name in &report.removed {
                println!("{name}.md is taken away: no class names it any more");
            }
            for name in &report.unclaimed {
                println!("{name}.md is in the agents directory, generated by no class, and left");
            }
        },
        // Rows that do not load give a session with no binding no class to write a file for: the
        // lines are said and the start goes on as such a session does. A bound seat's write was
        // refused by the same rows above.
        Err(failure) if no_binding && failure.downcast_ref::<RowsRefused>().is_some() => {
            for line in lines(&failure) {
                println!("{line}");
            }
        },
        Err(failure) => return refuse(path, lines(&failure)),
    }
    // Part 3 passed: a refusal an earlier run left at the surface is lifted.
    Record::update(path, |rec| {
        if rec.refused == Some(Refused::Surface) {
            rec.refused = None;
        }
        rec.causes.clear();
    })?;
    Ok(Ok(()))
}
