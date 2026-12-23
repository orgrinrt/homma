//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The binding record, as `bind` writes it and as a later verb reads it back.

use std::collections::BTreeMap;

use anyhow::{Context, Result};
use homma_api::session::RoleName;
use homma_api::{AbsPath, AgentHook, AgentHooks, Handler, HandlerValue, HookPlace, Root};
use homma_core::Config;
use homma_org::agents::Facets;
use homma_org::seats::{ComposedSeat, RecordUnread, RecordedRows};
use homma_org::surface_keys::{KeyRowForm, RecordedCalls, RecordedList, SurfaceValue};
use serde::{Deserialize, Serialize};

/// The binding record: the role, the seat or the word `formed` with the
/// role's classes, the composed seat whole and a digest of the bytes of every
/// row file it was composed from. The denial rows of the seat's classes are
/// written beside these fields by `homma-org`'s write of the record alone.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(super) struct Record {
    pub(super) role:     String,
    pub(super) seat:     String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(super) classes:  Vec<String>,
    pub(super) digest:   String,
    pub(super) composed: toml::Value,
    /// The hook rows of the user place as the bind read them, written where
    /// there are none too, so a record that lacks them is of another shape.
    pub(super) hooks:    Vec<RecordedHook>,
    /// The surface key rows the bind read, in their row form, written where
    /// there are none too.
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
                    handler: row.handler().fields().clone(),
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
    pub(crate) composed: RecordedSeat,
    /// Read with no default: a record holding no field of hook rows, or of
    /// key rows, is one an earlier build wrote, and is refused rather than
    /// read as a seat given none.
    hooks:               Vec<RecordedHook>,
    /// The key rows are read by `homma-org`'s read of the record's file
    /// alone, so no text of a caller's turns into a row; this read takes only
    /// that the field is there.
    #[serde(rename = "keys")]
    _keys:               serde::de::IgnoredAny,
    /// The denial rows, read as the key rows are and with no default.
    #[serde(rename = "denials")]
    _denials:            serde::de::IgnoredAny,
    /// The tool rows of the seat's classes, read as the denial rows are and with no default.
    #[serde(rename = "tools")]
    _tools:              serde::de::IgnoredAny,
    /// The removal rows of the seat's classes, read as the denial rows are and with no default.
    #[serde(rename = "removals")]
    _removals:           serde::de::IgnoredAny,
}

/// The composed seat as the record holds it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RecordedSeat {
    pub(super) of: RecordedOf,
    classes: Vec<String>,
    /// The identity as the bind resolved it, none for a seat with no identity. A record of an
    /// earlier build holds the handle as a bare text, which does not read as this table.
    #[serde(default)]
    pub(super) identity: Option<RecordedIdentity>,
    #[serde(default)]
    agent: Option<RecordedGiven>,
    pub(super) dispatches: RecordedItems,
    #[serde(default)]
    values: BTreeMap<String, RecordedValue>,
    #[serde(default)]
    lists: Vec<RecordedList>,
    /// The calls the seat is given, the lines of its tool rows allowed and the lines of its denials
    /// denied. Read with no default, as the hook rows are.
    calls: RecordedCalls,
    /// The removals the seat's classes give, each with the classes that gave it, and the removals
    /// they keep on the denying side. Read with no default, as the hook rows are.
    pub(super) removals: RecordedItems,
    /// The steps of the plan, in the plan's order. Read with no default, as the hook rows are.
    pub(crate) plan: Vec<RecordedStep>,
    /// The repositories the seat reads, a pushed one among them.
    pub(crate) reads: Vec<String>,
    /// The repositories the seat pushes to.
    pub(crate) pushes: Vec<String>,
    /// The fields the seat asks a prompt for.
    pub(crate) prompt_fields: Vec<String>,
    /// The rows of the repositories the seat needs, as the bind read them.
    pub(crate) repository_rows: Vec<RecordedRepository>,
}

/// The identity a seat works under as the record holds it: the handle of the catalogue's entry and
/// its agent address, as the bind resolved them, none for an entry that holds no address.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RecordedIdentity {
    /// The entry's handle.
    pub(crate) handle:  String,
    /// The entry's agent address.
    #[serde(default)]
    pub(crate) address: Option<String>,
}

/// A repository the seat needs as the record holds its row.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RecordedRepository {
    /// The `repository` row's id.
    pub(crate) id:        String,
    /// The address git clones it from.
    pub(crate) remote:    String,
    /// The directory under the content repository's root its clone lies in.
    pub(crate) directory: String,
}

/// A step of the plan as the record holds it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RecordedStep {
    /// The step row's id.
    pub(crate) id:              String,
    /// The program and its arguments.
    pub(crate) run:             Vec<String>,
    /// The steps that must have passed before it.
    pub(crate) after:           Vec<String>,
    /// The sources it runs at; none says every start that binds.
    pub(crate) when:            Vec<String>,
    /// The repositories it needs cloned before it runs.
    pub(crate) repositories:    Vec<String>,
    /// It is marked to wait for the first accepted prompt.
    pub(crate) prompt:          bool,
    /// The program that shows whether what it puts in place is there and current; none for a step
    /// with no check, and for a record written before the field.
    #[serde(default)]
    pub(crate) check:           Vec<String>,
    /// The repository whose clone it runs from, none for a step that runs from the root, and for a
    /// record written before the field.
    #[serde(default)]
    pub(crate) within:          Option<String>,
    /// The seconds each program of it may run, none for a step whose programs have no limit, and
    /// for a record written before the field.
    #[serde(default)]
    pub(crate) limit:           Option<u64>,
    /// What a failure of it does, `stop` for a record written before the field.
    #[serde(default)]
    pub(crate) miss:            homma_org::seats::StepMiss,
    /// The paths its check reads, none for a step whose check runs at every start, and for a record
    /// written before the field.
    #[serde(default)]
    pub(crate) inputs:          Vec<String>,
    /// It lies in the second part of the plan.
    pub(crate) waits_on_prompt: bool,
    given_by:                   Vec<String>,
}

impl RecordedStep {
    /// The repositories the step needs cloned before it runs: those it names and the one it runs
    /// within, each once.
    pub(crate) fn clones(&self) -> Vec<String> {
        let mut all = self.repositories.clone();
        if let Some(within) = &self.within {
            if !all.contains(within) {
                all.push(within.clone());
            }
        }
        all
    }

    /// The step as composed, in the one form `homma-org` defines, which a kept pass of its check
    /// rests on.
    pub(crate) fn form(&self) -> homma_org::seats::StepForm {
        homma_org::seats::StepForm {
            id:           self.id.clone(),
            run:          self.run.clone(),
            after:        self.after.clone(),
            when:         self.when.clone(),
            repositories: self.repositories.clone(),
            prompt:       self.prompt,
            within:       self.within.clone(),
            limit:        self.limit,
            miss:         self.miss,
            inputs:       self.inputs.clone(),
            check:        self.check.clone(),
        }
    }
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

    /// The classes that gave each surface value, by the id of the key row.
    pub(crate) fn from(&self) -> BTreeMap<String, Vec<String>> {
        self.composed
            .values
            .iter()
            .map(|(k, v)| (k.clone(), v.from.clone()))
            .collect()
    }

    /// The hook rows of the user place the bind read, each its event and its
    /// row, read again as a row is, or the first that does not read.
    pub(crate) fn user_hooks(&self) -> Result<Vec<(String, AgentHook)>> {
        self.hooks
            .iter()
            .map(|h| {
                Handler::new(h.handler.clone())
                    .and_then(|handler| {
                        AgentHook::user(h.matcher.clone(), h.run.clone(), h.args.clone())
                            .map(|row| (h.event.clone(), row.with_handler(handler)))
                    })
                .map_err(|e| {
                    super::RecordUnread::says(format!(
                        "the binding record holds a hook row of `{}` that does not read; a start \
                         that binds writes it again: {e}",
                        h.event
                    ))
                })
            })
            .collect()
    }

    /// The surface key rows the bind read, as `homma-org` reads them from the
    /// binding record of the clone at `cfg`'s workspace root, each read back
    /// through the read of a row, or the refusals of the read named with the
    /// record.
    pub(crate) fn rows(&self, cfg: &Config) -> Result<RecordedRows> {
        let path = super::record_path(&cfg.workspace.path)?;
        let dir =
            AbsPath::new(std::path::absolute(path.parent().ok_or_else(|| {
                anyhow::anyhow!("{} has no directory", path.display())
            })?)?)?;
        let clone = AbsPath::new(std::path::absolute(&cfg.workspace.path)?)?;
        let denied = crate::cmd::agent::denied_for_aggregating(cfg, &clone)?;
        let root = Root::new(&dir, denied.permitting(&dir))?;
        let file = root.contain(&AbsPath::new(std::path::absolute(&path)?)?)?;
        RecordedRows::recorded_in(&file).map_err(|unread| {
            match unread {
                RecordUnread::File(line) => super::RecordUnread::says(line),
                RecordUnread::Refused(refused) => {
                    let lines: Vec<String> = refused.iter().map(ToString::to_string).collect();
                    super::RecordUnread::says(format!(
                        "the binding record holds a surface key row or a denial row that does not \
                     read; a start that binds writes it again:\n{}",
                        lines.join("\n")
                    ))
                },
            }
        })
    }

    /// The guarded keys of the composed lists as the record holds them, each
    /// handed to the guard again where it is read back.
    pub(crate) fn lists(&self) -> &[RecordedList] {
        &self.composed.lists
    }

    /// The agent files the seat is given: the classes it may dispatch, and the template of the
    /// facet its main thread runs.
    pub(crate) fn facets(&self) -> Facets {
        Facets::of(
            self.composed.dispatches.allowed.keys().cloned(),
            self.composed.agent.as_ref().map(|a| a.value.clone()),
        )
    }

    /// The calls the seat is given as the record holds them, whose lines the permission lines are
    /// written from.
    pub(crate) const fn calls(&self) -> &RecordedCalls {
        &self.composed.calls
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
    pub(super) denied:  BTreeMap<String, Vec<String>>,
}

impl RecordedSeat {
    /// The removals the seat runs, given by a class and kept by none, in the order of their ids.
    pub(crate) fn removals_run(&self) -> Vec<String> {
        self.removals.allowed.keys().cloned().collect()
    }

    /// The removals a class of the seat keeps, each with the classes that keep it; none of them runs.
    pub(crate) fn removals_kept(&self) -> BTreeMap<String, Vec<String>> {
        self.removals.denied.clone()
    }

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
            && self.removals.allowed == other.removals.allowed
            && self.removals.denied == other.removals.denied
            && self.values == other.values
            && self.lists == other.lists
            && self.plan == other.plan
            && self.reads == other.reads
            && self.pushes == other.pushes
            && self.prompt_fields == other.prompt_fields
            && self.repository_rows == other.repository_rows
    }
}
