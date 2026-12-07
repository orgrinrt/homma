//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The binding record, as `bind` writes it and as a later verb reads it back.

use std::collections::BTreeMap;

use anyhow::{Context, Result};
use homma_api::session::RoleName;
use homma_api::{AgentHook, AgentHooks, HandlerValue, HookPlace};
use homma_org::seats::{ComposedSeat, Rows};
use homma_org::surface_keys::{Guarded, KeyRowForm, ListShape, SurfaceValue};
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
    /// The hook rows of the user place as the bind read them.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(super) hooks:    Vec<RecordedHook>,
    /// The surface key rows the bind read, in their row form.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(super) keys:     Vec<KeyRowForm>,
}

/// A hook row of the user place as the record holds it: its event and the
/// row's own fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RecordedHook {
    event:   String,
    matcher: String,
    run:     String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    args:    Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    handler: BTreeMap<String, HandlerValue>,
}

impl RecordedHook {
    /// Every hook row of the user place `hooks` holds, in the record's form.
    pub(crate) fn of_user_place(hooks: &AgentHooks) -> Vec<Self> {
        hooks
            .iter()
            .filter(|(_, row)| row.place() == HookPlace::User)
            .map(|(event, row)| {
                Self {
                    event:   event.to_string(),
                    matcher: row.matcher().to_string(),
                    run:     row.run().to_string(),
                    args:    row.args().to_vec(),
                    handler: row.handler().clone(),
                }
            })
            .collect()
    }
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
    /// The digest of the files the seat was composed from, read first by a
    /// verb answering from the record.
    pub(super) digest:   String,
    pub(super) composed: RecordedSeat,
    #[serde(default)]
    hooks:               Vec<RecordedHook>,
    #[serde(default)]
    keys:                Vec<KeyRowForm>,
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
    #[serde(default)]
    lists:                 Vec<RecordedList>,
}

/// One guarded key of the composed guarded lists as the record holds it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct RecordedList {
    key:     Vec<String>,
    shape:   ListShape,
    allowed: BTreeMap<String, Vec<String>>,
    denied:  BTreeMap<String, Vec<String>>,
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
    /// The seat's id, or the word `formed` for a seat a role's classes form.
    pub(crate) fn seat(&self) -> &str {
        &self.seat
    }

    /// The surface values the bound seat's classes give, by the id of the key
    /// row.
    pub(crate) fn values(&self) -> BTreeMap<String, SurfaceValue> {
        self.composed
            .values
            .iter()
            .map(|(k, v)| (k.clone(), v.value.clone()))
            .collect()
    }

    /// The hook rows of the user place the bind read, each its event and its
    /// row, read again as a row is, or the first that does not read.
    pub(crate) fn user_hooks(&self) -> Result<Vec<(String, AgentHook)>> {
        self.hooks
            .iter()
            .map(|h| {
                AgentHook::user(
                    h.matcher.clone(),
                    h.run.clone(),
                    h.args.clone(),
                    h.handler.clone(),
                )
                .map(|row| (h.event.clone(), row))
                .map_err(|e| {
                    anyhow::anyhow!(
                        "the binding record holds a hook row of `{}` that does not read: {e}",
                        h.event
                    )
                })
            })
            .collect()
    }

    /// The surface key rows the bind read, each read back through the read of
    /// a row, or the refusals of the read named with the record.
    pub(crate) fn rows(&self) -> Result<Rows> {
        Rows::recorded(&self.keys).map_err(|refused| {
            let lines: Vec<String> = refused.iter().map(ToString::to_string).collect();
            anyhow::anyhow!(
                "the binding record holds a surface key row that does not read; a new start \
                 writes it again:\n{}",
                lines.join("\n")
            )
        })
    }

    /// The guarded keys the bound seat's lists set in the user settings,
    /// each with its items as a settings file spells them: an array of the
    /// items given; the `allow` and the `deny` beneath the key, each an array;
    /// or an object of each item and whether it is given. Each key goes
    /// through `guarded` again as it is read back: a guarded list's key passes
    /// where it lies under a setting entry, and one that lies under none, a
    /// hand edit of the record, is refused by name, a line each, and nothing
    /// is given.
    pub(crate) fn lists(
        &self,
        guarded: &Guarded,
    ) -> Result<Vec<(Vec<String>, serde_json::Value)>, Vec<String>> {
        let refused: Vec<String> = self
            .composed
            .lists
            .iter()
            .filter(|l| !guarded.covers_setting(&l.key))
            .map(|l| {
                format!(
                    "refused `{}` (the binding record): a guarded list's key lies under a setting \
                     entry of the guard and this lies under none; a new start writes the record \
                     again",
                    l.key.join(".")
                )
            })
            .collect();
        if !refused.is_empty() {
            return Err(refused);
        }
        let items = |m: &BTreeMap<String, Vec<String>>| {
            serde_json::Value::Array(m.keys().cloned().map(serde_json::Value::String).collect())
        };
        let mut set = Vec::new();
        for l in &self.composed.lists {
            match l.shape {
                ListShape::Items => set.push((l.key.clone(), items(&l.allowed))),
                ListShape::Sides => {
                    for (side, m) in [("allow", &l.allowed), ("deny", &l.denied)] {
                        let mut key = l.key.clone();
                        key.push(side.to_string());
                        set.push((key, items(m)));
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
                    set.push((l.key.clone(), serde_json::Value::Object(switched)));
                },
            }
        }
        Ok(set)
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
            && self.lists == other.lists
    }
}
