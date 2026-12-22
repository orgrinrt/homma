//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A `tool` row and a `removal` row in their row form, as the binding record holds them, and their
//! read back through the read of a row, as a `denial` row is. Each refusal names the row, and never
//! a value.

use std::collections::BTreeMap;

use homma_api::ContainedPath;
use mockspace_registry::{Unresolved, Value};
use serde::{Deserialize, Serialize};

use super::read::{RowForm, value_of};
use crate::seats::load::{removal_row, tool_row};
use crate::seats::{Refusal, RemovalRow, ToolRow};

/// A `tool` row in its row form: its id, its file and its fields as a row writes them. It is made
/// from a row the read gave and read back through the same read, by the binding record's write and
/// read alone.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub(crate) struct ToolRowForm(RowForm);

/// A `removal` row in its row form, as a `tool` row is held.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub(crate) struct RemovalRowForm(RowForm);

/// What the binding record holds that the read of its tool rows takes: a field the record always
/// carries, so a record without it is one of an earlier build and does not read.
#[derive(Deserialize)]
struct HeldTools {
    tools: Vec<RowForm>,
}

/// What the binding record holds that the read of its removal rows takes, as the tool rows are.
#[derive(Deserialize)]
struct HeldRemovals {
    removals: Vec<RowForm>,
}

/// The fields a `tool` row may hold, and whether each is a list.
const TOOL_FIELDS: [(&str, bool); 4] =
    [("verb", true), ("reach", false), ("stands_for", true), ("description", false)];

/// The fields a `removal` row may hold, and whether each is a list; `limit` is a whole number.
const REMOVAL_FIELDS: [(&str, bool); 3] =
    [("paths", true), ("limit", false), ("description", false)];

/// The words of `list` as an array.
fn words(list: &[String]) -> toml::Value {
    toml::Value::Array(list.iter().map(|s| toml::Value::from(s.as_str())).collect())
}

/// Each refusal of the fields of the row `id` of `kind`: one the row does not take, or one of a
/// form it does not take. `is_number` names the one field that is a whole number, if any.
fn misfits(
    kind: &str,
    form: &RowForm,
    fields: &[(&str, bool)],
    is_number: Option<&str>,
) -> Vec<Refusal> {
    let mut refused = Vec::new();
    for (name, value) in &form.fields {
        let kind_of = fields.iter().find(|(n, _)| n == name);
        let fits = match (kind_of, value) {
            (Some((_, true)), toml::Value::Array(items)) => items.iter().all(toml::Value::is_str),
            (Some((n, false)), toml::Value::Integer(_)) => Some(*n) == is_number,
            (Some((n, false)), toml::Value::String(_)) => Some(*n) != is_number,
            _ => false,
        };
        if !fits {
            refused.push(Refusal::new(format!(
                "the binding record holds the {kind} `{}` with a field a {kind} row does not take \
                 or one of a form it does not take",
                form.id
            )));
        }
    }
    refused
}

/// The fields of `form` as a row's fields are read.
fn read_fields(form: &RowForm) -> BTreeMap<String, Value<Unresolved>> {
    form.fields
        .iter()
        .filter_map(|(name, v)| Some((name.clone(), value_of(v)?)))
        .collect()
}

impl ToolRowForm {
    /// The tool rows the binding record at `file` holds, in their row form; none where there is no
    /// record; or its refusal by path, line and column, never by the reader's message, a record
    /// that holds no field of tool rows among them.
    pub(crate) fn recorded_in(file: &ContainedPath) -> Result<Vec<Self>, String> {
        let held: Option<HeldTools> = super::committed::toml_at(file, "the binding record")?;
        Ok(held
            .map(|h| h.tools.into_iter().map(Self).collect())
            .unwrap_or_default())
    }

    /// The row form of `row`.
    pub(crate) fn of(row: &ToolRow) -> Self {
        let mut fields = toml::Table::new();
        fields.insert("verb".into(), words(&row.verb));
        fields.insert("reach".into(), row.reach.as_str().into());
        if !row.stands_for.is_empty() {
            fields.insert("stands_for".into(), words(&row.stands_for));
        }
        fields.insert("description".into(), row.description.as_str().into());
        Self(RowForm {
            id: row.id.clone(),
            file: row.file.clone(),
            line: 0,
            fields,
        })
    }

    /// The row this form holds, read as the registry's row is read, or each refusal of it.
    pub(crate) fn read(&self) -> Result<ToolRow, Vec<Refusal>> {
        let Self(form) = self;
        let refused = misfits("tool", form, &TOOL_FIELDS, None);
        if !refused.is_empty() {
            return Err(refused);
        }
        tool_row(&read_fields(form), form.id.clone(), form.file.clone()).map_err(|r| vec![r])
    }
}

impl RemovalRowForm {
    /// The removal rows the binding record at `file` holds, in their row form, as the tool rows
    /// are read.
    pub(crate) fn recorded_in(file: &ContainedPath) -> Result<Vec<Self>, String> {
        let held: Option<HeldRemovals> = super::committed::toml_at(file, "the binding record")?;
        Ok(held
            .map(|h| h.removals.into_iter().map(Self).collect())
            .unwrap_or_default())
    }

    /// The row form of `row`.
    pub(crate) fn of(row: &RemovalRow) -> Self {
        let mut fields = toml::Table::new();
        fields.insert("paths".into(), words(&row.paths));
        fields.insert("limit".into(), row.limit.into());
        fields.insert("description".into(), row.description.as_str().into());
        Self(RowForm {
            id: row.id.clone(),
            file: row.file.clone(),
            line: 0,
            fields,
        })
    }

    /// The row this form holds, read as the registry's row is read, or each refusal of it.
    pub(crate) fn read(&self) -> Result<RemovalRow, Vec<Refusal>> {
        let Self(form) = self;
        let refused = misfits("removal", form, &REMOVAL_FIELDS, Some("limit"));
        if !refused.is_empty() {
            return Err(refused);
        }
        removal_row(&read_fields(form), form.id.clone(), form.file.clone()).map_err(|r| vec![r])
    }
}
