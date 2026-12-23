//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface check`: every row compared with every place it lies in.
//!
//! For a session with no binding nothing is composed, so no place is compared
//! with a seat: no drift of a seat, no stale key and no produced miss is
//! named. The registrations of the clone's own wrappers are compared all the
//! same, and where they cannot be read that is a line of the check, which then
//! exits `1` where nothing else stops it. What depends on the rows alone is
//! still checked: a row's key found in the shared project file, one line each;
//! once each place no session can read, as not checked; and each by-hand place
//! of the rows against the session's environment, a secret by its name alone,
//! one of `miss = stop` stopping the start with exit `2` and any other printing
//! its line and passing. Each drift is handed back by its row and its place: one at a place
//! the generator writes never stops, and one at a place a person writes, the
//! session's environment and the shared project file, stops where its row says
//! `miss = stop`.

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
    user_hooks_otherwise,
};
use serde_json::{Map, Value};

use super::drift::{Drift, Drifts, SHARED_PLACE, id_of, stops};
use super::env::Env;
use super::place::{json, read, value_at};
use super::write::{Given, home_moved, path, wrappers_otherwise, writer};
use super::{Printer, guard, rows};
use crate::cmd::{Outcome, seat};

/// The key of a settings file the registrations lie under.
const HOOKS: &str = "hooks";

/// A miss the check reports and hands on: a key set by hand whose row says `miss = report`, by the
/// levels of its key joined by a dot, which is its stable id, with the line the check printed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Reported {
    /// The stable id of the miss.
    pub(crate) id:   String,
    /// The line as printed.
    pub(crate) line: Shown,
}

/// What a check hands back beside the lines it printed: how it ended, and the misses and drifts it
/// found by their kind, so no caller tells one from a word or a prefix of a printed line.
pub(crate) struct Checked {
    /// Exit 0, or 1 where the rows or lists of the seat did not read, or, with no seat, the
    /// registrations of the clone's wrappers, or 2 where a stopping miss or a drift that stops was
    /// found.
    pub(crate) outcome:  Outcome,
    /// The misses of `miss = report`, each key once.
    pub(crate) reported: Vec<Reported>,
    /// The lines of the misses of `miss = stop` and of the drifts that stop, the drifts first, each
    /// group in the rows' order.
    pub(crate) stopping: Vec<Shown>,
    /// The id of every miss named, whatever its rule, each once.
    pub(crate) missed:   Vec<String>,
    /// Every drift named, at the places the generator writes and at those a person writes, each
    /// row and place once.
    pub(crate) drifts:   Vec<Drift>,
}

impl Checked {
    /// A check that found nothing to hand on, ended with `outcome`.
    const fn ended(outcome: Outcome) -> Self {
        Self {
            outcome,
            reported: Vec::new(),
            stopping: Vec::new(),
            missed: Vec::new(),
            drifts: Vec::new(),
        }
    }

    /// The check with the drifts `found` added: the drifts that stop stop it, and stand before the
    /// misses that stop.
    fn with(mut self, found: Drifts) -> Self {
        if !found.stopping.is_empty() {
            self.outcome = Outcome::Exit(2);
        }
        let mut stopping = found.stopping;
        stopping.append(&mut self.stopping);
        self.stopping = stopping;
        self.drifts = found.found;
        self
    }
}

/// `homma surface check`.
pub fn check(cfg: &Config, manifest: &Path, out: &mut Printer) -> Result<Outcome> {
    Ok(checked(cfg, manifest, out)?.outcome)
}

/// `homma surface check`, with the misses it found handed back by their kind.
pub(crate) fn checked(cfg: &Config, manifest: &Path, out: &mut Printer) -> Result<Checked> {
    checked_in(cfg, manifest, &Env::process(), out)
}

/// `checked`, reading the variables of the session from `env` and not from the process.
pub(crate) fn checked_in(
    cfg: &Config,
    manifest: &Path,
    env: &Env,
    out: &mut Printer,
) -> Result<Checked> {
    if let Some(record) = seat::bound_record(&cfg.workspace.path)? {
        return bound(cfg, manifest, record, env, out);
    }
    let Some(rows) = rows(cfg, manifest, out)? else {
        return Ok(Checked::ended(Outcome::Exit(1)));
    };
    let mut drifts = Drifts::default();
    // With no seat no line of one was written, so a local file that cannot be read leaves no other
    // seat's behind: it is a line of the check, and no error, which would stop a start over it.
    let unread = wrappers_drift(cfg, &mut drifts, out).err();
    if let Some(why) = &unread {
        out.refusal(&format!("{why:#}"));
    }
    shared(cfg, &rows, &mut drifts, out)?;
    not_checked(&rows, out);
    let mut found = misses(&rows, None, env, out).with(drifts);
    if unread.is_some() && matches!(found.outcome, Outcome::Ok) {
        found.outcome = Outcome::Exit(1);
    }
    Ok(found)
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
    env: &Env,
    out: &mut Printer,
) -> Result<Checked> {
    if home_moved(cfg)? {
        out.line(Shown::line().said(Said::HOME_IS_ANOTHER_SEAT_S));
    }
    let Some(given) = Given::read(cfg, manifest, record, out)? else {
        return Ok(Checked::ended(Outcome::Exit(1)));
    };
    let writer = writer(cfg)?;
    let guarded = guard(cfg);
    let mut drifts = Drifts::default();
    for at in given.laid.places() {
        let place = at.reached();
        let held = writer.held(place)?;
        let owned = given.owned(at);
        let here = KeyPlace::Reachable(place);
        for laid in owned.laid() {
            let Some(row) = given.rows.keys().get(laid.row().as_str()) else {
                continue;
            };
            let line = Shown::line().levels(row.key()).key_place(here);
            let id = id_of(row.key().as_slice());
            match (laid.put(), value_at(&held, laid.path())) {
                (Put::Set(v), None) => {
                    drifts.name(out, id, here, shown(line.word(Word::Missing), v), false);
                },
                (Put::Set(v), Some(now)) if *now != json(v) => {
                    drifts.name(out, id, here, shown(line.word(Word::Differs), v), false);
                },
                (Put::Take, Some(_)) => {
                    let line = line.word(Word::Differs).value(&SurfaceValue::Absent);
                    drifts.name(out, id, here, line, false);
                },
                _ => {},
            }
        }
        guarded_drift(&guarded, place, &held, &owned, &writer, &mut drifts, out)?;
        for levels in writer.stale(place, &owned)? {
            let by_row = given.rows.keys().values().find(|r| r.key() == &levels);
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
    for laid in given.laid.at(given.laid.user()) {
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
        if env.var(name).is_some_and(|now| now != *want) {
            let here = KeyPlace::ByHand(ByHand::EnvDialog);
            let line = Shown::line()
                .levels(row.key())
                .key_place(here)
                .word(Word::Differs);
            drifts.name(out, id_of(row.key().as_slice()), here, line, stops(row));
        }
    }
    let user = writer.held(Reachable::UserSettings)?;
    produced_drift(
        &given.rows,
        &user,
        &writer.held(Reachable::ProjectSettings)?,
        &mut drifts,
        out,
    );
    wrappers_drift(cfg, &mut drifts, out)?;
    shared(cfg, &given.rows, &mut drifts, out)?;
    not_checked(&given.rows, out);
    Ok(misses(&given.rows, Some(&user), env, out).with(drifts))
}

/// Each produced key compared at the project's local file against its value in the user settings,
/// which a `put` writes first: the local file lacking it where the user settings hold it is
/// `missing` there, and holding another value `differs` there. A produced key the user settings
/// do not hold was written by no `put`, and is a miss, as `misses` says.
fn produced_drift(
    rows: &Rows,
    user: &Map<String, Value>,
    local: &Map<String, Value>,
    drifts: &mut Drifts,
    out: &mut Printer,
) {
    let here = KeyPlace::Reachable(Reachable::ProjectSettings);
    for row in rows.keys().values() {
        if row.value() != Some(&SurfaceValue::Produced) {
            continue;
        }
        let Some(at) = path(row) else { continue };
        let Some(want) = value_at(user, &at) else { continue };
        let line = Shown::line().levels(row.key()).key_place(here);
        let id = id_of(row.key().as_slice());
        match value_at(local, &at) {
            None => drifts.name(out, id, here, line.word(Word::Missing), false),
            Some(now) if now != want => {
                drifts.name(out, id, here, line.word(Word::Differs), false);
            },
            Some(_) => {},
        }
    }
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
pub(crate) fn entry_of<'g>(guarded: &'g Guarded, path: &[String]) -> Option<&'g GuardEntry> {
    guarded
        .entries()
        .iter()
        .find(|e| path.starts_with(e.as_slice()))
}

/// Each guarded key of the seat's lists, and the registrations of the user
/// settings, that `held` holds otherwise than `owned` gives them at `place`:
/// a line each guarded entry and word, naming the entry. The lines of a list
/// are compared as a set. A registration given and not held is missing, and one
/// held with any other handler than it is given differs; and so does one the
/// write record of the user settings holds, not given and still held.
fn guarded_drift(
    guarded: &Guarded,
    place: Reachable,
    held: &Map<String, Value>,
    owned: &PlaceGiven,
    writer: &super::place::Writer,
    named: &mut Drifts,
    out: &mut Printer,
) -> Result<()> {
    let mut found: Vec<(&GuardEntry, Word)> = Vec::new();
    let mut drift = |path: &[String], word: Word| {
        if let Some(entry) = entry_of(guarded, path) {
            if !found.contains(&(entry, word)) {
                found.push((entry, word));
            }
        }
    };
    for list in owned.lists() {
        let path = list.key().path().as_slice();
        match value_at(held, path) {
            None => drift(path, Word::Missing),
            Some(now) if !same_set(now, list.items()) => drift(path, Word::Differs),
            Some(_) => {},
        }
    }
    for side in owned.permissions() {
        let path = side.key().path();
        match value_at(held, &path) {
            None => drift(&path, Word::Missing),
            Some(now) if !same_set(now, side.items()) => drift(&path, Word::Differs),
            Some(_) => {},
        }
    }
    if let Some(given) = owned.hooks() {
        let hooks_at = [HOOKS.to_string()];
        for word in user_hooks_otherwise(held, given) {
            drift(&hooks_at, word);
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
    let here = KeyPlace::Reachable(place);
    for (entry, word) in found {
        let line = Shown::line()
            .levels(entry.levels())
            .key_place(here)
            .word(word);
        named.name(out, id_of(entry.levels().as_slice()), here, line, false);
    }
    Ok(())
}

/// The registrations of the clone's local file that hold otherwise than the
/// lines of the wrappers homma wrote there give them, a line each word. They
/// are the clone's and no seat's, so they are compared whether or not one is
/// bound.
fn wrappers_drift(cfg: &Config, drifts: &mut Drifts, out: &mut Printer) -> Result<()> {
    let hooks_at = [HOOKS.to_string()];
    let guarded = guard(cfg);
    let Some(entry) = entry_of(&guarded, &hooks_at) else {
        return Ok(());
    };
    let here = KeyPlace::Reachable(Reachable::ProjectSettings);
    for word in wrappers_otherwise(cfg)? {
        let line = Shown::line()
            .levels(entry.levels())
            .key_place(here)
            .word(word);
        drifts.name(out, id_of(entry.levels().as_slice()), here, line, false);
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
/// Handed back with the misses of `miss = report` and those of `miss = stop` by their kind, and
/// the exit 2 where a stopping miss was among them.
fn misses(rows: &Rows, user: Option<&Map<String, Value>>, env: &Env, out: &mut Printer) -> Checked {
    let mut found = Checked::ended(Outcome::Ok);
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
fn shared(cfg: &Config, rows: &Rows, drifts: &mut Drifts, out: &mut Printer) -> Result<()> {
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
