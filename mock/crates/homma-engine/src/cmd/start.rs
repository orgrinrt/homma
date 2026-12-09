//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start`: what runs when a session begins. Homma's own part comes first, in its order:
//! the record's running mark, the config, the payload and its source, the bind, the surface's
//! three verbs, and the reported misses handed on. Every refusal is written into the record
//! before the exit.

use std::io::IsTerminal;
use std::path::Path;

use anyhow::{Context, Result};
use homma_api::Workspace;
use homma_core::Config;

use crate::cli::LineFormat;
use crate::cmd::seat::RecordedStep;
use crate::cmd::{Outcome, seat, surface};

mod ask;
mod field;
mod held;
mod miss;
mod payload;
mod plan;
mod program;
mod prompt;
mod record;
mod repos;
mod role;
mod run;
mod show;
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
pub fn start(cfg: &Config, manifest: &Path, ws: &Workspace) -> Result<Outcome> {
    let path = record::path(&cfg.workspace.path)?;
    let mut rec = Record::read(&path)?.unwrap_or_default();
    // The first write of a start, added to the record as it stands.
    rec.running = true;
    rec.write(&path)?;
    let done = work(cfg, manifest, ws, &path, rec);
    if done.is_err() {
        // A start that fails to go on is not at work.
        let mut rec = Record::read(&path)?.unwrap_or_default();
        rec.running = false;
        rec.write(&path)?;
    }
    done
}

/// The record `rec` written with the start's work ended, and the exit `code`.
fn end(path: &Path, mut rec: Record, code: u8) -> Result<Outcome> {
    rec.running = false;
    rec.write(path)?;
    Ok(Outcome::Exit(code))
}

/// A refusal at `place`: written into the record, and the exit 1.
fn refuse(path: &Path, mut rec: Record, place: Refused) -> Result<Outcome> {
    rec.refused = Some(place);
    end(path, rec, 1)
}

/// The five things of homma's own part, in their order.
fn work(
    cfg: &Config,
    manifest: &Path,
    ws: &Workspace,
    path: &Path,
    mut rec: Record,
) -> Result<Outcome> {
    // 1. The config.
    if !cfg.layer_errors.is_empty() {
        println!(
            "a layer of the config does not read, so the start is refused: fix it and run the start again"
        );
        for line in &cfg.layer_errors {
            println!("{line}");
        }
        return refuse(path, rec, Refused::Config);
    }
    // The payload, and with it the source.
    let stdin = std::io::stdin();
    let terminal = stdin.is_terminal();
    let source = match payload::source(&cfg.start, &mut stdin.lock(), terminal) {
        Ok(source) => source,
        Err(line) => {
            println!("{line}");
            return refuse(path, rec, Refused::Payload);
        },
    };
    // 2. The bind, or the binding there is.
    let binds = payload::binds(&cfg.start, source.as_deref());
    if binds {
        rec = Record {
            running: true,
            ..Record::default()
        };
    }
    rec.sources.extend(source.clone());
    rec.write(path)?;
    if binds {
        // The option, the variable and the key come first, a person at a terminal after them.
        let bound = match ask::role(cfg, manifest, ws, terminal)? {
            Some(role) => role::define(cfg, manifest, ws, &role)?,
            None => seat::bind(cfg, manifest, ws, None)?,
        };
        if !matches!(bound, Outcome::Ok) {
            return refuse(path, rec, Refused::Bind);
        }
    }
    let rec = match checked_surface(cfg, manifest, path, rec)? {
        Ok(rec) => rec,
        Err(stopped) => return Ok(stopped),
    };
    // 5. The steps of the bound seat.
    steps(cfg, manifest, path, rec, binds, source.as_deref())
}

/// Parts 3 and 4 of homma's own part: the surface's three verbs for the bound seat, and the
/// reported misses handed on once by their ids. The record, or the exit of a start a stopping miss
/// stopped, its record written.
fn checked_surface(
    cfg: &Config,
    manifest: &Path,
    path: &Path,
    mut rec: Record,
) -> Result<Result<Record, Outcome>> {
    // 3. The surface's three verbs for the bound seat.
    let mut out = surface::Printer::new(LineFormat::Text);
    surface::write(cfg, manifest, &mut out)?;
    let checked = surface::check(cfg, manifest, &mut out)?;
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
    let misses = miss::reported(out.lines());
    let stop = out
        .lines()
        .iter()
        .map(ToString::to_string)
        .find(|l| l.starts_with("set "));
    out.print()?;
    if let (Outcome::Exit(2), Some(line)) = (&checked, stop) {
        rec.stopped = Some(Stopped {
            line,
            step: None,
        });
        return Ok(Err(end(path, rec, 2)?));
    }
    // 4. The reported misses, handed on once by their ids.
    for line in miss::hand_on(cfg, &cfg.start, &misses)? {
        println!("{line}");
    }
    Ok(Ok(rec))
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
/// nothing started in a process of their own.
fn steps(
    cfg: &Config,
    manifest: &Path,
    path: &Path,
    mut rec: Record,
    binds: bool,
    source: Option<&str>,
) -> Result<Outcome> {
    let Some(bound) = seat::bound_record(&cfg.workspace.path)? else {
        // A session with no binding has no step.
        rec.running = false;
        rec.write(path)?;
        return Ok(Outcome::Ok);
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
    // The process of the steps is also owed where the seat needs repositories to be had: what no
    // step names is cloned after the steps, and in a seat that asks a prompt for a field only once
    // a prompt is accepted.
    let owed = !seat.reads.is_empty() && (seat.prompt_fields.is_empty() || rec.accepted);
    rec.running = !ids.is_empty() || owed;
    rec.write(path)?;
    if rec.running {
        spawn(manifest, &ids)?;
        println!("the steps of the start run: wait for them with `homma start wait`");
    }
    Ok(Outcome::Ok)
}

/// `homma start run <ids>` called in a process of its own, left to run when this one ends.
fn spawn(manifest: &Path, ids: &[String]) -> Result<()> {
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};
    let exe = std::env::current_exe().context("the engine's own path")?;
    Command::new(exe)
        .arg("--config")
        .arg(manifest)
        .args(["start", "run"])
        .args(ids)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .context("starting the process of the steps")?;
    Ok(())
}
