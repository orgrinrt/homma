//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface write`: the key rows the binding record holds and the
//! values the bound seat's classes give, laid out under the guard and written
//! to both places the generator reaches, the user settings first and the
//! project's local settings second, with the registrations the hook rows the
//! record holds give at the user settings. A session with no binding is
//! refused before any row is read: nothing is written to either place or
//! either record, and one line says so.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow};
use homma_api::surface_keys::{Form, PlaceWriter};
use homma_api::{AbsPath, AgentHook};
use homma_core::Config;
use homma_core::release::git;
use homma_org::seats::{ComposedSeat, Rows, SeatOf};
use homma_org::surface_keys::route::UserHook;
use homma_org::surface_keys::{
    KeyRow,
    Kinds,
    Layout,
    ListGiven,
    PermissionGiven,
    PlaceGiven,
    ReachedPlace,
    RecordedCalls,
    RecordedList,
    Said,
    Shown,
    SurfaceValue,
    Word,
    Wrappers,
    Writable,
    WrittenBy,
    layout,
    user_registrations,
};

use super::place::{ClonePlaces, Writer};
use super::{Printer, guard};
use crate::cmd::{Outcome, agent, seat};

/// The host's config directory: `CLAUDE_CONFIG_DIR`, else `.claude` in the
/// home.
pub(crate) fn host_config() -> Result<PathBuf> {
    std::env::var_os("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".claude")))
        .ok_or_else(|| anyhow!("neither `CLAUDE_CONFIG_DIR` nor `HOME` is set"))
}

/// The writer of the two places of the tree at `cfg`'s workspace root, the record of its local
/// settings in the tree's own git directory: the common one for a clone's own tree, a linked
/// worktree's own under it, which begins its record afresh.
pub(crate) fn writer(cfg: &Config) -> Result<Writer> {
    let clone = AbsPath::new(std::path::absolute(&cfg.workspace.path)?)?;
    let config = AbsPath::new(std::path::absolute(host_config()?)?)?;
    let git = AbsPath::new(std::path::absolute(git::git_dir(clone.as_path())?)?)?;
    let denied = agent::denied_for_aggregating(cfg, &clone)?;
    Writer::new(&config, &clone, &git, &denied)
}

/// The path of `row`'s key in a settings file: a setting at its levels, a
/// variable under `env`, an account setting nowhere.
pub(crate) fn path(row: &KeyRow) -> Option<Vec<String>> {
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

/// What a seat gives of its values, its guarded lists and its calls, whether the binding record
/// holds it or the head composes it.
struct Seat {
    values: BTreeMap<String, SurfaceValue>,
    lists:  Vec<RecordedList>,
    calls:  RecordedCalls,
}

/// What the bound seat gives the places the generator reaches, from the
/// binding record alone: the key rows it holds, the record, the layout of
/// those rows under the guard, and the registrations its hook rows give.
pub(crate) struct Given {
    pub(crate) rows:  Rows,
    /// The kinds the seat's values are compared by, taken from the same lists and rows that give
    /// them.
    pub(crate) kinds: Kinds,
    /// What the home's record names of a write of this seat.
    by:               WrittenBy,
    /// The classes that gave each value, by the id of its key row.
    pub(crate) from:  BTreeMap<String, Vec<String>>,
    pub(crate) laid:  Layout,
    /// The guarded keys of the seat's lists, each passed by the guard again
    /// as the record was read.
    lists:            Vec<ListGiven>,
    /// The two sides of the permission lines, passed by the guard as the record was read.
    permissions:      Vec<PermissionGiven>,
    pub(crate) hooks: Vec<Writable<UserHook>>,
}

impl Given {
    /// What the seat `record` binds gives, or nothing where the guard refused
    /// a row, each refusal printed. Where the rows now compose the seat
    /// otherwise, the one line says so, and the record still answers.
    pub(crate) fn read(
        cfg: &Config,
        manifest: &Path,
        record: seat::Recorded,
        out: &mut Printer,
    ) -> Result<Option<Self>> {
        if seat::otherwise(cfg, manifest, &record)? {
            out.line(Shown::line().said(Said::ROWS_COMPOSE_OTHERWISE));
        }
        let rows = record.rows(cfg)?.into_rows();
        let root = std::path::absolute(&cfg.workspace.path)?;
        let hooks = user_registrations(&record.user_hooks()?, &root);
        let by = written_by(&record, root.display().to_string());
        let from = record.from();
        let seat = Seat {
            values: record.values(),
            lists:  record.lists().to_vec(),
            calls:  record.calls().clone(),
        };
        Self::lay(cfg, rows, seat, hooks, by, from, out)
    }

    /// What the seat `composed` gives, composed from the checked-out head and read from no
    /// record: the same guard and the same layout as the bound seat's, over the rows the seat
    /// was composed from.
    pub(crate) fn of_composed(
        cfg: &Config,
        rows: Rows,
        composed: &ComposedSeat,
        out: &mut Printer,
    ) -> Result<Option<Self>> {
        let root = std::path::absolute(&cfg.workspace.path)?;
        let hooks: Vec<(String, AgentHook)> = cfg
            .agent
            .hooks
            .iter()
            .map(|(event, row)| (event.to_string(), row.clone()))
            .collect();
        let hooks = user_registrations(&hooks, &root);
        let clone = root.display().to_string();
        let by = match composed.of() {
            SeatOf::Seat(id) => WrittenBy::new(clone, id.clone(), None),
            SeatOf::Formed(role) => {
                WrittenBy::new(clone, seat::FORMED.to_string(), Some(role.clone()))
            },
        };
        let from = composed
            .values()
            .iter()
            .map(|(k, v)| (k.clone(), v.from.clone()))
            .collect();
        let seat = Seat {
            values: composed
                .values()
                .iter()
                .map(|(k, v)| (k.clone(), v.value.clone()))
                .collect(),
            lists:  RecordedList::of_seat(composed),
            calls:  RecordedCalls::of(composed),
        };
        Self::lay(cfg, rows, seat, hooks, by, from, out)
    }

    /// The layout of `rows` under the guard with what `seat` gives, or nothing where the guard
    /// refused, each refusal printed.
    fn lay(
        cfg: &Config,
        rows: Rows,
        seat: Seat,
        hooks: Vec<Writable<UserHook>>,
        by: WrittenBy,
        from: BTreeMap<String, Vec<String>>,
        out: &mut Printer,
    ) -> Result<Option<Self>> {
        // A produced value is kept as `put` wrote it: the layout lays its key
        // to be kept, and the place writer reads it under its lock, so no
        // value is read here, outside the lock.
        let guarded = guard(cfg);
        let laid = match layout(&guarded, &rows, &seat.values, &BTreeMap::new()) {
            Ok(l) => l,
            Err(refused) => {
                for line in refused {
                    out.line(line);
                }
                return Ok(None);
            },
        };
        let lists = match guarded.lists(&seat.lists) {
            Ok(l) => l,
            Err(refused) => {
                out.line(refused);
                return Ok(None);
            },
        };
        let permissions = match guarded.permissions(&seat.lists, &seat.calls) {
            Ok(p) => p,
            Err(refused) => {
                out.line(refused);
                return Ok(None);
            },
        };
        let kinds = Kinds::of(&rows, &seat.lists);
        Ok(Some(Self {
            rows,
            kinds,
            by,
            from,
            laid,
            lists,
            permissions,
            hooks,
        }))
    }

    /// The whole set the seat gives `place`, the user settings' naming this
    /// clone and this seat in the home's record.
    pub(crate) fn owned(&self, place: ReachedPlace) -> PlaceGiven {
        let by = self.by.clone();
        self.laid.given(
            place,
            self.lists.clone(),
            self.permissions.clone(),
            self.hooks.clone(),
            by,
        )
    }
}

/// What the home's record names of a write of the seat `record` binds from
/// the clone at `clone`: the seat's id, or the word for a formed seat with the
/// role whose classes formed it.
fn written_by(record: &seat::Recorded, clone: String) -> WrittenBy {
    let seat = record.seat().to_string();
    let role = (seat == seat::FORMED).then(|| record.role.as_str().to_string());
    WrittenBy::new(clone, seat, role)
}

/// `homma surface write`.
pub fn write(cfg: &Config, manifest: &Path, out: &mut Printer) -> Result<Outcome> {
    let record = seat::bound_record(&cfg.workspace.path)?;
    write_recorded(cfg, manifest, out, record)
}

/// [`write`] over the binding record the caller read, where it read it once and holds the bytes it
/// took the digest of: with none, the one line of a session with no binding and nothing written.
pub(crate) fn write_recorded(
    cfg: &Config,
    manifest: &Path,
    out: &mut Printer,
    record: Option<seat::Recorded>,
) -> Result<Outcome> {
    let Some(record) = record else {
        out.line(super::Shown::line().said(super::Said::NO_SEAT_IS_BOUND_SO_NOTHING_IS_WRITTEN));
        return Ok(Outcome::Ok);
    };
    let Some(given) = Given::read(cfg, manifest, record, out)? else {
        return Ok(Outcome::Exit(1));
    };
    // The run of the user settings names this clone's seat in the home's
    // record for the other clones on the home, under the same lock.
    let writer = writer(cfg)?;
    for place in given.laid.places() {
        writer
            .write(place, given.owned(place))
            .with_context(|| format!("writing {}", place.reached().as_str()))?;
    }
    Ok(Outcome::Ok)
}

/// The regen's registrations: the read of the wrappers homma wrote gives the
/// clone's local file every registration the wrappers of each `<repo>` side
/// in `rewritten` carry, each a writable key of the wrapper's route, with each
/// of homma's of such a side or whose wrapper is gone taken away there first,
/// and, where `sweeping`, every one of homma's is swept out of the shared file;
/// where not, the shared file is written by nothing and each registration of
/// homma's found in it is given back as a line. Written whether or not a seat
/// is bound, and leaving the record of the local file as it is.
pub(crate) fn register(
    cfg: &Config,
    rewritten: Vec<String>,
    sweeping: bool,
) -> Result<Vec<String>> {
    let (writer, wrappers) = clone_wrappers(cfg)?;
    writer.regen(
        wrappers.local(rewritten),
        wrappers.shared_file(),
        &wrappers.shared(),
        sweeping,
    )
}

/// How the clone's local file holds the registrations of the wrappers homma
/// wrote there otherwise than their lines give them, each word once.
pub(crate) fn wrappers_otherwise(cfg: &Config) -> Result<BTreeSet<Word>> {
    let (writer, wrappers) = clone_wrappers(cfg)?;
    Ok(wrappers.held_otherwise(&writer.local()?))
}

/// The settings files of the clone at `cfg`'s workspace root and the wrappers
/// homma wrote there.
fn clone_wrappers(cfg: &Config) -> Result<(ClonePlaces, Wrappers)> {
    // Neither the regen nor the comparison reads the record of the local file,
    // so a workspace that is no git repository is served all the same. The
    // user settings are no file of either.
    let clone = AbsPath::new(std::path::absolute(&cfg.workspace.path)?)?;
    let denied = agent::denied_for_aggregating(cfg, &clone)?;
    let places = ClonePlaces::new(&clone, None, &denied)?;
    let wrappers = Wrappers::read(&places.hooks()?, cfg.start.project_variable());
    Ok((places, wrappers))
}

/// Whether the home's user settings were last written for another seat than
/// the one bound at `cfg`'s clone, which the clone's next verb says in one
/// line. A clone no start bound, a home no write named and a home that cannot
/// be read say nothing.
pub(crate) fn home_moved(cfg: &Config) -> Result<bool> {
    let Some(record) = seat::bound_record(&cfg.workspace.path)? else {
        return Ok(false);
    };
    let by = writer(cfg).ok().and_then(|w| w.home().ok().flatten());
    Ok(by.is_some_and(|by| !by.same_seat(&written_by(&record, String::new()))))
}
