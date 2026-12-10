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

use serde::Deserialize;

use super::record::Held;
use super::registrations::WrapperSet;
use super::route::{List, Permission, Side, UserHook};
use super::{
    Guarded,
    Laid,
    Layout,
    ListShape,
    PERMISSIONS,
    Put,
    ReachedPlace,
    Said,
    Shown,
    Writable,
    WrittenBy,
};
use crate::seats::ComposedSeat;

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

/// The calls of the composed seat as the binding record holds them: the lines
/// allowed and the lines denied, each with the classes that gave it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordedCalls {
    allowed: BTreeMap<String, Vec<String>>,
    denied:  BTreeMap<String, Vec<String>>,
}

impl RecordedList {
    /// The path of the key in the user settings, outermost level first.
    pub fn key(&self) -> &[String] {
        &self.key
    }

    /// How the key's items are spelled in a settings file.
    pub const fn shape(&self) -> ListShape {
        self.shape
    }

    /// Every guarded key of a composed seat in the form the binding record holds it, so a seat that
    /// is not bound is given through the same guard and the same layout as the bound one. Built
    /// from a composed seat alone: the items of a list a caller made itself are no seat's.
    pub fn of_seat(seat: &ComposedSeat) -> Vec<Self> {
        seat.lists()
            .iter()
            .map(|list| {
                Self {
                    key:     list.key.clone(),
                    shape:   list.shape,
                    allowed: list.allowed.clone(),
                    denied:  list.denied.clone(),
                }
            })
            .collect()
    }
}

impl RecordedCalls {
    /// Whether the seat's calls deny the line `line`, written as the denial gives it.
    pub fn denies(&self, line: &str) -> bool {
        self.denied.contains_key(line)
    }

    /// The calls of a composed seat in the form the binding record holds them. Built from a
    /// composed seat alone: the items a caller made itself are no seat's.
    pub fn of(seat: &ComposedSeat) -> Self {
        let calls = seat.calls();
        Self {
            allowed: calls.allowed.clone(),
            denied:  calls.denied.clone(),
        }
    }
}

/// One side of the permission lines the guard passed, with its lines as a
/// settings file spells them, set whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionGiven {
    key:   Writable<Permission>,
    lines: serde_json::Value,
}

impl PermissionGiven {
    /// The side, as the guard passed it.
    pub const fn key(&self) -> &Writable<Permission> {
        &self.key
    }

    /// The lines, as a settings file spells them: an array of text.
    pub const fn items(&self) -> &serde_json::Value {
        &self.lines
    }

    /// The count of the lines the side allows and of those it denies: the side is the one that
    /// says which, so the lines of `permissions.allow` are all allowed and those of
    /// `permissions.deny` all denied.
    pub fn counts(&self) -> (usize, usize) {
        let n = self.lines.as_array().map_or(0, Vec::len);
        match self.key.key() {
            Side::Allow => (n, 0),
            Side::Deny => (0, n),
        }
    }
}

/// One guarded key of the seat's lists the guard passed, with its items as a
/// settings file spells them, set whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListGiven {
    key:     Writable<List>,
    items:   serde_json::Value,
    allowed: usize,
    denied:  usize,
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

    /// The count of the items the key allows and of those it denies, taken from the side of the
    /// composed seat each item came from and never from the shape of the items or the name of the
    /// key.
    pub const fn counts(&self) -> (usize, usize) {
        (self.allowed, self.denied)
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
        // Each key with its items and the count of those allowed and those denied, which come from
        // the side of the composed seat the items were on.
        let passed = |levels: Vec<String>, items: serde_json::Value, counts: (usize, usize)| {
            (levels, items, counts)
        };
        let mut set = Vec::new();
        for l in recorded {
            match l.shape {
                ListShape::Items => {
                    set.push(passed(
                        l.key.clone(),
                        items(&l.allowed),
                        (l.allowed.len(), 0),
                    ));
                },
                ListShape::Sides => {
                    for (side, m, counts) in [
                        ("allow", &l.allowed, (l.allowed.len(), 0)),
                        ("deny", &l.denied, (0, l.denied.len())),
                    ] {
                        let mut key = l.key.clone();
                        key.push(side.to_string());
                        set.push(passed(key, items(m), counts));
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
                    set.push(passed(
                        l.key.clone(),
                        serde_json::Value::Object(switched),
                        (l.allowed.len(), l.denied.len()),
                    ));
                },
            }
        }
        // Each key, its side's level beneath it where the list has sides,
        // passes through the guard as the list's route's.
        // The lines under `permissions` reach the writer by the route of a permission line, from
        // `permissions`, so no list's key lies there.
        let set: Vec<_> = set
            .into_iter()
            .filter(|(levels, ..)| levels.first().map(String::as_str) != Some(PERMISSIONS))
            .collect();
        let count = set.len();
        let given: Vec<ListGiven> = set
            .into_iter()
            .filter_map(|(levels, items, (allowed, denied))| {
                self.pass_list(ListKey(levels)).map(|key| {
                    ListGiven {
                        key,
                        items,
                        allowed,
                        denied,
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

impl Guarded {
    /// The two sides of the permission lines `recorded` and `calls` give, each
    /// as a key of the permission route: `permissions.allow` is the allow lines
    /// of the recorded lists under `permissions` and the allowed calls, less
    /// every denied line; `permissions.deny` is the denied calls and any deny
    /// line a recorded list holds there. Nothing is given where the record
    /// holds no list under `permissions` and no call. Where the guard passes
    /// none of a side, nothing is given and one line counts them, naming none.
    pub fn permissions(
        &self,
        recorded: &[RecordedList],
        calls: &RecordedCalls,
    ) -> Result<Vec<PermissionGiven>, Shown> {
        let under: Vec<&RecordedList> = recorded
            .iter()
            .filter(|l| l.key.first().map(String::as_str) == Some(PERMISSIONS))
            .collect();
        if under.is_empty() && calls.allowed.is_empty() && calls.denied.is_empty() {
            return Ok(Vec::new());
        }
        let mut denied: BTreeSet<&String> = calls.denied.keys().collect();
        denied.extend(under.iter().flat_map(|l| l.denied.keys()));
        let mut allowed: BTreeSet<&String> = calls.allowed.keys().collect();
        allowed.extend(under.iter().flat_map(|l| l.allowed.keys()));
        allowed.retain(|l| !denied.contains(*l));
        let array = |lines: BTreeSet<&String>| {
            serde_json::Value::Array(
                lines
                    .into_iter()
                    .cloned()
                    .map(serde_json::Value::String)
                    .collect(),
            )
        };
        let sides = [(Side::Allow, array(allowed)), (Side::Deny, array(denied))];
        let count = sides.len();
        let given: Vec<PermissionGiven> = sides
            .into_iter()
            .filter_map(|(side, lines)| {
                self.pass_permission(side).map(|key| {
                    PermissionGiven {
                        key,
                        lines,
                    }
                })
            })
            .collect();
        if given.len() < count {
            return Err(Shown::line()
                .count(count - given.len())
                .said(Said::LIST_KEYS_OF_THE_RECORD_UNDER_NO_ENTRY));
        }
        Ok(given)
    }
}

/// What a place is given by one run of the place writer.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaceGiven {
    laid:        Vec<Laid>,
    lists:       Vec<ListGiven>,
    permissions: Vec<PermissionGiven>,
    hooks:       Option<Vec<Writable<UserHook>>>,
    wrappers:    Option<WrapperSet>,
    whole:       bool,
    by:          Option<WrittenBy>,
    kept:        Vec<Held>,
}

impl PlaceGiven {
    /// What the regen gives the local file: its registrations alone.
    pub(crate) const fn of_regen(wrappers: WrapperSet) -> Self {
        Self {
            laid:        Vec::new(),
            lists:       Vec::new(),
            permissions: Vec::new(),
            hooks:       None,
            wrappers:    Some(wrappers),
            whole:       false,
            by:          None,
            kept:        Vec::new(),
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

    /// The two sides of the permission lines, each set whole.
    pub fn permissions(&self) -> &[PermissionGiven] {
        &self.permissions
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
            .chain(
                self.permissions
                    .iter()
                    .map(|p| Held::Setting(p.key().path())),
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
        place: ReachedPlace,
        lists: Vec<ListGiven>,
        permissions: Vec<PermissionGiven>,
        hooks: Vec<Writable<UserHook>>,
        by: WrittenBy,
    ) -> PlaceGiven {
        let user = place == self.user();
        PlaceGiven {
            laid:        self.at(place).to_vec(),
            lists:       if user { lists } else { Vec::new() },
            permissions: if user { permissions } else { Vec::new() },
            hooks:       user.then_some(hooks),
            wrappers:    None,
            whole:       true,
            by:          user.then_some(by),
            kept:        self.kept().to_vec(),
        }
    }

    /// The set a `put` of the row `id` gives `place`: its key alone, added to
    /// what the record holds.
    pub fn one(&self, place: ReachedPlace, id: &str) -> PlaceGiven {
        PlaceGiven {
            laid:        self
                .at(place)
                .iter()
                .filter(|l| l.row().as_str() == id)
                .cloned()
                .collect(),
            lists:       Vec::new(),
            permissions: Vec::new(),
            hooks:       None,
            wrappers:    None,
            whole:       false,
            by:          None,
            kept:        Vec::new(),
        }
    }
}
