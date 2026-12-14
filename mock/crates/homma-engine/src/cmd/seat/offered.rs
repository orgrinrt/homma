//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat offered`: the verbs a seat is offered, one meaning.
//!
//! A verb is offered where a tool row the seat's classes give names it and no deny line of the seat
//! matches the verb's command, the line matched by `homma-org`'s one matcher against the command's
//! text whole. The bound seat is answered from the binding record, which fixes the set; a seat or a
//! role named is composed from the checked-out head, and nothing is written.

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::Result;
use homma_api::Workspace;
use homma_core::Config;
use homma_org::seats::{Offered, Rows};
use serde::Serialize;

use super::compose::{composed, of_role};
use super::{OTHERWISE, bound_record, otherwise};
use crate::cli::LineFormat;
use crate::cmd::Outcome;

/// One verb as printed: the tool row's id, its verb and its reach, and for a verb taken off the id
/// of the denial whose line matched.
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Printed {
    /// The tool row's id.
    pub id:        String,
    /// The words after `homma` that run it.
    pub verb:      String,
    /// `host` or `workspace`.
    pub reach:     String,
    /// The denial whose line took the verb off; only in the listing of `--denied`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub denied_by: Option<String>,
}

/// One line on standard error and exit 1: the verb could not read what it needs.
fn unread(line: &str) -> Outcome {
    eprintln!("{line}");
    Outcome::Exit(1)
}

/// The listing printed on standard output: a line a verb, its fields apart by a tab, or one JSON
/// array of the same.
fn print(listing: &[Printed], format: LineFormat) -> Result<()> {
    match format {
        LineFormat::Json => {
            println!("{}", serde_json::to_string_pretty(listing)?);
        },
        LineFormat::Text => {
            for p in listing {
                match &p.denied_by {
                    Some(by) => println!("{}\t{}\t{}\t{by}", p.id, p.verb, p.reach),
                    None => println!("{}\t{}\t{}", p.id, p.verb, p.reach),
                }
            }
        },
    }
    Ok(())
}

/// The listing of `offered`: the verbs it is offered, or with `denied` the verbs taken off.
fn listing(offered: &Offered<'_>, denied: bool) -> Vec<Printed> {
    let printed = |t: &homma_org::seats::ToolRow, by: Option<&str>| {
        Printed {
            id:        t.id.clone(),
            verb:      t.verb.join(" "),
            reach:     t.reach.as_str().to_string(),
            denied_by: by.map(str::to_string),
        }
    };
    if denied {
        offered
            .taken
            .iter()
            .map(|(t, by)| printed(t, Some(by)))
            .collect()
    } else {
        offered.offered.iter().map(|t| printed(t, None)).collect()
    }
}

/// `homma seat offered [<id>] [--denied] [--format json]`. With no id the bound seat from the
/// binding record; with a seat's or a role's id that seat composed from the checked-out head, and
/// nothing written. With no seat bound it says so in one line on standard error and prints the
/// listing of nothing, exit 0; a record that does not read, and a key the verb needs unset, are one
/// line on standard error and exit 1.
///
/// # Errors
/// The manifest's catalogue does not read, or git cannot be asked.
pub fn offered(
    cfg: &Config,
    manifest: &Path,
    ws: &Workspace,
    id: Option<&str>,
    denied: bool,
    format: LineFormat,
) -> Result<Outcome> {
    let Some(shell) = cfg.start.shell_tool.as_deref() else {
        return Ok(unread(
            "`[start] shell_tool` is unset, so no line of a deny rule can be matched against a verb",
        ));
    };
    let Some(id) = id else {
        let record = match bound_record(&cfg.workspace.path) {
            Ok(Some(record)) => record,
            Ok(None) => {
                eprintln!(
                    "{}",
                    homma_org::surface_keys::Said::NO_SEAT_IS_BOUND_SO_NOTHING_IS_OFFERED.as_str()
                );
                print(&[], format)?;
                return Ok(Outcome::Ok);
            },
            Err(refused) => return Ok(unread(&format!("{refused:#}"))),
        };
        let rows = match record.rows(cfg) {
            Ok(rows) => rows,
            Err(refused) => return Ok(unread(&format!("{refused:#}"))),
        };
        if otherwise(cfg, manifest, &record)? {
            eprintln!("{OTHERWISE}");
        }
        let tools: BTreeSet<&str> = rows.tools().keys().map(String::as_str).collect();
        let denials: BTreeSet<&str> = rows.denials().keys().map(String::as_str).collect();
        let got = rows.offered(&tools, &denials, shell, |line| record.calls().denies(line));
        print(&listing(&got, denied), format)?;
        return Ok(Outcome::Ok);
    };
    let (rows, seats) = match composed(cfg, manifest, ws, &[id.to_string()])? {
        Ok(c) => c,
        Err(refused) => {
            for line in refused {
                eprintln!("{line}");
            }
            return Ok(Outcome::Exit(1));
        },
    };
    let seat = match seats.into_iter().find(|s| s.row_id().as_str() == id) {
        Some(seat) => seat,
        None => {
            match of_role(&rows, ws, id) {
                Ok(seat) => seat,
                Err(refused) => {
                    for line in refused {
                        eprintln!("{line}");
                    }
                    return Ok(Outcome::Exit(1));
                },
            }
        },
    };
    let held = |pick: fn(&homma_org::seats::ClassRow) -> &Vec<String>, rows: &Rows| {
        seat.classes()
            .iter()
            .filter_map(|c| rows.classes().get(c.as_str()))
            .flat_map(|c| pick(c).iter().cloned())
            .collect::<BTreeSet<String>>()
    };
    let (tools, denials) = (held(|c| &c.tools, &rows), held(|c| &c.denies, &rows));
    let tools: BTreeSet<&str> = tools.iter().map(String::as_str).collect();
    let denials: BTreeSet<&str> = denials.iter().map(String::as_str).collect();
    let got = rows.offered(&tools, &denials, shell, |line| {
        seat.calls().denied.contains_key(line)
    });
    print(&listing(&got, denied), format)?;
    Ok(Outcome::Ok)
}
