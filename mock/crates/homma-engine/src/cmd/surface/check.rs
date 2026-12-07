//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface check`: every row compared with every place it lies in.
//!
//! For a session with no binding nothing is composed, so no place is compared
//! with a seat: no drift of a seat, no stale key and no produced miss is
//! named. What depends on the rows alone is still checked: a row's key found
//! in the shared project file, one line each; once each place no session can
//! read, as not checked; and each by-hand place of the rows against the
//! session's environment, a secret by its name alone, one of `miss = stop`
//! stopping the start with exit `2` and any other printing its line and
//! passing.

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::{Result, anyhow};
use homma_api::surface_keys::{ByHand, Form, KeyPlace, Miss};
use homma_core::Config;
use homma_org::seats::Rows;
use homma_org::surface_keys::{KeyRow, Said, Shown, Word};

use super::place::{read, value_at};
use super::{Printer, rows};
use crate::cmd::{Outcome, seat};

/// `homma surface check`.
pub fn check(cfg: &Config, manifest: &Path, out: &mut Printer) -> Result<Outcome> {
    if seat::bound_record(&cfg.workspace.path)?.is_some() {
        return Err(anyhow!(
            "the check of a bound seat is not built yet, so nothing is checked"
        ));
    }
    let Some(rows) = rows(cfg, manifest, out)? else {
        return Ok(Outcome::Exit(1));
    };
    shared(cfg, &rows, out)?;
    not_checked(&rows, out);
    Ok(if misses(&rows, out) { Outcome::Exit(2) } else { Outcome::Ok })
}

/// Each miss once, a line each: a variable of `env_dialog` the session's
/// environment lacks, a secret by its name alone. Whether a miss of
/// `miss = stop` was among them.
fn misses(rows: &Rows, out: &mut Printer) -> bool {
    let mut stops = false;
    for row in rows.keys().values() {
        let missing = row.form() == Form::Variable
            && row.by_hand().contains(&ByHand::EnvDialog)
            && row
                .key()
                .as_slice()
                .first()
                .is_some_and(|name| std::env::var_os(name).is_none());
        if !missing {
            continue;
        }
        match row.miss() {
            Some(Miss::Stop(place)) => {
                stops = true;
                out.line(
                    Shown::line()
                        .said(Said::SET)
                        .levels(row.key())
                        .said(Said::IN)
                        .key_place(KeyPlace::ByHand(place)),
                );
            },
            _ => {
                out.line(
                    Shown::line()
                        .levels(row.key())
                        .key_place(KeyPlace::ByHand(ByHand::EnvDialog))
                        .word(Word::Missing),
                );
            },
        }
    }
    stops
}

/// Once each place of the rows that no session can read, as not checked.
fn not_checked(rows: &Rows, out: &mut Printer) {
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

/// The path of `row`'s key in a settings file: a setting at its levels, a
/// variable under `env`, an account setting nowhere.
fn path(row: &KeyRow) -> Option<Vec<String>> {
    match row.form() {
        Form::Setting => Some(row.key().as_slice().to_vec()),
        Form::Variable => {
            Some(
                std::iter::once("env".to_string())
                    .chain(row.key().as_slice().iter().cloned())
                    .collect(),
            )
        },
        Form::Account => None,
    }
}

/// Every key a row names that the clone's shared `.claude/settings.json`
/// holds, a line each.
fn shared(cfg: &Config, rows: &Rows, out: &mut Printer) -> Result<()> {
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
            out.line(
                Shown::line()
                    .levels(row.key())
                    .said(Said::IN_THE_SHARED_SETTINGS)
                    .word(Word::Differs),
            );
        }
    }
    Ok(())
}
