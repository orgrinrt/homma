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

use anyhow::Result;
use homma_api::Workspace;
use homma_core::Config;

use crate::cli::LineFormat;
use crate::cmd::{Outcome, seat, surface};

mod miss;
mod payload;
mod program;
mod record;

use record::{Record, Refused, Stopped};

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
    rec.sources.extend(source);
    rec.write(path)?;
    if binds && !matches!(seat::bind(cfg, manifest, ws, None)?, Outcome::Ok) {
        return refuse(path, rec, Refused::Bind);
    }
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
        return end(path, rec, 2);
    }
    // 4. The reported misses, handed on once by their ids.
    for line in miss::hand_on(cfg, &cfg.start, &misses)? {
        println!("{line}");
    }
    // 5. The steps of the bound seat are part 4's.
    rec.running = false;
    rec.write(path)?;
    Ok(Outcome::Ok)
}
