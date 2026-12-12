//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start`: what runs when a session begins. Homma's own part comes first, in its order:
//! the record's running mark, the config, the payload and its source, the bind, the surface's
//! three verbs, and the reported misses handed on. Every refusal is written into the record
//! before the exit, and so is a failure that ends the start. Each write of the record is a change
//! of the record as it stands under its lock.

use std::collections::BTreeMap;
use std::io::IsTerminal;
use std::path::Path;

use anyhow::{Context, Result};
use homma_core::Config;

use crate::cli::LineFormat;
use crate::cmd::seat::RecordedStep;
use crate::cmd::{Outcome, org, seat, surface};

mod ask;
mod field;
mod held;
mod miss;
pub(crate) mod payload;
mod plan;
mod program;
mod prompt;
mod record;
#[cfg(test)]
mod record_tests;
mod repos;
mod role;
mod run;
mod show;
mod tree;
mod wait;

pub use field::field;
pub use held::held;
pub use plan::plan;
pub use prompt::prompt;
use record::{Outcome as Became, Record, Refused, Step, Stopped};
pub use run::run;
pub use show::show;
pub use wait::wait;

/// `homma start`, its payload on the input.
///
/// # Errors
/// A file of the start or of the surface cannot be read or written.
pub fn start(cfg: &Config, manifest: &Path, option: Option<&str>) -> Result<Outcome> {
    // A start writes nothing in a tree that is not the clone's or a linked worktree of it. The tree
    // is judged once here: its record, its file of misses and the root part 3 writes are this
    // answer. The writers part 3 runs ask git again of that root, each through its own call, the
    // place writer of its git directory, the generation and every ask of a path through
    // `work_tree::locate`, and the binding record of the clone's common directory; each asks of the
    // root or the clone the judge resolved, and each fails closed where git fails or, inside the
    // start, no longer answers a work tree there.
    let Some(tree) = record::judged(&cfg.workspace.path)? else {
        return Ok(Outcome::Ok);
    };
    let path = tree.record();
    // The first write of a start, added to the record as it stands. Everything that can fail in a
    // start, the manifest's catalogue check among it, comes after it, so a failure leaves a stop.
    let unread = Record::begin(&path)?;
    match work(cfg, manifest, &tree, option, unread) {
        Ok(outcome) => Ok(outcome),
        Err(failure) => {
            // A start that fails to go on is not at work, and the failure stays in the record as a
            // stop, so no record that passes is left behind.
            let line = format!("the start failed: {}", one_line(&failure));
            let written = Record::update_replacing(&path, |rec| {
                rec.running = false;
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
    }
}

/// `failure` and what it was caused by, on one line.
fn one_line(failure: &anyhow::Error) -> String {
    format!("{failure:#}")
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join(" ")
}

/// A refusal at `place`: written into the record, and the exit 1.
fn refuse(path: &Path, place: Refused) -> Result<Outcome> {
    Record::update(path, |rec| {
        rec.refused = Some(place);
        rec.running = false;
    })?;
    Ok(Outcome::Exit(1))
}

/// The five things of homma's own part, in their order.
fn work(
    cfg: &Config,
    manifest: &Path,
    tree: &record::Judged,
    option: Option<&str>,
    unread: Option<String>,
) -> Result<Outcome> {
    let path = &tree.record();
    // The manifest's catalogue, checked once the record says the start runs.
    let ws = org::load(manifest)?;
    let ws = &ws;
    // 1. The config.
    if !cfg.layer_errors.is_empty() {
        println!(
            "a layer of the config does not read, so the start is refused: fix it and run the start again"
        );
        for line in &cfg.layer_errors {
            println!("{line}");
        }
        return refuse(path, Refused::Config);
    }
    // The payload, and with it the source.
    let stdin = std::io::stdin();
    let terminal = stdin.is_terminal();
    let source = match payload::source(&cfg.start, &mut stdin.lock(), terminal) {
        Ok(source) => source,
        Err(line) => {
            println!("{line}");
            return refuse(path, Refused::Payload);
        },
    };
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
    Record::update(path, |rec| {
        if binds {
            *rec = Record {
                running: true,
                run: rec.run + 1,
                ..Record::default()
            };
        }
        rec.sources.extend(source.clone());
        if let Some(line) = &lost {
            rec.stopped = Some(Stopped {
                line: line.clone(),
                step: None,
            });
            rec.running = false;
        }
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
    steps(cfg, manifest, path, binds, source.as_deref(), None)
}

/// Parts 3 and 4 of homma's own part: the surface's three verbs for the bound seat, and the
/// reported misses handed on once by their ids. The exit of a start the surface stopped, its
/// record written: a stopping miss stops it with exit 2, and a start that keeps the binding over a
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
    // A verb of the surface that exits 1 has printed its lines and the start goes on: the design
    // gives a start no exit for it, and a session with no binding goes on as one.
    if let (Outcome::Exit(2), Some(line)) = (&checked.outcome, checked.stopping.first()) {
        let line = line.to_string();
        Record::update(path, |rec| {
            rec.stopped = Some(Stopped {
                line,
                step: None,
            });
            rec.running = false;
        })?;
        return Ok(Err(Outcome::Exit(2)));
    }
    // 4. The reported misses, handed on once by their ids.
    for line in miss::hand_on(cfg, &cfg.start, &checked.reported, &judged.filed())? {
        println!("{line}");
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

/// The steps the start names written into the record in the plan's order, and those that wait on
/// nothing started in a process of their own. `prompt` holds the fields of a prompt this start
/// accepts, written into the same change of the record.
fn steps(
    cfg: &Config,
    manifest: &Path,
    path: &Path,
    binds: bool,
    source: Option<&str>,
    prompt: Option<BTreeMap<String, String>>,
) -> Result<Outcome> {
    let bound = seat::bound_record(&cfg.workspace.path)?;
    let spawns = Record::update(path, |rec| {
        if let Some(fields) = prompt {
            rec.accepted = true;
            rec.fields = fields;
        }
        let Some(bound) = &bound else {
            // A session with no binding has no step.
            rec.running = rec.unfinished();
            return None;
        };
        let seat = &bound.composed;
        rec.reads.clone_from(&seat.reads);
        rec.pushes.clone_from(&seat.pushes);
        let mut ids = Vec::new();
        for step in seat.plan.iter().filter(|s| selected(s, binds, source)) {
            let held = step.waits_on_prompt && !rec.accepted;
            rec.absorb(Step::of(
                &step.id,
                if held { Became::Waits } else { Became::Pending },
            ));
            if !held {
                ids.push(step.id.clone());
            }
        }
        // The process of the steps is also owed where the seat needs repositories to be had: what
        // no step names is cloned after the steps, and in a seat that asks a prompt for a field
        // only once a prompt is accepted.
        let owed = !seat.reads.is_empty() && (seat.prompt_fields.is_empty() || rec.accepted);
        let spawn = !ids.is_empty() || owed;
        // The mark stays while a step of the record is pending or running, which another process
        // of the steps may hold.
        rec.running = spawn || rec.unfinished();
        spawn.then_some(ids)
    })?;
    if let Some(ids) = spawns {
        spawn(manifest, &ids)?;
        println!("the steps of the start run: wait for them with `homma start wait`");
    }
    Ok(Outcome::Ok)
}

/// `homma start run <ids>` called in a process of its own, left to run when this one ends.
fn spawn(manifest: &Path, ids: &[String]) -> Result<()> {
    use std::process::{Command, Stdio};
    let exe = std::env::current_exe().context("the engine's own path")?;
    let mut command = Command::new(exe);
    command
        .arg("--config")
        .arg(manifest)
        .args(["start", "run"])
        .args(ids)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // Where the platform has process groups the process leads its own, so a signal to the start's
    // group does not reach the steps; elsewhere it is a child like any other.
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    command
        .spawn()
        .context("starting the process of the steps")?;
    Ok(())
}
