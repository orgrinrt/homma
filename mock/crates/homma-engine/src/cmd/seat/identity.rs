//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat identity`: who a session posts as. The identity is the bound seat's, read from the
//! binding record as the bind resolved it and never resolved again, and from nothing a session
//! writes for itself. With `--address` the entry's agent address is printed with the mark of the
//! session after a plus, the mark being the session's id the tree's own start record holds.

use std::path::Path;

use anyhow::Result;
use homma_core::Config;
use homma_org::catalogue::{handle_fault, tagged};
use homma_org::surface_keys::Said;

use super::{OTHERWISE, bound_record, lines, otherwise, rows_now};
use crate::cmd::Outcome;

/// One line on standard error and exit 1: the verb has nothing to post under.
fn refused(line: &str) -> Outcome {
    eprintln!("{line}");
    Outcome::Exit(1)
}

/// `homma seat identity [--address]`, answered from the bound seat's record alone.
///
/// The handle of the identity of the bound seat on standard output, exit 0; with `address` the
/// entry's agent address, marked with the session's id the tree's start record holds where it holds
/// one the catalogue reads as a handle, and where it holds none, or one it does not read so, the
/// address with no mark and one line on standard error saying so, exit 0. One line on standard
/// error and exit 1 where no seat is bound, where the bound seat names no identity, a seat formed of
/// a role's classes among them, where `address` is asked of an entry that holds none, and where the
/// binding record does not read. The line that the rows now compose the seat otherwise is one on
/// standard error beside an answer.
///
/// # Errors
/// The manifest's catalogue does not read.
pub fn identity(
    cfg: &Config,
    manifest: &Path,
    dir: Option<&Path>,
    address: bool,
) -> Result<Outcome> {
    let record = match bound_record(&cfg.workspace.path) {
        Ok(Some(record)) => record,
        Ok(None) => {
            return Ok(refused(
                Said::NO_SEAT_IS_BOUND_SO_NO_IDENTITY_IS_POSTED.as_str(),
            ));
        },
        Err(unread) => return Ok(refused(&format!("{unread:#}"))),
    };
    if let Err(unread) = record.rows(cfg) {
        return Ok(refused(&format!("{unread:#}")));
    }
    let rows = rows_now(cfg, manifest).unwrap_or_default();
    let Some(held) = &record.composed.identity else {
        return Ok(refused(&lines::no_identity(&rows, &record).to_string()));
    };
    let said = if address {
        let Some(base) = &held.address else {
            return Ok(refused(&lines::no_address(&rows, &record).to_string()));
        };
        // An id the catalogue would not take as a handle makes no address: it is read as no id.
        match crate::cmd::start::recorded_session(cfg, dir).filter(|id| handle_fault(id).is_none())
        {
            Some(mark) => tagged(base, &mark),
            None => {
                eprintln!(
                    "{}",
                    Said::NO_SESSION_S_ID_IS_RECORDED_SO_THE_ADDRESS_HAS_NO_MARK.as_str()
                );
                base.clone()
            },
        }
    } else {
        held.handle.clone()
    };
    if otherwise(cfg, manifest, &record)? {
        eprintln!("{OTHERWISE}");
    }
    println!("{said}");
    Ok(Outcome::Ok)
}
