//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a verb answers from the binding record of the bound seat.

use std::path::Path;

use anyhow::{Context, Result};
use homma_api::Workspace;
use homma_core::Config;
use homma_org::seats::{self, Rows};
use homma_org::surface_keys::{Said, Shown};

use super::compose::of_role;
use super::record::RecordedSeat;
use super::source::source;
use super::{Recorded, digest, lines, record_path, say};
use crate::cmd::Outcome;

/// The refusal of a binding record that does not read, whose line names the repair: a start that
/// binds writes it again. A start that keeps the binding meets it at the surface and is refused by
/// it, which it tells from any other failure by this type.
#[derive(Debug)]
pub(crate) struct RecordUnread(String);

impl RecordUnread {
    /// The refusal saying `line`.
    pub(crate) fn says(line: String) -> anyhow::Error {
        anyhow::Error::new(Self(line))
    }
}

impl std::fmt::Display for RecordUnread {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for RecordUnread {}

/// The binding record of the clone at `root`, where a start wrote one.
pub(crate) fn bound_record(root: &Path) -> Result<Option<Recorded>> {
    Ok(read_record(root)?.map(|(record, _)| record))
}

/// The binding record of the clone at `root` with the text it was read from, read once, so what a
/// caller digests and what it lays are the same bytes.
pub(crate) fn read_record(root: &Path) -> Result<Option<(Recorded, String)>> {
    let path = record_path(root)?;
    match std::fs::read_to_string(&path) {
        // Refused by its path and the line and column of the first fault, never
        // by the reader's message, which quotes the record's text.
        Ok(text) => {
            toml::from_str(&text)
                .map(|r| Some((r, text.clone())))
                .map_err(|fault| {
                    match seats::fault_in(&text, &fault) {
                        Some((line, column)) => {
                            RecordUnread::says(format!(
                                "the binding record {}:{line}:{column} does not read; a start that \
                             binds writes it again",
                                path.display()
                            ))
                        },
                        None => {
                            RecordUnread::says(format!(
                                "the binding record {} does not read; a start that binds writes it \
                             again",
                                path.display()
                            ))
                        },
                    }
                })
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}

/// Whether the rows at the head now compose the bound seat as the record
/// holds it. The digest of the files is taken first: where it equals the
/// record's, nothing is composed. Rows that do not load or do not compose
/// are otherwise.
fn composes_as_recorded(
    cfg: &Config,
    rows: Option<&Rows>,
    ws: &Workspace,
    record: &Recorded,
) -> bool {
    let lists: Vec<String> = cfg.surface.lists.values().cloned().collect();
    if rows
        .and_then(|rows| digest(&cfg.workspace.path, rows, &lists).ok())
        .is_some_and(|now| now == record.digest)
    {
        return true;
    }
    rows.and_then(|rows| of_role(rows, ws, record.role.as_str()).ok())
        .and_then(|now| RecordedSeat::of_seat(&now).ok())
        .is_some_and(|now| now.same_as(&record.composed))
}

/// The rows as they now are, where they load.
pub(crate) fn rows_now(cfg: &Config, manifest: &Path) -> Option<Rows> {
    source(cfg, manifest)
        .ok()
        .and_then(|src| seats::load(&src.content).ok())
}

/// Whether a verb answering from `record` prints its one line: the digest of
/// the files as they now are taken first, and the seat composed again only
/// where it differs, so the line is printed only where the rows now compose
/// the bound seat otherwise.
///
/// # Errors
/// The manifest's catalogue does not read.
pub(crate) fn otherwise(cfg: &Config, manifest: &Path, record: &Recorded) -> Result<bool> {
    let ws = crate::cmd::org::load(manifest)?;
    let rows = rows_now(cfg, manifest);
    Ok(!composes_as_recorded(cfg, rows.as_ref(), &ws, record))
}

/// The line a verb answering from the record prints where the rows now
/// compose its seat otherwise.
pub(crate) const OTHERWISE: &str = homma_org::surface_keys::Said::ROWS_COMPOSE_OTHERWISE.as_str();

/// `homma seat may-dispatch <class>`: answered from the binding record alone,
/// each seat, role and class named by the row it answers in the rows as they
/// now are.
pub fn may_dispatch(cfg: &Config, manifest: &Path, ws: &Workspace, class: &str) -> Result<Outcome> {
    let Some(record) = bound_record(&cfg.workspace.path)? else {
        return Ok(say(&[
            Shown::line().said(Said::NO_SEAT_IS_BOUND_SO_NO_CLASS_MAY_BE_DISPATCHED)
        ]));
    };
    let rows = rows_now(cfg, manifest);
    if !composes_as_recorded(cfg, rows.as_ref(), ws, &record) {
        println!("{OTHERWISE}");
    }
    let rows = rows.unwrap_or_default();
    if crate::cmd::surface::home_moved(cfg)? {
        println!(
            "{}",
            homma_org::surface_keys::Said::HOME_IS_ANOTHER_SEAT_S.as_str()
        );
    }
    let may: Vec<&str> = record
        .composed
        .dispatches
        .allowed
        .keys()
        .map(String::as_str)
        .collect();
    if may.contains(&class) {
        println!("{}", lines::may(&rows, &record, class));
        return Ok(Outcome::Ok);
    }
    Ok(say(&[lines::may_not(&rows, &record, class, &may)]))
}
