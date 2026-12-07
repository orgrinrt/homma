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
//! checked. A drift stops nothing. A miss is a key of `env_dialog` the
//! session lacks, a secret by its name alone, or a produced row no `put` wrote:
//! one of `miss = stop` stops the start, exit `2`, and any other prints its
//! line and passes.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::Result;
use homma_api::surface_keys::{ByHand, Form, KeyPlace, Miss, Reachable};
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
    let user = writer.held(Reachable::UserSettings)?;
    let stops = misses(&rows, &user, out);
    Ok(if stops { Outcome::Exit(2) } else { Outcome::Ok })
}

/// Each miss once, a line each: a variable of `env_dialog` the session's
/// environment lacks, a secret by its name alone, and a produced row whose
/// value no `put` wrote to the user settings `user`. Whether a miss of
/// `miss = stop` was among them.
fn misses(
    rows: &BTreeMap<&str, &KeyRow>,
    user: &serde_json::Map<String, serde_json::Value>,
    out: &mut Printer,
) -> bool {
    let mut stops = false;
    for row in rows.values() {
        let missing = match row.value() {
            Some(SurfaceValue::Produced) => {
                value_at(user, &path(row).unwrap_or_default()).is_none()
            },
            _ => {
                row.form() == Form::Variable
                    && row.by_hand().contains(&ByHand::EnvDialog)
                    && row
                        .key()
                        .as_slice()
                        .first()
                        .is_some_and(|name| std::env::var_os(name).is_none())
            },
        };
        if !missing {
            continue;
        }
        match row.miss() {
            Some(Miss::Stop(place)) => {
                stops = true;
                out.line(
                    Shown::line()
                        .said("set")
                        .levels(row.key())
                        .said("in")
                        .key_place(KeyPlace::ByHand(place)),
                );
            },
            _ if matches!(row.value(), Some(SurfaceValue::Produced)) => {
                out.line(
                    Shown::line()
                        .levels(row.key())
                        .word(Word::Produced)
                        .word(Word::Missing),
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
        let Some(path) = path(row) else {
            continue;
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
