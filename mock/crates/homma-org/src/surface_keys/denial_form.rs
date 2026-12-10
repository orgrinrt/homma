//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A `denial` row in its row form, as the binding record holds it, and its read back through the
//! read of a row. Each refusal names the row and the field, and never a value.

use std::collections::BTreeMap;

use homma_api::ContainedPath;
use mockspace_registry::{Unresolved, Value};
use serde::{Deserialize, Serialize};

use super::read::{RowForm, value_of};
use crate::seats::load::denial_row;
use crate::seats::{DenialRow, Refusal};

/// A `denial` row in its row form: its id, its file and line, and its fields as a row writes them.
/// It is made from a row the read gave and read back through the same read. It is private to the
/// crate, as the text of a denial row is: only the bind's write of the binding record writes one,
/// by `Serialize`, and only [`DenialRowForm::recorded_in`], a read of the binding record's file
/// under a contained root, reads one. It has no `Deserialize` of its own, no `Default` and no
/// `From` of anything.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub(crate) struct DenialRowForm(RowForm);

/// What the binding record holds that the read of its denial rows takes: the denial rows the start
/// read, a field the record always carries; every other field is the engine's.
#[derive(Deserialize)]
struct HeldDenials {
    denials: Vec<RowForm>,
}

/// The fields a `denial` row may hold, and whether each is a list.
const FIELDS: [(&str, bool); 6] = [
    ("tool", false),
    ("words", true),
    ("options", true),
    ("lines", true),
    ("reason", false),
    ("instead", false),
];

impl DenialRowForm {
    /// The denial rows the binding record at `file` holds, in their row form; none where there is
    /// no record; or its refusal by path, line and column, never by the reader's message, a record
    /// that holds no field of denial rows among them.
    pub(crate) fn recorded_in(file: &ContainedPath) -> Result<Vec<Self>, String> {
        let held: Option<HeldDenials> = super::committed::toml_at(file, "the binding record")?;
        Ok(held
            .map(|h| h.denials.into_iter().map(Self).collect())
            .unwrap_or_default())
    }

    /// The row form of `row`.
    pub(crate) fn of(row: &DenialRow) -> Self {
        let words = |w: &[String]| {
            toml::Value::Array(w.iter().map(|s| toml::Value::from(s.as_str())).collect())
        };
        let mut fields = toml::Table::new();
        if let Some(tool) = &row.tool {
            fields.insert("tool".into(), tool.as_str().into());
        }
        if let Some(w) = &row.words {
            fields.insert("words".into(), words(w));
        }
        if !row.options.is_empty() {
            fields.insert("options".into(), words(&row.options));
        }
        if let Some(l) = &row.lines {
            fields.insert("lines".into(), words(l));
        }
        fields.insert("reason".into(), row.reason.as_str().into());
        fields.insert("instead".into(), row.instead.as_str().into());
        Self(RowForm {
            id: row.id.clone(),
            file: row.file.clone(),
            line: row.line,
            fields,
        })
    }

    /// The row this form holds, read as the registry's row is read, or each refusal of it: a field
    /// a denial row does not hold, or one of the wrong kind.
    pub(crate) fn read(&self) -> Result<DenialRow, Vec<Refusal>> {
        let Self(form) = self;
        let mut refused = Vec::new();
        for (name, value) in &form.fields {
            let kind = FIELDS.iter().find(|(n, _)| n == name);
            let fits = match (kind, value) {
                (Some((_, true)), toml::Value::Array(items)) => {
                    items.iter().all(toml::Value::is_str)
                },
                (Some((_, false)), toml::Value::String(_)) => true,
                _ => false,
            };
            if !fits {
                refused.push(Refusal::new(format!(
                    "the binding record holds the denial `{}` with a field a denial row does not \
                     take or one of a form it does not take",
                    form.id
                )));
            }
        }
        if !refused.is_empty() {
            return Err(refused);
        }
        let fields: BTreeMap<String, Value<Unresolved>> = form
            .fields
            .iter()
            .filter_map(|(name, v)| Some((name.clone(), value_of(v)?)))
            .collect();
        Ok(denial_row(
            &fields,
            form.id.clone(),
            form.file.clone(),
            form.line,
        ))
    }
}
