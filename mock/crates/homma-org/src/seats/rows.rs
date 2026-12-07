//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The rows of homma's kinds, as read: a seat, a class and a role, each with the
//! file it was read from, so a refusal names where to look.

use std::collections::BTreeMap;
use std::ops::Deref;

use serde::Serialize;

/// A list of class ids that is never empty, made by the load alone.
///
/// Its constructor is not public and it has no `Default`, no `Deserialize` and
/// no `From` of anything, so nothing past the load holds an empty list of
/// classes. It reads as a slice of the ids.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct ClassList(Vec<String>);

impl ClassList {
    /// The list of `ids`, sorted and without repeats, so a seat is the same
    /// for every order of its classes; nothing where it is empty.
    pub(crate) fn new(mut ids: Vec<String>) -> Option<Self> {
        ids.sort();
        ids.dedup();
        if ids.is_empty() { None } else { Some(Self(ids)) }
    }

    /// The ids, as a slice.
    pub fn as_slice(&self) -> &[String] {
        &self.0
    }
}

impl Deref for ClassList {
    type Target = [String];

    fn deref(&self) -> &[String] {
        &self.0
    }
}

/// What a role names past the load: a seat's id, or a non-empty list of class
/// ids. A role naming both, neither or an empty list is refused by the load
/// and never becomes one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoleTarget {
    /// The seat row of this id.
    Seat(String),
    /// The classes a seat is formed from.
    Classes(ClassList),
}

/// A `seat` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeatRow {
    /// The row's id.
    pub id:          String,
    /// The classes it holds.
    pub classes:     ClassList,
    /// The identity its sessions work under, a handle or an alias.
    pub identity:    Option<String>,
    /// The class whose agent facet its main thread runs.
    pub agent:       Option<String>,
    /// Its answers to clashes of surface values, ids of `surface_value` rows.
    pub answers:     Vec<String>,
    /// What it is.
    pub description: String,
    /// The file the row was read from.
    pub file:        String,
}

/// A `seat_class` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassRow {
    /// The row's id.
    pub id:          String,
    /// The persona template its agent file is generated from, its agent facet.
    pub agent:       Option<String>,
    /// The classes a seat holding it may dispatch.
    pub dispatches:  Vec<String>,
    /// The surface values it gives, ids of `surface_value` rows.
    pub values:      Vec<String>,
    /// The guarded lists it gives, names under `[surface] lists`.
    pub lists:       Vec<String>,
    /// What it gives.
    pub description: String,
    /// The file the row was read from.
    pub file:        String,
}

/// A `role` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleRow {
    /// The row's id.
    pub id:          String,
    /// The seat or the classes it names.
    pub target:      RoleTarget,
    /// What it is for.
    pub description: String,
    /// The file the row was read from.
    pub file:        String,
}

/// Every row of homma's kinds, by kind and id.
///
/// Read through the registry's environment over the content repository and
/// nothing else; past the load's checks, a role is a [`RoleTarget`] and a
/// seat's classes a [`ClassList`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rows {
    pub(crate) seats:   BTreeMap<String, SeatRow>,
    pub(crate) classes: BTreeMap<String, ClassRow>,
    pub(crate) roles:   BTreeMap<String, RoleRow>,
    pub(crate) keys:    BTreeMap<String, crate::surface_keys::KeyRow>,
    pub(crate) values:  BTreeMap<String, crate::surface_keys::ValueRow>,
    pub(crate) lists:   BTreeMap<String, crate::surface_keys::GuardedList>,
}

impl Rows {
    /// The surface key rows a start read, from their row forms as the binding
    /// record holds them, each read back through the read of a row; or each
    /// refusal of them. Nothing else of the rows is held.
    pub fn recorded(
        forms: &[crate::surface_keys::KeyRowForm],
    ) -> Result<Self, Vec<super::Refusal>> {
        let mut rows = Self::default();
        let mut refused = Vec::new();
        for form in forms {
            match form.read() {
                Ok(row) => {
                    rows.keys.insert(row.id().as_str().to_string(), row);
                },
                Err(r) => refused.extend(r),
            }
        }
        if refused.is_empty() { Ok(rows) } else { Err(refused) }
    }

    /// The guarded lists `[surface] lists` names, read, by name.
    pub const fn lists(&self) -> &BTreeMap<String, crate::surface_keys::GuardedList> {
        &self.lists
    }

    /// The surface values, by id.
    pub const fn values(&self) -> &BTreeMap<String, crate::surface_keys::ValueRow> {
        &self.values
    }

    /// The surface keys, by id.
    pub const fn keys(&self) -> &BTreeMap<String, crate::surface_keys::KeyRow> {
        &self.keys
    }

    /// The seats, by id.
    pub const fn seats(&self) -> &BTreeMap<String, SeatRow> {
        &self.seats
    }

    /// The classes, by id.
    pub const fn classes(&self) -> &BTreeMap<String, ClassRow> {
        &self.classes
    }

    /// The roles, by id.
    pub const fn roles(&self) -> &BTreeMap<String, RoleRow> {
        &self.roles
    }
}
