//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The composed seat: what a seat's classes add up to, made by the check alone.
//!
//! **Its constructor is not public**, and it has no `Default`, no `Deserialize`
//! and no `From` of anything, since each would be a second constructor no check
//! ran for. Everything generated from a seat takes one, so nothing is generated
//! from a seat that did not pass. It serialises, for the binding record.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use super::compose::{Given, Items};
use super::rows::ClassList;
use super::steps::{Access, PlannedStep};
use crate::surface_keys::{ListShape, PERMISSIONS, RowId, SurfaceValue};

/// Which seat a composed seat is: a seat row's, or one formed from a role's
/// classes, which has no row of its own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SeatOf {
    /// The seat row of this id.
    Seat(String),
    /// Formed from the classes the role of this id names.
    Formed(String),
}

/// The identity a seat works under as `resolve` gave it at the check: the handle of the catalogue's
/// entry the seat's identity names, and the entry's agent address, the first the catalogue's index
/// of agent addresses holds for it, none for an entry that holds no address. Made by the check
/// alone, and what the binding record holds, so a later verb answers from it and resolves nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ResolvedIdentity {
    handle:  String,
    address: Option<String>,
}

impl ResolvedIdentity {
    /// The identity of the entry `handle`, with `address`. Not public: the check is the only maker.
    pub(crate) const fn new(handle: String, address: Option<String>) -> Self {
        Self {
            handle,
            address,
        }
    }
}

/// What a seat's classes add up to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ComposedSeat {
    of:              SeatOf,
    classes:         ClassList,
    identity:        Option<ResolvedIdentity>,
    agent:           Option<Given<String>>,
    dispatches:      Items<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    values:          BTreeMap<String, Given<SurfaceValue>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    lists:           Vec<ComposedList>,
    // Written where empty too, as the start's fields are: a record with no calls is one an earlier
    // build wrote.
    calls:           Items<String>,
    // The removals its classes give, the kept ones on the denying side; written where empty too, as
    // the calls are: a record with none is one an earlier build wrote.
    removals:        Items<String>,
    // The fields a start reads back are always written, empty or not: a record that holds none of
    // them is one an earlier build wrote, and the read refuses it.
    plan:            Vec<PlannedStep>,
    reads:           Vec<String>,
    pushes:          Vec<String>,
    prompt_fields:   Vec<String>,
    repository_rows: Vec<ComposedRepository>,
}

/// A repository a seat needs as the check read its row: what a clone is made from, and where it
/// lies, so a later verb answers from the binding record and never from the rows as they then
/// stand.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ComposedRepository {
    /// The `repository` row's id.
    pub id:        String,
    /// The address git clones it from.
    pub remote:    String,
    /// The directory under the content repository's root its clone lies in.
    pub directory: String,
}

/// One guarded key of a seat's composed guarded lists: how it is spelled, the
/// items given and the items written as denied, each with the classes that
/// gave it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ComposedList {
    /// The guarded key's levels.
    pub key:     Vec<String>,
    /// How its items are spelled.
    pub shape:   ListShape,
    /// The items given.
    pub allowed: BTreeMap<String, Vec<String>>,
    /// The items written as denied.
    pub denied:  BTreeMap<String, Vec<String>>,
}

/// Whether a guarded key is where the host's allow lines lie: `permissions` with its two sides, or
/// the `allow` side beneath it.
fn allow_side(key: &[String]) -> bool {
    match key {
        [p] => p == PERMISSIONS,
        [p, side] => p == PERMISSIONS && side == "allow",
        _ => false,
    }
}

impl ComposedSeat {
    /// The seat as the check composes it. Not public: the check is the only
    /// maker.
    pub(crate) const fn new(
        of: SeatOf,
        classes: ClassList,
        identity: Option<ResolvedIdentity>,
        agent: Option<Given<String>>,
        dispatches: Items<String>,
        values: BTreeMap<String, Given<SurfaceValue>>,
    ) -> Self {
        Self {
            of,
            classes,
            identity,
            agent,
            dispatches,
            values,
            lists: Vec::new(),
            calls: Items {
                allowed: BTreeMap::new(),
                denied:  BTreeMap::new(),
            },
            removals: Items {
                allowed: BTreeMap::new(),
                denied:  BTreeMap::new(),
            },
            plan: Vec::new(),
            reads: Vec::new(),
            pushes: Vec::new(),
            prompt_fields: Vec::new(),
            repository_rows: Vec::new(),
        }
    }

    /// The same seat with what its classes give of a start: the plan of its steps, the
    /// repositories it reads and pushes to with their rows, and the prompt fields. Not public, as
    /// `new`.
    pub(crate) fn with_start(
        mut self,
        plan: Vec<PlannedStep>,
        reads: Vec<String>,
        pushes: Vec<String>,
        prompt_fields: Vec<String>,
        repository_rows: Vec<ComposedRepository>,
    ) -> Self {
        self.plan = plan;
        self.reads = reads;
        self.pushes = pushes;
        self.prompt_fields = prompt_fields;
        self.repository_rows = repository_rows;
        self
    }

    /// The rows of the repositories the seat needs, by id, as the check read them.
    pub fn repository_rows(&self) -> &[ComposedRepository] {
        &self.repository_rows
    }

    /// The steps a start of this seat runs, in the plan's order: the steps that do not wait on
    /// the prompt, then those that do.
    pub fn plan(&self) -> &[PlannedStep] {
        &self.plan
    }

    /// The fields a start prompt of this seat must carry, sorted.
    pub fn prompt_fields(&self) -> &[String] {
        &self.prompt_fields
    }

    /// The repositories the seat needs, each with how: pushed where any class pushes to it, and
    /// read otherwise.
    pub fn needs(&self) -> BTreeMap<String, Access> {
        let mut needs: BTreeMap<String, Access> = self
            .reads
            .iter()
            .map(|r| (r.clone(), Access::Read))
            .collect();
        for r in &self.pushes {
            needs.insert(r.clone(), Access::Push);
        }
        needs
    }

    /// The same seat with its composed guarded lists. Not public, as `new`.
    pub(crate) fn with_lists(mut self, lists: Vec<ComposedList>) -> Self {
        self.lists = lists;
        self
    }

    /// Its guarded lists, composed, one guarded key an entry, sorted by key.
    pub fn lists(&self) -> &[ComposedList] {
        &self.lists
    }

    /// The same seat with the calls its classes give. Not public, as `new`.
    pub(crate) fn with_calls(mut self, calls: Items<String>) -> Self {
        self.calls = calls;
        self
    }

    /// The calls its classes give: the lines of each tool row on the allowing side, each with the
    /// classes that gave it, and the lines of each denial on the denying side. A line both allowed
    /// and denied is on the denying side alone.
    pub const fn calls(&self) -> &Items<String> {
        &self.calls
    }

    /// The same seat with the removals its classes give. Not public, as `new`.
    pub(crate) fn with_removals(mut self, removals: Items<String>) -> Self {
        self.removals = removals;
        self
    }

    /// The removals its classes give: each removal row a start of the seat takes away, with the
    /// classes that gave it, and each removal a class keeps, on the denying side, with the classes
    /// that keep it. A removal both given and kept is on the denying side alone.
    pub const fn removals(&self) -> &Items<String> {
        &self.removals
    }

    /// The lines under `permissions.allow` the seat is given: the allow lines of its guarded lists
    /// with its allowed calls, less every denied line, sorted.
    pub fn permission_allow(&self) -> Vec<String> {
        let mut lines: BTreeSet<&String> = self.calls.allowed.keys().collect();
        for list in self.lists.iter().filter(|l| allow_side(&l.key)) {
            lines.extend(list.allowed.keys());
        }
        lines.retain(|l| !self.calls.denied.contains_key(*l));
        lines.into_iter().cloned().collect()
    }

    /// The lines under `permissions.deny` the seat is given: its denied calls, sorted.
    pub fn permission_deny(&self) -> Vec<String> {
        self.calls.denied.keys().cloned().collect()
    }

    /// Whether its guarded lists spell the same lines as `other`'s: each
    /// guarded key, how its items are spelled, and the items given and
    /// denied, whichever classes gave them.
    pub fn allows_as(&self, other: &Self) -> bool {
        /// One guarded list as it is compared: its key, how its items are spelled, and the
        /// items given and denied.
        #[derive(PartialEq)]
        struct Spelled<'a> {
            key:     &'a [String],
            shape:   &'a ListShape,
            allowed: Vec<&'a String>,
            denied:  Vec<&'a String>,
        }
        fn spelled(seat: &ComposedSeat) -> Vec<Spelled<'_>> {
            seat.lists
                .iter()
                .map(|l| {
                    Spelled {
                        key:     l.key.as_slice(),
                        shape:   &l.shape,
                        allowed: l.allowed.keys().collect(),
                        denied:  l.denied.keys().collect(),
                    }
                })
                .collect()
        }
        spelled(self) == spelled(other)
    }

    /// The id of the row it is of: the seat row's, or the role's that forms
    /// it.
    pub fn row_id(&self) -> RowId {
        match &self.of {
            SeatOf::Seat(id) | SeatOf::Formed(id) => RowId::read(id.clone()),
        }
    }

    /// The surface values its classes give, by the id of the key row, each
    /// with the classes that gave it and whether an answer decided it.
    pub const fn values(&self) -> &BTreeMap<String, Given<SurfaceValue>> {
        &self.values
    }

    /// Which seat this is.
    pub const fn of(&self) -> &SeatOf {
        &self.of
    }

    /// The classes it was composed from, never empty.
    pub const fn classes(&self) -> &ClassList {
        &self.classes
    }

    /// The handle of the identity its sessions work under, where it has one.
    pub fn identity(&self) -> Option<&str> {
        self.identity.as_ref().map(|i| i.handle.as_str())
    }

    /// The agent address of the entry its identity names, the address a session posts under before
    /// any mark; none where the seat has no identity or the entry holds no address.
    pub fn address(&self) -> Option<&str> {
        self.identity.as_ref().and_then(|i| i.address.as_deref())
    }

    /// The agent facet its main thread runs, where a class gives one.
    pub const fn agent(&self) -> Option<&Given<String>> {
        self.agent.as_ref()
    }

    /// The classes it may dispatch.
    pub const fn dispatches(&self) -> &Items<String> {
        &self.dispatches
    }
}
