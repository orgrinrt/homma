//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Composing the seats of the head and writing nothing: `homma seat check` and what a verb reads
//! of a role.

use std::path::Path;

use anyhow::Result;
use homma_api::Workspace;
use homma_api::session::RoleName;
use homma_core::Config;
use homma_org::seats::{self, ComposedSeat, RoleTarget, Rows, SeatOf};

use super::source::{layer_lines, layers_checked, rows_at_head, source};
use super::{lines, say};
use crate::cmd::{Outcome, tools};

/// Why the seat of a role was not composed.
pub(crate) enum Composing {
    /// No role row answers the name, the lines naming the roles there are.
    NoRole(Vec<String>),
    /// A bind of it would be refused, with these lines.
    Refused(Vec<String>),
}

/// The rows read and the seats composed from them, or the lines refusing the rows, the tool rows
/// or the composing.
pub(crate) type Composition = Result<(Rows, Vec<ComposedSeat>), Vec<String>>;

/// The seat the role `role` gives, composed as a bind composes it and nothing written: the
/// layers, the rows at the head and the check.
///
/// # Errors
/// A file cannot be read or git cannot be asked.
pub(crate) fn composing(
    cfg: &Config,
    manifest: &Path,
    ws: &Workspace,
    role: &str,
) -> Result<Result<ComposedSeat, Composing>> {
    let strings = |lines: Vec<seats::Refusal>| lines.iter().map(ToString::to_string).collect();
    if !cfg.layer_errors.is_empty() {
        return Ok(Err(Composing::Refused(layer_lines(cfg))));
    }
    let src = match layers_checked(cfg, manifest)? {
        Ok(src) => src,
        Err(refused) => return Ok(Err(Composing::Refused(strings(refused)))),
    };
    let rows = match rows_at_head(cfg, &src)? {
        Ok(rows) => rows,
        Err(refused) => return Ok(Err(Composing::Refused(strings(refused)))),
    };
    if RoleName::new(role)
        .ok()
        .and_then(|r| rows.roles().get(r.as_str()))
        .is_none()
    {
        return Ok(Err(Composing::NoRole(vec![
            lines::no_role(&rows).to_string(),
        ])));
    }
    let owed = tool_rows(manifest, &rows, false);
    if !owed.is_empty() {
        return Ok(Err(Composing::Refused(owed)));
    }
    Ok(of_role(&rows, ws, role).map_err(Composing::Refused))
}

/// The ids of the role rows at the head, none where the layers or the rows do not read.
///
/// # Errors
/// A file cannot be read or git cannot be asked.
pub(crate) fn role_ids(cfg: &Config, manifest: &Path) -> Result<Option<Vec<String>>> {
    let Ok(src) = layers_checked(cfg, manifest)? else {
        return Ok(None);
    };
    Ok(rows_at_head(cfg, &src)?
        .ok()
        .map(|rows| rows.roles().keys().cloned().collect()))
}

/// `homma seat check [<seat or role>...]`: compose every seat and every role
/// naming classes, or those named, and write nothing. One line a refusal and
/// exit 1, or nothing and exit 0.
pub fn check(cfg: &Config, manifest: &Path, ws: &Workspace, names: &[String]) -> Result<Outcome> {
    Ok(match composed(cfg, manifest, ws, names)? {
        Ok(_) => Outcome::Ok,
        Err(lines) => say(&lines),
    })
}

/// The seats and roles `check` composes, or those `names`, with the rows they were composed from;
/// otherwise every line refusing the rows, the tool rows or the composing.
pub(crate) fn composed(
    cfg: &Config,
    manifest: &Path,
    ws: &Workspace,
    names: &[String],
) -> Result<Composition> {
    let src = source(cfg, manifest)?;
    let rows = match seats::load(&src.content) {
        Ok(rows) => rows,
        Err(refused) => return Ok(Err(refused.iter().map(ToString::to_string).collect())),
    };
    let mut lines = tool_rows(manifest, &rows, true);
    // The agent corpus is read where `homma agents` reads it, and a class naming a template it does
    // not hold is refused here, before anything is composed from it.
    match crate::cmd::agents::held(cfg) {
        Ok(held) => {
            let held: Vec<&str> = held.iter().map(String::as_str).collect();
            lines.extend(
                seats::unauthored(&rows, &held)
                    .iter()
                    .map(ToString::to_string),
            );
        },
        Err(unread) => lines.push(format!("{unread:#}")),
    }
    match seats::check(&rows, ws, names) {
        Ok(seats) if lines.is_empty() => return Ok(Ok((rows, seats))),
        Ok(_) => {},
        Err(refused) => lines.extend(refused.iter().map(ToString::to_string)),
    }
    Ok(Err(lines))
}

/// The seat or the role `id` names, composed from the checked-out head with nothing written, and
/// the rows it was composed from; otherwise every line refusing the rows or the composing.
pub(crate) fn named(
    cfg: &Config,
    manifest: &Path,
    ws: &Workspace,
    id: &str,
) -> Result<Result<(Rows, ComposedSeat), Vec<String>>> {
    let (rows, seats) = match composed(cfg, manifest, ws, &[id.to_string()])? {
        Ok(c) => c,
        Err(refused) => return Ok(Err(refused)),
    };
    let seat = match seats.into_iter().find(|s| s.row_id().as_str() == id) {
        Some(seat) => seat,
        None => {
            match of_role(&rows, ws, id) {
                Ok(seat) => seat,
                Err(refused) => return Ok(Err(refused)),
            }
        },
    };
    Ok(Ok((rows, seat)))
}

/// The lines refusing the tool rows that name no command that runs, the workspace's tools read from
/// the root of `manifest`; where something was not checked, `said` has the note printed once.
pub(super) fn tool_rows(manifest: &Path, rows: &Rows, said: bool) -> Vec<String> {
    let checked = tools::rows::check(&tools::root(manifest), rows);
    if let Some(note) = checked.note.filter(|_| said) {
        println!("{note}");
    }
    checked.refused
}

/// The seat the role `role` gives, composed by the check, or the check's
/// lines.
pub(crate) fn of_role(
    rows: &Rows,
    ws: &Workspace,
    role: &str,
) -> Result<ComposedSeat, Vec<String>> {
    let Some(row) = rows.roles().get(role) else {
        return Err(vec![lines::no_role(rows).to_string()]);
    };
    let mut only = vec![row.id.clone()];
    let wanted = match &row.target {
        RoleTarget::Seat(s) => {
            only.push(s.clone());
            SeatOf::Seat(s.clone())
        },
        RoleTarget::Classes(_) => SeatOf::Formed(row.id.clone()),
    };
    match seats::check(rows, ws, &only) {
        Ok(seats) => {
            seats
                .into_iter()
                .find(|s| *s.of() == wanted)
                .ok_or_else(|| vec![lines::composes_no_seat(rows, role).to_string()])
        },
        Err(refused) => Err(refused.iter().map(ToString::to_string).collect()),
    }
}
