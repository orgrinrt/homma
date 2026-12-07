//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The binding record, as `bind` writes it and as a later verb reads it back.

use std::collections::BTreeMap;

use anyhow::{Context, Result};
use homma_api::session::RoleName;
use homma_org::seats::ComposedSeat;
use homma_org::surface_keys::SurfaceValue;
use serde::{Deserialize, Serialize};

/// The binding record: the role, the seat or the word `formed` with the
/// role's classes, the composed seat whole and a digest of the bytes of every
/// row file it was composed from.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(super) struct Record {
    pub(super) role:     String,
    pub(super) seat:     String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(super) classes:  Vec<String>,
    pub(super) digest:   String,
    pub(super) composed: toml::Value,
}

/// The binding record as a later verb reads it back: a typed, read-only form of
/// what `bind` wrote, never made but by reading one. A record of another shape
/// is refused by name rather than read as a seat that may dispatch nothing.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Recorded {
    pub(crate) role:     RoleName,
    pub(super) seat:     String,
    #[serde(default)]
    pub(super) classes:  Vec<String>,
    /// Written for a reader the design has not named yet; nothing reads it.
    #[serde(rename = "digest")]
    _digest:             String,
    pub(super) composed: RecordedSeat,
}

/// The composed seat as the record holds it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RecordedSeat {
    pub(super) of:         RecordedOf,
    classes:               Vec<String>,
    #[serde(default)]
    identity:              Option<String>,
    #[serde(default)]
    agent:                 Option<RecordedGiven>,
    pub(super) dispatches: RecordedItems,
    #[serde(default)]
    values:                BTreeMap<String, RecordedValue>,
}

/// A composed surface value as the record holds it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct RecordedValue {
    value:    SurfaceValue,
    from:     Vec<String>,
    answered: bool,
}

impl Recorded {
    /// The surface values the bound seat's classes give, by the id of the key
    /// row.
    pub(crate) fn values(&self) -> BTreeMap<String, SurfaceValue> {
        self.composed
            .values
            .iter()
            .map(|(k, v)| (k.clone(), v.value.clone()))
            .collect()
    }
}

/// Which seat the record holds: a seat row's, or one formed by a role.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum RecordedOf {
    Seat(String),
    Formed(String),
}

/// A composed value as the record holds it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RecordedGiven {
    value:    String,
    from:     Vec<String>,
    answered: bool,
}

/// A set family as the record holds it, each item with the classes that gave
/// it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RecordedItems {
    pub(super) allowed: BTreeMap<String, Vec<String>>,
    denied:             BTreeMap<String, Vec<String>>,
}

impl RecordedSeat {
    /// The composed seat `seat` in the record's form.
    pub(super) fn of_seat(seat: &ComposedSeat) -> Result<Self> {
        toml::Value::try_from(seat)
            .context("the composed seat as a record")?
            .try_into()
            .context("the composed seat read back as a record")
    }

    /// Whether the two hold the same seat, value by value.
    pub(super) fn same_as(&self, other: &Self) -> bool {
        let given = |a: &Option<RecordedGiven>, b: &Option<RecordedGiven>| {
            match (a, b) {
                (None, None) => true,
                (Some(a), Some(b)) => {
                    a.value == b.value && a.from == b.from && a.answered == b.answered
                },
                _ => false,
            }
        };
        self.of == other.of
            && self.classes == other.classes
            && self.identity == other.identity
            && given(&self.agent, &other.agent)
            && self.dispatches.allowed == other.dispatches.allowed
            && self.dispatches.denied == other.dispatches.denied
            && self.values == other.values
    }
}
