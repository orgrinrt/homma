//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The rows of homma's kinds, as read: a seat, a class and a role, each with the
//! file it was read from, so a refusal names where to look.

use std::collections::BTreeMap;

/// A `seat` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeatRow {
    /// The row's id.
    pub id:          String,
    /// The classes it holds, in the order the row lists them.
    pub classes:     Vec<String>,
    /// The identity its sessions work under, a handle or an alias.
    pub identity:    Option<String>,
    /// The class whose agent facet its main thread runs.
    pub agent:       Option<String>,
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
    /// What it gives.
    pub description: String,
    /// The file the row was read from.
    pub file:        String,
}

/// A `role` row, as written: it may name a seat, classes, both or neither, which
/// the check refuses all but one of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleRow {
    /// The row's id.
    pub id:          String,
    /// The seat it names.
    pub seat:        Option<String>,
    /// The classes it names, `None` where the row has no `classes`.
    pub classes:     Option<Vec<String>>,
    /// What it is for.
    pub description: String,
    /// The file the row was read from.
    pub file:        String,
}

/// Every row of homma's kinds, by kind and id.
///
/// Read through the registry's environment over the content repository and
/// nothing else; past the check, a role is a [`super::RoleTarget`] and a seat's
/// classes a non-empty list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rows {
    pub(crate) seats:   BTreeMap<String, SeatRow>,
    pub(crate) classes: BTreeMap<String, ClassRow>,
    pub(crate) roles:   BTreeMap<String, RoleRow>,
}

impl Rows {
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
