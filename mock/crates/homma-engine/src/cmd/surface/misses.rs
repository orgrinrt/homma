//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a check reads of the rows alone, a seat bound or none: the misses of the keys a person sets, the
//! places no session can read, and the keys of a row found in the shared project file.

use std::collections::BTreeSet;

use anyhow::Result;
use homma_api::surface_keys::{ByHand, Form, KeyPlace, Miss};
use homma_core::Config;
use homma_org::seats::Rows;
use homma_org::surface_keys::{KeyRow, Said, Shown, SurfaceValue, Word};
use serde_json::{Map, Value};

use super::Printer;
use super::check::{Checked, Reported};
use super::drift::{Drifts, SHARED_PLACE, id_of, stops};
use super::env::Env;
use super::place::{read, value_at};
use super::write::path;
use crate::cmd::Outcome;

/// Each miss once, a line each: a variable of `env_dialog` the session's
/// environment lacks, a secret by its name alone, and, for a bound seat, a
/// produced row whose value no `put` wrote to the user settings `user`.
/// Handed back with the misses of `miss = report` and those of `miss = stop` by their kind, and
/// the exit 2 where a stopping miss was among them.
pub(super) fn misses(
    rows: &Rows,
    user: Option<&Map<String, Value>>,
    env: &Env,
    out: &mut Printer,
) -> Checked {
    let mut found = Checked::of_rows();
    for row in rows.keys().values() {
        let produced = row.value() == Some(&SurfaceValue::Produced);
        let missing = match user {
            Some(user) if produced => value_at(user, &path(row).unwrap_or_default()).is_none(),
            _ => {
                row.form() == Form::Variable
                    && row.by_hand().contains(&ByHand::EnvDialog)
                    && row
                        .key()
                        .as_slice()
                        .first()
                        .is_some_and(|name| env.var_os(name).is_none())
            },
        };
        if !missing {
            continue;
        }
        let named = id_of(row.key().as_slice());
        if !found.missed.contains(&named) {
            found.missed.push(named);
        }
        if produced && !stops(row) {
            out.line(
                Shown::line()
                    .levels(row.key())
                    .word(Word::Produced)
                    .word(Word::Missing),
            );
            continue;
        }
        match row.miss() {
            Some(Miss::Stop(place)) => {
                let line = Shown::line()
                    .said(Said::SET)
                    .levels(row.key())
                    .said(Said::IN)
                    .key_place(KeyPlace::ByHand(place));
                found.outcome = Outcome::Exit(2);
                found.stopping.push(line.clone());
                out.line(line);
            },
            other => {
                let line = Shown::line()
                    .levels(row.key())
                    .key_place(KeyPlace::ByHand(ByHand::EnvDialog))
                    .word(Word::Missing);
                let id = id_of(row.key().as_slice());
                if other == Some(Miss::Report) && !found.reported.iter().any(|r| r.id == id) {
                    found.reported.push(Reported {
                        id,
                        line: line.clone(),
                    });
                }
                out.line(line);
            },
        }
    }
    found
}

/// Once each place of the rows that no session can read, as not checked.
pub(super) fn not_checked(rows: &Rows, out: &mut Printer) {
    let unread: BTreeSet<ByHand> = rows
        .keys()
        .values()
        .flat_map(KeyRow::places)
        .filter_map(|p| {
            match p {
                KeyPlace::ByHand(b @ (ByHand::Account | ByHand::SetupEnv)) => Some(b),
                _ => None,
            }
        })
        .collect();
    for place in unread {
        out.line(
            Shown::line()
                .key_place(KeyPlace::ByHand(place))
                .said(Said::NOT_CHECKED),
        );
    }
}

/// Every key a row names that the clone's shared `.claude/settings.json`
/// holds, a line each.
pub(super) fn shared(
    cfg: &Config,
    rows: &Rows,
    drifts: &mut Drifts,
    out: &mut Printer,
) -> Result<()> {
    let file = cfg.workspace.path.join(".claude/settings.json");
    if !file.is_file() {
        return Ok(());
    }
    let held = read(&file)?;
    for row in rows.keys().values() {
        let Some(path) = path(row) else {
            continue;
        };
        if value_at(&held, &path).is_some() {
            let line = Shown::line()
                .levels(row.key())
                .said(Said::IN_THE_SHARED_SETTINGS)
                .word(Word::Differs);
            out.line(line.clone());
            drifts.add(id_of(row.key().as_slice()), SHARED_PLACE, line, stops(row));
        }
    }
    Ok(())
}
