//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start`: what runs when a session begins. Its first write adds its source to the record,
//! and it then takes the tree's start lock, under which homma's own part comes, in its order: the
//! config, the payload, the bind, the surface's three verbs, and the reported misses handed on;
//! then its steps are written and handed on to a process of the steps. Every refusal is written
//! into the record before the exit, and so is a failure that ends the start. Each write of the
//! record is a change of the record as it stands under its lock.

use std::collections::BTreeMap;
use std::io::IsTerminal;
use std::path::Path;

use anyhow::Result;
use homma_core::Config;

use crate::cli::LineFormat;
use crate::cmd::seat::RecordedStep;
use crate::cmd::{Outcome, org, seat, surface};

mod ask;
mod ended;
mod field;
mod filing;
mod found;
mod hand;
mod held;
mod inside;
mod locks;
mod miss;
mod pass;
mod passed;
pub(crate) mod payload;
mod plan;
mod planted;
mod program;
mod programs;
mod prompt;
mod reach;
mod record;
#[cfg(test)]
mod record_tests;
mod rehearse;
mod removal;
mod removed;
mod reported;
mod repos;
mod role;
mod run;
mod show;
mod tree;
mod wait;

pub use field::field;
pub use found::found;
pub use held::held;
pub use plan::plan;
pub use prompt::prompt;
pub(crate) use record::recorded_session;
use record::{Outcome as Became, Record, Refused, Step, Stopped};
pub use rehearse::rehearse;
pub use removal::removal;
pub use run::run;
pub use show::show;
pub use wait::wait;

/// `homma start`, its payload on the input.
///
/// # Errors
/// A file of the start or of the surface cannot be read or written.
pub fn start(
    cfg: &Config,
    manifest: &Path,
    dir: Option<&Path>,
    option: Option<&str>,
) -> Result<Outcome> {
    // A start writes nothing in a tree that is not the clone's or a linked worktree of it. The tree
    // is judged once here: its record, its file of misses and the root part 3 writes are this
    // answer. The writers part 3 runs ask git again of that root, each through its own call, the
    // place writer of its git directory, the generation and every ask of a path through
    // `work_tree::locate`, and the binding record of the clone's common directory; each asks of the
    // root or the clone the judge resolved, and each fails closed where git fails or, inside the
    // start, no longer answers a work tree there.
    let Some(tree) = record::judged(cfg, dir)? else {
        return Ok(Outcome::Ok);
    };
    // A start from inside the steps of its own tree is refused before it writes anything.
    if let Some(refused) = inside::refused(&tree) {
        return Ok(refused);
    }
    let path = tree.record();
    // The payload is read before the first write where the config reads, so that write adds the
    // start's source; a refusal of either is written under the start lock, as every refusal is.
    let stdin = std::io::stdin();
    let terminal = stdin.is_terminal();
    let read = cfg
        .layer_errors
        .is_empty()
        .then(|| payload::read(&cfg.start, &mut stdin.lock(), terminal));
    let own = read
        .as_ref()
        .and_then(|r| r.as_ref().ok())
        .and_then(|p| p.source.clone());
    let token = record::token();
    // The first write of a start: its source added to the record as it stands, and nothing else,
    // before it takes the start lock, so a start ended while it waits there leaves its source. Every
    // thing that can fail in a start, the manifest's catalogue check among it, comes after it, so a
    // failure leaves a stop.
    let unread = Record::begin(&path, &token, own.as_deref())?;
    let mut held = Some(locks::Locks::of(&tree).start()?);
    let started = Started {
        tree: &tree,
        token: &token,
        terminal,
    };
    let outcome = match work(cfg, manifest, &started, option, unread, read, &mut held) {
        Ok(outcome) => Ok(outcome),
        Err(failure) => {
            // A start that fails to go on leaves the failure in the record as a stop, so no record
            // that passes is left behind.
            let line = format!("the start failed: {}", one_line(&failure));
            let written = Record::update_replacing(&path, |rec| {
                rec.holds(&token);
                rec.stopped = Some(Stopped {
                    line,
                    step: None,
                });
            });
            match written {
                Ok(()) => Err(failure),
                Err(e) => Err(failure.context(format!("and the record could not say so: {e:#}"))),
            }
        },
    };
    // The start lock is let go here at the latest, after the last write of the start.
    drop(held);
    outcome
}

/// A start under way: the tree it judged, the token of its entry while it waited on the start
/// lock, and whether its input is a terminal.
struct Started<'a> {
    tree:     &'a record::Judged,
    token:    &'a str,
    terminal: bool,
}

/// `failure` and what it was caused by, on one line.
fn one_line(failure: &anyhow::Error) -> String {
    format!("{failure:#}")
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join(" ")
}

/// A refusal at `place`: written into the record, and the exit 1. A start refused at the config, the
/// payload or the bind ran no part 3, so the record's list of what the latest start's part 3 named is
/// emptied with it, and no list of an earlier start stays.
fn refuse(path: &Path, place: Refused) -> Result<Outcome> {
    Record::update(path, |rec| {
        rec.refused = Some(place);
        rec.named.clear();
    })?;
    Ok(Outcome::Exit(1))
}

/// The five things of homma's own part, in their order, under the tree's start lock, `held`, which
/// the hand-over of the steps lets go.
fn work(
    cfg: &Config,
    manifest: &Path,
    started: &Started<'_>,
    option: Option<&str>,
    unread: Option<String>,
    read: Option<Result<payload::Payload, String>>,
    held: &mut Option<crate::files::Lock>,
) -> Result<Outcome> {
    let tree = started.tree;
    let terminal = started.terminal;
    let path = &tree.record();
    // The manifest's catalogue, checked once the record says a start was made.
    let ws = org::load(manifest)?;
    let ws = &ws;
    // 1. The config.
    let Some(read) = read else {
        println!(
            "a layer of the config does not read, so the start is refused: fix it and run the start again"
        );
        for line in &cfg.layer_errors {
            println!("{line}");
        }
        return refuse(path, Refused::Config);
    };
    // The payload, and with it the source.
    let payload = match read {
        Ok(payload) => payload,
        Err(line) => {
            println!("{line}");
            return refuse(path, Refused::Payload);
        },
    };
    let source = payload.source;
    // 2. The bind, or the binding there is.
    let binds = payload::binds(&cfg.start, source.as_deref());
    // A start that keeps the binding clears nothing in the record, so one that replaced a record
    // that did not read cannot leave a passing one: it stops, and only a start that binds begins
    // afresh.
    let lost = unread.filter(|_| !binds).map(|why| {
        format!(
            "the start record did not read ({why}) and this start keeps the binding, so it stopped: \
             a start that binds begins the record afresh"
        )
    });
    // A start that binds begins the record afresh now that it holds the start lock, keeping the
    // sources of the starts that wait on it; one that keeps the binding wrote its source already.
    // The step that ran as it began is kept for its line.
    let before = Record::update(path, |rec| {
        let running = rec.running_step().map(hand::Running::of);
        if binds {
            rec.afresh(started.token, source.as_deref());
        } else {
            rec.holds(started.token);
        }
        // The session's id the payload carried replaces the one before; a payload lacking it leaves
        // the record's as it was.
        if let Some(id) = &payload.session {
            rec.session = Some(id.clone());
        }
        if let Some(line) = &lost {
            rec.stopped = Some(Stopped {
                line: line.clone(),
                step: None,
            });
        }
        running
    })?;
    if let Some(line) = lost {
        println!("{line}");
        return Ok(Outcome::Exit(2));
    }
    // The binding named by its digest: a bind of the clone from another tree changes the record, and
    // `held` holds this tree until a start here. A start that binds takes it from the bytes its own
    // bind wrote, at the bind; one that keeps the binding takes it of the record as it stands.
    let digest = if binds {
        // The option, the variable and the key come first, a person at a terminal after them.
        let (bound, digest) = match ask::role(cfg, manifest, ws, terminal, option)? {
            Some(role) => role::define(cfg, manifest, ws, &role)?,
            None => seat::bind_written(cfg, manifest, ws, option)?,
        };
        if !matches!(bound, Outcome::Ok) {
            return refuse(path, Refused::Bind);
        }
        digest
    } else {
        record::binding_digest(&cfg.workspace.path)?
    };
    Record::update(path, |rec| rec.binding = digest)?;
    if let Err(stopped) = checked_surface(cfg, manifest, tree)? {
        return Ok(stopped);
    }
    // 5. The steps of the bound seat.
    let outcome = steps(
        cfg,
        manifest,
        &Owed {
            tree,
            binds,
            source: source.as_deref(),
            prompt: None,
            before,
        },
        held,
    )?;
    // A start that keeps the binding, a compaction's among them, prints the reported lines no prompt
    // printed, and marks them so, where it exits 0.
    if !binds && matches!(outcome, Outcome::Ok) {
        for line in reported::take(path)? {
            println!("{line}");
        }
    }
    Ok(outcome)
}

/// Parts 3 and 4 of homma's own part: the surface's three verbs for the bound seat, and the
/// reported misses and the drifts handed on once by their kinds, the record's list of what part 3
/// named replaced. The exit of a start the surface stopped, its record written: a stopping miss
/// or a drift that stops stops it with exit 2, and a start that keeps the binding over a
/// binding record that does not read meets that refusal at the surface and is refused with exit 1.
fn checked_surface(
    cfg: &Config,
    manifest: &Path,
    judged: &record::Judged,
) -> Result<Result<(), Outcome>> {
    // 3. What the tree is given, in the order of the section on the tree's own files; a refusal
    // of any of its steps is a refusal at the surface. The tree is the one the start runs in, which
    // is the clone's own in the common case and a linked worktree of it where the session is in one.
    let path = &judged.record();
    let mut tree_cfg = cfg.clone();
    tree_cfg.workspace.path = judged.root().to_path_buf();
    let mut out = surface::Printer::new(LineFormat::Text);
    if let Err(refused) = tree::lay(&tree_cfg, manifest, path, &mut out)? {
        // A start refused before the check named nothing, so the list of the latest start is empty.
        Record::update(path, |rec| rec.named.clear())?;
        return Ok(Err(refused));
    }
    let checked = surface::checked(&tree_cfg, manifest, &mut out)?;
    match miss::host_version(cfg) {
        Some(host) => {
            if let Some(line) = surface::note_host(cfg, &host) {
                out.line(line);
            }
        },
        None if cfg.start.host_version.is_none() => {
            println!(
                "`[start] host_version` is unset, so no host version is handed to the check of the \
                 vendor's keys"
            );
        },
        None => {
            println!("the program `[start] host_version` names gave no version, so none is handed");
        },
    }
    out.print()?;
    // The record's list is what this start's own part 3 named, whatever it did after.
    let named: Vec<String> = checked
        .missed
        .iter()
        .cloned()
        .chain(
            checked
                .drifts
                .iter()
                .map(|d| filing::drift_kind(&d.row, d.place)),
        )
        .collect();
    // A verb of the surface that exits 1 has printed its lines and the start goes on: the design
    // gives a start no exit for it, and a session with no binding goes on as one.
    let stopped = match (&checked.outcome, checked.stopping.first()) {
        (Outcome::Exit(2), Some(line)) => Some(line.to_string()),
        _ => None,
    };
    let stops = stopped.is_some();
    Record::update(path, |rec| {
        rec.named = named;
        if let Some(line) = stopped {
            rec.stopped = Some(Stopped {
                line,
                step: None,
            });
        }
    })?;
    if stops {
        return Ok(Err(Outcome::Exit(2)));
    }
    // 4. The failures kept owed, then each reported miss, handed on once by their kinds under one
    // budget; a miss no longer reported is a kind that passed, where the check read its rows.
    if cfg.start.file.is_some() {
        let files = filing::Files::of(judged);
        let read = matches!(checked.outcome, Outcome::Ok);
        let seen = filing::of_check(&files, &checked.reported, &checked.drifts, read)?;
        let hand = filing::Hand {
            start: &cfg.start,
            root:  &cfg.workspace.path,
            files: &files,
        };
        for line in filing::hand_on(&hand, seen)? {
            println!("{line}");
        }
    }
    Ok(Ok(()))
}

/// Whether a step of the plan is one this start runs: one with no `when` at a start that binds,
/// and one whose `when` names the start's source.
fn selected(step: &RecordedStep, binds: bool, source: Option<&str>) -> bool {
    if step.when.is_empty() {
        binds
    } else {
        source.is_some_and(|s| step.when.iter().any(|w| w == s))
    }
}

/// What a start or a prompt owes the steps: the tree, whether it binds, its source, the fields of a
/// prompt it accepts, written into the same change of the record, and the step that ran as it
/// began, for its line.
struct Owed<'a> {
    tree:   &'a record::Judged,
    binds:  bool,
    source: Option<&'a str>,
    prompt: Option<BTreeMap<String, String>>,
    before: Option<hand::Running>,
}

/// The steps the start names written into the record in the plan's order, under the tree's start
/// lock `held`, and handed on to a process of the steps, the start lock let go only after.
fn steps(
    cfg: &Config,
    manifest: &Path,
    owed: &Owed<'_>,
    held: &mut Option<crate::files::Lock>,
) -> Result<Outcome> {
    let path = &owed.tree.record();
    let bound = seat::bound_record(&cfg.workspace.path)?;
    let locks = locks::Locks::of(owed.tree);
    // Holding the start lock, a start that keeps the binding finds no process of the tree's steps
    // where the queue lock and the run lock are free: steps the record owes then were left by a run
    // whose process ended, and stay owed until a start binds.
    let none_runs = !owed.binds && {
        let probe = locks.probe()?;
        !(probe.queue || probe.run)
    };
    let (hands, ended) = Record::update(path, |rec| {
        let ended = none_runs.then(|| rec.left_by_an_ended_run()).flatten();
        if let Some(fields) = owed.prompt.clone() {
            rec.accepted = true;
            rec.fields = fields;
        }
        // A session with no binding has no step.
        let Some(bound) = &bound else {
            return (false, ended);
        };
        let seat = &bound.composed;
        rec.reads.clone_from(&seat.reads);
        rec.pushes.clone_from(&seat.pushes);
        let mut pending = false;
        // A start that binds, or the prompt that binds, runs the seat's removals before its first
        // step; one that keeps the binding runs none.
        if owed.binds {
            rec.kept = seat.removals_kept();
            for id in seat.removals_run() {
                if rec.removal_mut(&id).is_none() {
                    rec.removals.push(removed::Removal::pending(&id));
                    pending = true;
                }
            }
            // The listing of what is found under the roots runs after the removals, as one more
            // child under `[start] found_seconds`; with that key unset nothing is listed and the
            // record says so. With no root no removal runs and nothing is listed.
            let roots = cfg
                .start
                .removal_roots
                .as_ref()
                .is_some_and(|r| !r.is_empty());
            if roots && rec.found.is_none() && rec.unlisted.is_none() {
                if cfg.start.found_seconds.is_some() {
                    rec.found = Some(removed::Found::pending());
                    pending = true;
                } else {
                    rec.unlisted = Some(removed::UNLISTED.to_string());
                }
            }
        }
        for step in seat
            .plan
            .iter()
            .filter(|s| selected(s, owed.binds, owed.source))
        {
            let waits = step.waits_on_prompt && !rec.accepted;
            rec.absorb(Step::of(
                &step.id,
                if waits { Became::Waits } else { Became::Pending },
            ));
            pending |= !waits;
        }
        // The process of the steps is also owed where the seat needs repositories to be had: what
        // no step names is cloned after the steps, and in a seat that asks a prompt for a field
        // only once a prompt is accepted.
        let hands =
            pending || (!seat.reads.is_empty() && (seat.prompt_fields.is_empty() || rec.accepted));
        (hands, ended)
    })?;
    // One line: that the run before ended, where it did, and how this start's steps run.
    let ended = ended.map(|at| ended::line(&at));
    if hands {
        hand::on(manifest, owed.tree, &locks)?;
        // Handed on: a process holds the queue lock, or one waits there and reads the record once it
        // runs, so the start lock may go.
        *held = None;
        let line = hand::line(owed.tree, &locks, owed.before.as_ref());
        match ended {
            Some(ended) => println!("{ended}; {line}"),
            None => println!("{line}"),
        }
    } else if let Some(ended) = ended {
        println!("{ended}");
    }
    Ok(Outcome::Ok)
}
