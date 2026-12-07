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
//! flag. A guarded key of the seat's lists and homma's hook registrations are
//! named by the guarded entry they lie under, the lines of a list compared as
//! a set. A key the record holds that the seat no longer gives is `stale`
//! until the next write, named by a row of its key or by its guarded entry,
//! and counted where neither names it. A place no session can read is listed once as not
//! checked. A drift stops nothing. A miss is a key of `env_dialog` the
//! session lacks, a secret by its name alone, or a produced row no `put` wrote:
//! one of `miss = stop` stops the start, exit `2`, and any other prints its
//! line and passes.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::Result;
use homma_api::surface_keys::{ByHand, Form, KeyPlace, Miss, Reachable};
use homma_core::Config;
use homma_org::surface_keys::{GuardEntry, Guarded, KeyRow, Put, Shown, SurfaceValue, Word};
use serde_json::{Map, Value};

use super::place::{Ours, Owned, json, read, value_at};
use super::write::{Given, writer};
use super::{Printer, guard};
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
    if let (Some(record), Some(by)) = (&given.record, writer.home()?) {
        if by.seat != record.seat() {
            out.line(Shown::line().said(
                "the home's user settings are now another seat's, written from another clone, \
                 and a new start here takes them back",
            ));
        }
    }
    let guarded = guard(cfg);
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
        guarded_drift(&guarded, place, &held, &owned, out);
        let stale = writer.stale(place, &owned)?;
        let mut named = BTreeSet::new();
        let mut unnamed = 0;
        for key in &stale {
            if let Some(row) = rows.values().find(|r| path(r).as_ref() == Some(key)) {
                out.line(
                    Shown::line()
                        .levels(row.key())
                        .key_place(KeyPlace::Reachable(place))
                        .word(Word::Stale),
                );
            } else if let Some(entry) = entry_of(&guarded, key) {
                if named.insert(entry.as_slice().to_vec()) {
                    out.line(
                        Shown::line()
                            .levels(entry.levels())
                            .key_place(KeyPlace::Reachable(place))
                            .word(Word::Stale),
                    );
                }
            } else {
                unnamed += 1;
            }
        }
        if unnamed > 0 {
            out.line(
                Shown::line()
                    .key_place(KeyPlace::Reachable(place))
                    .word(Word::Stale)
                    .count(unnamed),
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
pub(super) fn path(row: &KeyRow) -> Option<Vec<String>> {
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

/// The guarded entry `path` lies under, whose levels name a key no row
/// names: a key of a guarded list, or the hooks.
fn entry_of<'g>(guarded: &'g Guarded, path: &[String]) -> Option<&'g GuardEntry> {
    guarded
        .entries()
        .iter()
        .find(|e| path.starts_with(e.as_slice()))
}

/// Each guarded key of the seat's lists, and homma's hook registrations, that
/// `held` holds otherwise than `owned` gives them at `place`: a line each
/// guarded entry and word, naming the entry. The lines of a list are
/// compared as a set.
fn guarded_drift(
    guarded: &Guarded,
    place: Reachable,
    held: &Map<String, Value>,
    owned: &Owned,
    out: &mut Printer,
) {
    let mut drifts: Vec<(&GuardEntry, Word)> = Vec::new();
    let mut drift = |path: &[String], word: Word| {
        if let Some(entry) = entry_of(guarded, path) {
            if !drifts.contains(&(entry, word)) {
                drifts.push((entry, word));
            }
        }
    };
    for (path, want) in &owned.lists {
        match value_at(held, path) {
            None => drift(path, Word::Missing),
            Some(now) if !same_set(now, want) => drift(path, Word::Differs),
            Some(_) => {},
        }
    }
    if let Some(hooks) = &owned.hooks {
        let held = held_hooks(held, &hooks.ours);
        let hooks_at = ["hooks".to_string()];
        if hooks.given.iter().any(|g| !held.contains(g)) {
            drift(&hooks_at, Word::Missing);
        }
        if held.iter().any(|h| !hooks.given.contains(h)) {
            drift(&hooks_at, Word::Differs);
        }
    }
    for (entry, word) in drifts {
        out.line(
            Shown::line()
                .levels(entry.levels())
                .key_place(KeyPlace::Reachable(place))
                .word(word),
        );
    }
}

/// Whether two values are equal, an array of text compared as a set.
fn same_set(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Array(a), Value::Array(b)) => {
            let set = |v: &Vec<Value>| v.iter().map(Value::to_string).collect::<BTreeSet<_>>();
            set(a) == set(b)
        },
        _ => a == b,
    }
}

/// homma's hook registrations `held` holds, each its event and its matcher
/// group holding only the handlers `ours` claims.
fn held_hooks(held: &Map<String, Value>, ours: &Ours) -> Vec<(String, Value)> {
    let Some(Value::Object(events)) = held.get("hooks") else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for (event, groups) in events {
        for group in groups.as_array().into_iter().flatten() {
            let Some(handlers) = group.get("hooks").and_then(Value::as_array) else {
                continue;
            };
            let homma: Vec<Value> = handlers
                .iter()
                .filter(|h| {
                    h.get("command")
                        .and_then(Value::as_str)
                        .is_some_and(|c| ours.claims(c))
                })
                .cloned()
                .collect();
            if homma.is_empty() {
                continue;
            }
            let mut group = group.clone();
            group["hooks"] = Value::Array(homma);
            found.push((event.clone(), group));
        }
    }
    found
}
