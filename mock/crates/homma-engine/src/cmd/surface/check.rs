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

use anyhow::Result;
use homma_api::surface_keys::{ByHand, Form, KeyPlace, Miss, Reachable};
use homma_core::Config;
use homma_org::seats::Rows;
use homma_org::surface_keys::{
    GuardEntry,
    Guarded,
    KeyRow,
    PlaceGiven,
    Put,
    Said,
    Shown,
    SurfaceValue,
    Word,
};
use serde_json::{Map, Value};

use super::place::{json, read, value_at};
use super::write::{Given, home_moved, path, writer};
use super::{Printer, guard, rows};
use crate::cmd::{Outcome, seat};

/// `homma surface check`.
pub fn check(cfg: &Config, manifest: &Path, out: &mut Printer) -> Result<Outcome> {
    if let Some(record) = seat::bound_record(&cfg.workspace.path)? {
        return bound(cfg, manifest, record, out);
    }
    let Some(rows) = rows(cfg, manifest, out)? else {
        return Ok(Outcome::Exit(1));
    };
    shared(cfg, &rows, out)?;
    not_checked(&rows, out);
    Ok(if misses(&rows, None, out) { Outcome::Exit(2) } else { Outcome::Ok })
}

/// The check of the seat `record` binds, from the key rows and the hook rows
/// the record holds: each key the seat gives that a place holds otherwise,
/// each guarded key of its lists and each registration of homma's that
/// differs, each key the write record holds that the seat no longer gives,
/// the copy of a variable the session holds otherwise, then what depends on
/// the rows alone, and a produced row no `put` wrote as a miss.
fn bound(
    cfg: &Config,
    manifest: &Path,
    record: seat::Recorded,
    out: &mut Printer,
) -> Result<Outcome> {
    if home_moved(cfg)? {
        out.line(Shown::line().said(Said::HOME_IS_ANOTHER_SEAT_S));
    }
    let Some(given) = Given::read(cfg, manifest, record, out)? else {
        return Ok(Outcome::Exit(1));
    };
    let writer = writer(cfg)?;
    let guarded = guard(cfg);
    for place in [Reachable::UserSettings, Reachable::ProjectSettings] {
        let held = writer.held(place)?;
        let owned = given.owned(place);
        for laid in owned.laid() {
            let Some(row) = given.rows.keys().get(laid.row().as_str()) else {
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
                    out.line(line.word(Word::Differs).value(&SurfaceValue::Absent));
                },
                _ => {},
            }
        }
        guarded_drift(&guarded, place, &held, &owned, &writer, out)?;
        for levels in writer.stale(place, &owned)? {
            let by_row = given
                .rows
                .keys()
                .values()
                .find(|r| path(r).as_deref() == Some(levels.as_slice()));
            let line = match (by_row, entry_of(&guarded, levels.as_slice())) {
                (Some(row), _) => Shown::line().levels(row.key()),
                (None, Some(entry)) => Shown::line().levels(entry.levels()),
                (None, None) => Shown::line().levels(&levels),
            };
            let line = line.key_place(KeyPlace::Reachable(place)).word(Word::Stale);
            if !out.holds(&line) {
                out.line(line);
            }
        }
    }
    for laid in given.laid.at(Reachable::UserSettings) {
        let Some(row) = given.rows.keys().get(laid.row().as_str()) else {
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
    shared(cfg, &given.rows, out)?;
    not_checked(&given.rows, out);
    let user = writer.held(Reachable::UserSettings)?;
    Ok(if misses(&given.rows, Some(&user), out) {
        Outcome::Exit(2)
    } else {
        Outcome::Ok
    })
}

/// `line` with the value `v` after it where it is a number or a flag.
fn shown(line: Shown, v: &SurfaceValue) -> Shown {
    match v {
        SurfaceValue::Number(_) | SurfaceValue::Flag(_) => line.value(v),
        _ => line,
    }
}

/// The guarded entry `path` lies under: a key of a guarded list, or the
/// hooks.
fn entry_of<'g>(guarded: &'g Guarded, path: &[String]) -> Option<&'g GuardEntry> {
    guarded
        .entries()
        .iter()
        .find(|e| path.starts_with(e.as_slice()))
}

/// Each guarded key of the seat's lists, and the registrations of the user
/// settings, that `held` holds otherwise than `owned` gives them at `place`:
/// a line each guarded entry and word, naming the entry. The lines of a list
/// are compared as a set. A registration is homma's where the write record of
/// the user settings holds it: one given and not held is missing, and one the
/// record holds, not given and still held, differs.
fn guarded_drift(
    guarded: &Guarded,
    place: Reachable,
    held: &Map<String, Value>,
    owned: &PlaceGiven,
    writer: &super::place::Writer,
    out: &mut Printer,
) -> Result<()> {
    let mut drifts: Vec<(&GuardEntry, Word)> = Vec::new();
    let mut drift = |path: &[String], word: Word| {
        if let Some(entry) = entry_of(guarded, path) {
            if !drifts.contains(&(entry, word)) {
                drifts.push((entry, word));
            }
        }
    };
    for list in owned.lists() {
        let path = list.key().levels().as_slice();
        match value_at(held, path) {
            None => drift(path, Word::Missing),
            Some(now) if !same_set(now, list.items()) => drift(path, Word::Differs),
            Some(_) => {},
        }
    }
    if let Some(given) = owned.hooks() {
        let hooks_at = ["hooks".to_string()];
        if given
            .iter()
            .any(|g| !g.registered().registration().held_in(held))
        {
            drift(&hooks_at, Word::Missing);
        }
        let record = writer.registered()?;
        if record
            .registrations()
            .iter()
            .filter(|r| !given.iter().any(|g| g.registered().registration() == *r))
            .any(|r| r.held_in(held))
        {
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
    Ok(())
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

/// Each miss once, a line each: a variable of `env_dialog` the session's
/// environment lacks, a secret by its name alone, and, for a bound seat, a
/// produced row whose value no `put` wrote to the user settings `user`.
/// Whether a miss of `miss = stop` was among them.
fn misses(rows: &Rows, user: Option<&Map<String, Value>>, out: &mut Printer) -> bool {
    let mut stops = false;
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
                        .is_some_and(|name| std::env::var_os(name).is_none())
            },
        };
        if !missing {
            continue;
        }
        if produced && !matches!(row.miss(), Some(Miss::Stop(_))) {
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
