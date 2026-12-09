//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The guard: a row whose key lies under a guarded entry is refused, and a
//! row it passes becomes the only key the place writer takes.
//!
//! The entries are homma's guarded list, a data file taken from the vendor's
//! published list of settings and variables at the host version it names,
//! and the entries `[surface] guarded` adds, which never take one away.

use std::sync::LazyLock;

use homma_api::AddedEntry;
use homma_api::surface_keys::Form;
use serde::Deserialize;

use super::route::{List, Permission, Route, Row, Side};
use super::{KeyLevels, KeyRow, ListKey, Mark, Registered, Said, Shown, Writable};
use crate::seats::Rows;

/// homma's guarded list, as its data file is written.
pub const GUARDED: &str = include_str!("../../data/guarded.toml");

/// One guarded entry: the levels a guarded key starts with, compared exactly,
/// as the host's keys are; a variable's entry is its one name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GuardEntry {
    levels:   KeyLevels,
    /// Whether it is an entry of homma's list of variables, which guards a
    /// variable by its name and no setting.
    variable: bool,
}

impl GuardEntry {
    /// The entry of these levels, as homma's list of settings or `[surface]
    /// guarded` read them.
    pub(crate) const fn new(levels: Vec<String>) -> Self {
        Self {
            levels:   KeyLevels::read(levels),
            variable: false,
        }
    }

    /// The entry of the variable `name`, as homma's list of variables reads
    /// it.
    fn variable(name: String) -> Self {
        Self {
            levels:   KeyLevels::read(vec![name]),
            variable: true,
        }
    }

    /// The levels, outermost first.
    pub fn as_slice(&self) -> &[String] {
        self.levels.as_slice()
    }

    /// The levels, as a line prints them.
    pub const fn levels(&self) -> &KeyLevels {
        &self.levels
    }
}

/// The guarded entries, and the host version homma's list was taken at.
///
/// Beside the entries, a setting under `env` is refused: the `env` of a
/// settings file is where a variable is written, and a variable is a row of
/// its own form, guarded by its exact name and written from one source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guarded {
    entries:      Vec<GuardEntry>,
    env:          GuardEntry,
    host_version: &'static str,
}

/// The level of a settings file every variable is written under.
const ENV: &str = "env";

/// The level of a settings file the host's permission lines lie under, in an
/// `allow` and a `deny` beneath it.
pub(crate) const PERMISSIONS: &str = "permissions";

/// The data file's fields.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Data {
    host_version: String,
    settings:     Vec<Vec<String>>,
    variables:    Vec<String>,
}

static SHIPPED: LazyLock<Guarded> = LazyLock::new(|| {
    let data: Data = toml::from_str(GUARDED)
        .unwrap_or_else(|e| panic!("homma's guarded list does not read, at {:?}", e.span()));
    let mut entries: Vec<GuardEntry> = data.settings.into_iter().map(GuardEntry::new).collect();
    entries.extend(data.variables.into_iter().map(GuardEntry::variable));
    Guarded {
        entries,
        env: GuardEntry::new(vec![ENV.to_string()]),
        host_version: String::leak(data.host_version),
    }
});

impl Guarded {
    /// homma's guarded list alone.
    pub fn shipped() -> &'static Self {
        &SHIPPED
    }

    /// This list with the entries `[surface] guarded` adds after its own.
    #[must_use]
    pub fn with_added(&self, added: &[AddedEntry]) -> Self {
        let mut entries = self.entries.clone();
        entries.extend(added.iter().map(|a| GuardEntry::new(a.levels().to_vec())));
        Self {
            entries,
            env: self.env.clone(),
            host_version: self.host_version,
        }
    }

    /// The host version homma's list was taken at.
    pub const fn host_version(&self) -> &'static str {
        self.host_version
    }

    /// The level under which every setting is refused, beside the entries.
    pub const fn env(&self) -> &GuardEntry {
        &self.env
    }

    /// The entries, homma's first and then the added ones, in the order given.
    pub fn entries(&self) -> &[GuardEntry] {
        &self.entries
    }

    /// Whether a settings key at `levels` lies under an entry, its first
    /// levels equal to the entry's, compared exactly. An entry of homma's list
    /// of variables guards a variable and covers no settings key; an entry
    /// `[surface] guarded` adds may name either, and covers one.
    pub fn covers_setting(&self, levels: &[String]) -> bool {
        self.entries
            .iter()
            .filter(|e| !e.variable)
            .any(|e| levels.starts_with(e.as_slice()))
    }

    /// The row's key as a key of the row's route the writer takes, or the
    /// entry it lies under: for a setting under `env`, `env` itself.
    pub fn pass(&self, row: &KeyRow) -> Result<Writable<Row>, &GuardEntry> {
        let levels = row.key().as_slice();
        if row.form() == Form::Setting && levels.starts_with(self.env.as_slice()) {
            return Err(&self.env);
        }
        match self
            .entries
            .iter()
            .find(|e| levels.starts_with(e.as_slice()))
        {
            Some(entry) => Err(entry),
            None => Ok(Writable::passed(row.key().clone(), Answered(()))),
        }
    }

    /// A guarded list's key as a key of the list's route the writer takes,
    /// where it lies under a setting entry, and none where it lies under
    /// none.
    pub(super) fn pass_list(&self, key: ListKey) -> Option<Writable<List>> {
        // A permission line has a route of its own, so no list's key lies under `permissions`.
        let own = key.as_slice().first().map(String::as_str) == Some(PERMISSIONS);
        (!own && self.covers_setting(key.as_slice())).then(|| Writable::passed(key, Answered(())))
    }

    /// A side of the permission lines as a key of its route the writer takes,
    /// where `permissions` lies under a setting entry, and none where it lies
    /// under none.
    pub(super) fn pass_permission(&self, side: Side) -> Option<Writable<Permission>> {
        self.covers_setting(&[PERMISSIONS.to_string(), side.level().to_string()])
            .then(|| Writable::passed(side, Answered(())))
    }

    /// A registration as a key of its route `R`, a user hook registration's
    /// or a wrapper's: each lies under `hooks`, an entry of homma's list, and
    /// `[surface] guarded` takes no entry away, so the guard answers by the
    /// route alone and refuses none.
    pub(super) const fn pass_registration<R: Route<Key = Registered>>(
        registered: Registered,
    ) -> Writable<R> {
        Writable::passed(registered, Answered(()))
    }
}

/// The guard's answer that a key passed for its route. Only this module makes
/// one, so every writable key of every route is the guard's.
pub(super) struct Answered(());

/// One line for each row of `rows` whose key the guard refuses, naming the
/// key, the row's place and the entry it lies under.
pub fn refused_by(guarded: &Guarded, rows: &Rows) -> Vec<Shown> {
    rows.keys()
        .values()
        .filter_map(|row| {
            let entry = guarded.pass(row).err()?;
            Some(
                Shown::line()
                    .said(Said::REFUSED)
                    .levels(row.key())
                    .open(Mark::OPEN_PAREN)
                    .place(row.place())
                    .close(Mark::CLOSE_PAREN_COLON)
                    .said(Said::IT_LIES_UNDER)
                    .levels(entry.levels())
                    .close(Mark::SEMICOLON)
                    .said(Said::GUARDED_IS_WRITTEN_ELSEWHERE),
            )
        })
        .collect()
}
