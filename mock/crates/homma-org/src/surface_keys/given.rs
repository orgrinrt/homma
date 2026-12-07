//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a place is given: the one set the engine's place writer takes, built
//! here and nowhere else, by the layout, the guard, the read of a hook row and
//! the read of the wrappers homma wrote.
//!
//! A guarded list's key reaches the set read back from the binding record,
//! which holds the composed lists of the seat a start bound, and goes through
//! the guard again as it is read: one that lies under no setting entry, a hand
//! edit of the record, is refused and nothing is given. The refusal counts
//! them and names none, since the read of the binding record builds no key's
//! levels and every line goes through the printer.

use std::collections::{BTreeMap, BTreeSet};

use homma_api::surface_keys::Reachable;
use serde::Deserialize;

use super::record::Held;
use super::registrations::WrapperSet;
use super::route::{List, UserHook};
use super::{Guarded, Laid, Layout, ListShape, Put, Said, Shown, Writable, WrittenBy};

/// A guarded list's key as the binding record holds it, past the guard: the
/// path in the user settings its items are set at. It is no key's levels, and
/// no line is built from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListKey(Vec<String>);

impl ListKey {
    /// The path, outermost level first.
    pub fn as_slice(&self) -> &[String] {
        &self.0
    }
}

/// One guarded key of the composed guarded lists as the binding record holds
/// it, read back from the record and never made but by that read.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordedList {
    key:     Vec<String>,
    shape:   ListShape,
    allowed: BTreeMap<String, Vec<String>>,
    denied:  BTreeMap<String, Vec<String>>,
}

/// One guarded key of the seat's lists the guard passed, with its items as a
/// settings file spells them, set whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListGiven {
    key:   Writable<List>,
    items: serde_json::Value,
}

impl ListGiven {
    /// The key, as the guard passed it.
    pub const fn key(&self) -> &Writable<List> {
        &self.key
    }

    /// The items, as a settings file spells them.
    pub const fn items(&self) -> &serde_json::Value {
        &self.items
    }
}

impl Guarded {
    /// The guarded keys `recorded` sets in the user settings, each with its
    /// items as a settings file spells them: an array of the items given; the
    /// `allow` and the `deny` beneath the key, each an array; or an object of
    /// each item and whether it is given. A guarded list's key passes where it
    /// lies under a setting entry; where any lies under none, nothing is
    /// given and one line counts them, naming none.
    pub fn lists(&self, recorded: &[RecordedList]) -> Result<Vec<ListGiven>, Shown> {
        let refused = recorded
            .iter()
            .filter(|l| !self.covers_setting(&l.key))
            .count();
        let refusal = |count: usize| {
            Shown::line()
                .count(count)
                .said(Said::LIST_KEYS_OF_THE_RECORD_UNDER_NO_ENTRY)
        };
        if refused > 0 {
            return Err(refusal(refused));
        }
        let items = |m: &BTreeMap<String, Vec<String>>| {
            serde_json::Value::Array(m.keys().cloned().map(serde_json::Value::String).collect())
        };
        let passed = |levels: Vec<String>, items: serde_json::Value| (levels, items);
        let mut set = Vec::new();
        for l in recorded {
            match l.shape {
                ListShape::Items => set.push(passed(l.key.clone(), items(&l.allowed))),
                ListShape::Sides => {
                    for (side, m) in [("allow", &l.allowed), ("deny", &l.denied)] {
                        let mut key = l.key.clone();
                        key.push(side.to_string());
                        set.push(passed(key, items(m)));
                    }
                },
                ListShape::Switches => {
                    let switched = l
                        .allowed
                        .keys()
                        .map(|i| (i.clone(), serde_json::Value::Bool(true)))
                        .chain(
                            l.denied
                                .keys()
                                .map(|i| (i.clone(), serde_json::Value::Bool(false))),
                        )
                        .collect();
                    set.push(passed(l.key.clone(), serde_json::Value::Object(switched)));
                },
            }
        }
        // Each key, its side's level beneath it where the list has sides,
        // passes through the guard as the list's route's.
        let count = set.len();
        let given: Vec<ListGiven> = set
            .into_iter()
            .filter_map(|(levels, items)| {
                self.pass_list(ListKey(levels)).map(|key| {
                    ListGiven {
                        key,
                        items,
                    }
                })
            })
            .collect();
        if given.len() < count {
            return Err(refusal(count - given.len()));
        }
        Ok(given)
    }
}

/// What a place is given by one run of the place writer.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaceGiven {
    laid:     Vec<Laid>,
    lists:    Vec<ListGiven>,
    hooks:    Option<Vec<Writable<UserHook>>>,
    wrappers: Option<WrapperSet>,
    whole:    bool,
    by:       Option<WrittenBy>,
    kept:     Vec<Held>,
}

impl PlaceGiven {
    /// What the regen gives the local file: its registrations alone.
    pub(crate) const fn of_regen(wrappers: WrapperSet) -> Self {
        Self {
            laid:     Vec::new(),
            lists:    Vec::new(),
            hooks:    None,
            wrappers: Some(wrappers),
            whole:    false,
            by:       None,
            kept:     Vec::new(),
        }
    }

    /// The clone and the seat a whole write of the user settings names in
    /// the home's record, in the same run that writes them; none for every
    /// other set, which leaves the home's record naming what it named.
    pub(crate) const fn by(&self) -> Option<&WrittenBy> {
        self.by.as_ref()
    }

    /// The regen's registrations of the wrappers it wrote, at the local file
    /// only.
    pub const fn wrappers(&self) -> Option<&WrapperSet> {
        self.wrappers.as_ref()
    }

    /// Whether the run writes the record of the place: a write and a `put`
    /// of a seat do, and the regen, whose registrations are the clone's and
    /// homma's by the mark of the file they name, leaves it as it is.
    pub const fn records(&self) -> bool {
        self.wrappers.is_none()
    }

    /// The rows' keys, as the layout lays them at the place.
    pub fn laid(&self) -> &[Laid] {
        &self.laid
    }

    /// The guarded keys of the seat's lists, each set whole.
    pub fn lists(&self) -> &[ListGiven] {
        &self.lists
    }

    /// The registrations the hook rows of the user place give, at the user
    /// settings only.
    pub fn hooks(&self) -> Option<&[Writable<UserHook>]> {
        self.hooks.as_deref()
    }

    /// The keys the set sets at the place, a value or a list.
    pub(crate) fn keys(&self) -> BTreeSet<Held> {
        self.laid
            .iter()
            .filter(|l| matches!(l.put(), Put::Set(_)))
            .filter_map(Laid::held)
            .chain(
                self.lists
                    .iter()
                    .map(|l| Held::Setting(l.key().path().as_slice().to_vec())),
            )
            .collect()
    }

    /// The key of every produced row no value was handed for: the set still
    /// gives it and sets nothing there, so the run leaves it as the file
    /// holds it, a whole write taking away no key of it a `put` set and
    /// recording none of it that no write of homma's set.
    pub(crate) fn kept(&self) -> BTreeSet<Held> {
        self.kept.iter().cloned().collect()
    }

    /// Whether the set is every key the rows give the place, as a write of
    /// the whole seat is, so a key or a registration the record holds that it
    /// does not give is taken away; a set of some, as `put` gives, adds what
    /// it sets to the record and takes nothing away.
    pub const fn whole(&self) -> bool {
        self.whole
    }
}

impl Layout {
    /// The whole set a write of the seat gives `place`: every key laid there,
    /// and at the user settings the guarded keys `lists`, the registrations
    /// `hooks` and the clone and the seat `by` the home's record names.
    pub fn given(
        &self,
        place: Reachable,
        lists: Vec<ListGiven>,
        hooks: Vec<Writable<UserHook>>,
        by: WrittenBy,
    ) -> PlaceGiven {
        let user = place == Reachable::UserSettings;
        PlaceGiven {
            laid:     self.at(place).to_vec(),
            lists:    if user { lists } else { Vec::new() },
            hooks:    user.then_some(hooks),
            wrappers: None,
            whole:    true,
            by:       user.then_some(by),
            kept:     self.kept().to_vec(),
        }
    }

    /// The set a `put` of the row `id` gives `place`: its key alone, added to
    /// what the record holds.
    pub fn one(&self, place: Reachable, id: &str) -> PlaceGiven {
        PlaceGiven {
            laid:     self
                .at(place)
                .iter()
                .filter(|l| l.row().as_str() == id)
                .cloned()
                .collect(),
            lists:    Vec::new(),
            hooks:    None,
            wrappers: None,
            whole:    false,
            by:       None,
            kept:     Vec::new(),
        }
    }
}
