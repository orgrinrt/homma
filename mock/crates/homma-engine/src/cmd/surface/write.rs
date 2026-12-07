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

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow};
use homma_api::AbsPath;
use homma_api::surface_keys::{Form, PlaceWriter, Reachable};
use homma_core::Config;
use homma_core::release::git;
use homma_org::seats::Rows;
use homma_org::surface_keys::route::UserHook;
use homma_org::surface_keys::{
    KeyRow,
    Layout,
    ListGiven,
    PlaceGiven,
    Said,
    Shown,
    SurfaceValue,
    Wrappers,
    Writable,
    WrittenBy,
    layout,
    user_registrations,
};

use super::place::{ClonePlaces, Writer, value_at};
use super::put::value_of;
use super::{Printer, bound, guard};
use crate::cmd::{Outcome, agent, seat};

/// The host's config directory: `CLAUDE_CONFIG_DIR`, else `.claude` in the
/// home.
pub(crate) fn host_config() -> Result<PathBuf> {
    std::env::var_os("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".claude")))
        .ok_or_else(|| anyhow!("neither `CLAUDE_CONFIG_DIR` nor `HOME` is set"))
}

/// The writer of the two places of the clone at `cfg`'s workspace root.
pub(crate) fn writer(cfg: &Config) -> Result<Writer> {
    let clone = AbsPath::new(std::path::absolute(&cfg.workspace.path)?)?;
    let config = AbsPath::new(std::path::absolute(host_config()?)?)?;
    let git = AbsPath::new(std::path::absolute(git::common_dir(clone.as_path())?)?)?;
    let denied = agent::denied_for_aggregating(cfg, &clone)?;
    Writer::new(&config, &clone, &git, &denied)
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

/// What the bound seat gives the places the generator reaches, from the
/// binding record alone: the key rows it holds, the record, the layout of
/// those rows under the guard, and the registrations its hook rows give.
pub(crate) struct Given {
    pub(crate) rows:   Rows,
    pub(crate) record: seat::Recorded,
    pub(crate) laid:   Layout,
    /// The guarded keys of the seat's lists, each passed by the guard again
    /// as the record was read.
    lists:             Vec<ListGiven>,
    pub(crate) hooks:  Vec<Writable<UserHook>>,
    pub(crate) root:   PathBuf,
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
        let rows = record.rows()?;
        let root = std::path::absolute(&cfg.workspace.path)?;
        let hooks = user_registrations(&record.user_hooks()?, &root);
        // A produced value is kept as `put` wrote it into the user settings,
        // so a whole write lays it again rather than taking it away.
        let held = writer(cfg)?.held(Reachable::UserSettings)?;
        let produced: BTreeMap<String, SurfaceValue> = rows
            .keys()
            .iter()
            .filter(|(_, r)| r.value() == Some(&SurfaceValue::Produced))
            .filter_map(|(id, r)| {
                let at = value_at(&held, &path(r)?)?;
                Some((id.clone(), value_of(r.form(), at)?))
            })
            .collect();
        let guarded = guard(cfg);
        let laid = match layout(&guarded, &rows, &record.values(), &produced) {
            Ok(l) => l,
            Err(refused) => {
                for line in refused {
                    out.line(line);
                }
                return Ok(None);
            },
        };
        let lists = match guarded.lists(record.lists()) {
            Ok(l) => l,
            Err(refused) => {
                for line in refused {
                    out.refuse(line);
                }
                return Ok(None);
            },
        };
        Ok(Some(Self {
            rows,
            record,
            laid,
            lists,
            hooks,
            root,
        }))
    }

    /// The whole set the seat gives `place`.
    pub(crate) fn owned(&self, place: Reachable) -> PlaceGiven {
        self.laid
            .given(place, self.lists.clone(), self.hooks.clone())
    }

    /// What the home's record names of this write.
    fn by(&self) -> WrittenBy {
        written_by(&self.record, self.root.display().to_string())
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
    let Some(record) = bound(cfg, out)? else {
        return Ok(Outcome::Ok);
    };
    let Some(given) = Given::read(cfg, manifest, record, out)? else {
        return Ok(Outcome::Exit(1));
    };
    let writer = writer(cfg)?;
    for place in [Reachable::UserSettings, Reachable::ProjectSettings] {
        writer
            .write(place, given.owned(place))
            .with_context(|| format!("writing {}", place.as_str()))?;
    }
    // The home's user settings are this clone's seat's now, and the record
    // says so for the other clones on the home.
    writer.set_home(given.by())?;
    Ok(Outcome::Ok)
}

/// The regen's registrations: each of `entries`, a registration of a wrapper
/// this run wrote, given to the clone's local file as a writable key of the
/// wrapper's route by the read of the wrappers homma wrote, each of homma's of
/// a `<repo>` side in `rewritten` or whose wrapper is gone taken away there
/// first, and every one of homma's swept out of the shared file. Written
/// whether or not a seat is bound, and leaving the record of the local file as
/// it is. An entry whose file carries no mark of homma's is named and not
/// registered.
pub(crate) fn register(
    cfg: &Config,
    entries: &[(String, String, String)],
    rewritten: Vec<String>,
) -> Result<Vec<String>> {
    // The regen leaves the record of the local file as it is and reads no
    // record, so a workspace that is no git repository is regenerated all
    // the same. The user settings are no file of the regen's.
    let clone = AbsPath::new(std::path::absolute(&cfg.workspace.path)?)?;
    let denied = agent::denied_for_aggregating(cfg, &clone)?;
    let writer = ClonePlaces::new(&clone, None, &denied)?;
    let wrappers = Wrappers::read(&writer.hooks()?);
    let mut given = Vec::new();
    let mut unregistered = Vec::new();
    for (event, matcher, command) in entries {
        match wrappers.registration(event, matcher, command) {
            Some(w) => given.push(w),
            None => {
                unregistered.push(format!(
                    "`{command}` runs no wrapper homma wrote under `.claude/hooks/`; not \
                     registered"
                ));
            },
        }
    }
    writer.regen(wrappers.local(given, rewritten), &wrappers.shared())?;
    Ok(unregistered)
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
