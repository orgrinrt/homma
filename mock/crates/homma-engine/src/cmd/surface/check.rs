//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface check`: every row compared with every place it lies in.
//!
//! A drift is a key whose value at a place differs from what the seat gives
//! it: in a file the generator writes, in the session's environment for
//! `env_dialog`, or found in the shared project file. One line each, the key,
//! the place, `differs` or `missing`, and the value where it is a number or a
//! flag. A key the record holds that the seat no longer gives is `stale`
//! until the next write. A place no session can read is listed once as not
//! checked. A drift stops nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::Result;
use homma_api::surface_keys::{ByHand, Form, KeyPlace, Reachable};
use homma_core::Config;
use homma_org::surface_keys::{KeyRow, Put, Shown, SurfaceValue, Word};

use super::Printer;
use super::place::{json, read, value_at};
use super::write::{Given, writer};
use crate::cmd::Outcome;

/// `homma surface check`.
pub fn check(cfg: &Config, manifest: &Path, out: &mut Printer) -> Result<Outcome> {
    let Some(given) = Given::read(cfg, manifest, out)? else {
        return Ok(Outcome::Exit(1));
    };
    let rows: BTreeMap<&str, &KeyRow> = given
        .rows
        .keys()
        .values()
        .map(|r| (r.id().as_str(), r))
        .collect();
    let writer = writer(cfg)?;
    for place in [Reachable::UserSettings, Reachable::ProjectSettings] {
        let held = writer.held(place)?;
        let owned = given.owned(cfg, place);
        for laid in &owned.laid {
            let Some(row) = rows.get(laid.row().as_str()) else {
                continue;
            };
            let line = Shown::line()
                .levels(row.key())
                .key_place(KeyPlace::Reachable(place));
            match (laid.put(), value_at(&held, laid.path())) {
                (Put::Set(v), None) => out.line(shown(line.word(Word::Missing), v)),
                (Put::Set(v), Some(now)) if *now != json(v) => {
                    out.line(shown(line.word(Word::Differs), v));
                },
                (Put::Take, Some(_)) => {
                    out.line(line.word(Word::Differs).value(&SurfaceValue::Absent))
                },
                _ => {},
            }
        }
        let stale = writer.stale(place, &owned)?;
        if !stale.is_empty() {
            out.line(
                Shown::line()
                    .key_place(KeyPlace::Reachable(place))
                    .word(Word::Stale)
                    .count(stale.len()),
            );
        }
    }
    let copies = given
        .laid
        .as_ref()
        .map(|l| l.at(Reachable::UserSettings).to_vec())
        .unwrap_or_default();
    for laid in &copies {
        let Some(row) = rows.get(laid.row().as_str()) else {
            continue;
        };
        if row.form() != Form::Variable || !row.by_hand().contains(&ByHand::EnvDialog) {
            continue;
        }
        let (Put::Set(SurfaceValue::Text(want)), Some(name)) =
            (laid.put(), row.key().as_slice().first())
        else {
            continue;
        };
        if std::env::var(name).is_ok_and(|now| now != *want) {
            out.line(
                Shown::line()
                    .levels(row.key())
                    .key_place(KeyPlace::ByHand(ByHand::EnvDialog))
                    .word(Word::Differs),
            );
        }
    }
    shared(cfg, &rows, out)?;
    let unread: BTreeSet<ByHand> = rows
        .values()
        .flat_map(|r| r.places())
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
                .said("is not checked, since no session reads it"),
        );
    }
    Ok(Outcome::Ok)
}

/// `line` with the value `v` after it where it is a number or a flag.
fn shown(line: Shown, v: &SurfaceValue) -> Shown {
    match v {
        SurfaceValue::Number(_) | SurfaceValue::Flag(_) => line.value(v),
        _ => line,
    }
}

/// Every key a row names that the clone's shared `.claude/settings.json`
/// holds, a line each.
fn shared(cfg: &Config, rows: &BTreeMap<&str, &KeyRow>, out: &mut Printer) -> Result<()> {
    let file = cfg.workspace.path.join(".claude/settings.json");
    if !file.is_file() {
        return Ok(());
    }
    let held = read(&file)?;
    for row in rows.values() {
        let path: Vec<String> = match row.form() {
            Form::Setting => row.key().as_slice().to_vec(),
            Form::Variable => {
                std::iter::once("env".to_string())
                    .chain(row.key().as_slice().iter().cloned())
                    .collect()
            },
            Form::Account => continue,
        };
        if value_at(&held, &path).is_some() {
            out.line(
                Shown::line()
                    .levels(row.key())
                    .said("is found in the shared project settings")
                    .word(Word::Differs),
            );
        }
    }
    Ok(())
}
