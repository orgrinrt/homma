//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The rows a binding record holds, read back: the surface key rows and the denial rows a start
//! read, each read again through the read of a row. A denial's reason and the form allowed in its
//! place are given by these rows alone, never by the rows a load gave.

use std::collections::BTreeSet;
use std::ops::Deref;
use std::path::Path;

use homma_api::ContainedPath;
use serde::Serialize;

use super::check::Refusal;
use super::composed::ComposedSeat;
use super::rows::{ClassRow, Rows};
use crate::surface_keys::{
    AllowedForm,
    DenialReason,
    DenialRowForm,
    KeyRowForm,
    RemovalRowForm,
    ToolRowForm,
};

/// The rows a binding record holds, read back from their row forms.
///
/// It is made by [`RecordedRows::recorded_in`] alone, a read of the binding record's file under a
/// contained root, and it is the only holder of a denial's reason and allowed form: the text of a
/// denial row is private to the crate, and the row form a denial row is written in is too, so the
/// rows a load gave reach either type only through [`RecordedRows::write`], the bind's write of
/// the record, read back. It reads as the [`Rows`] it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedRows(Rows);

/// Why the rows a binding record holds do not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordUnread {
    /// The record does not read as a file of its form: its refusal by path, line and column,
    /// never by the reader's message.
    File(String),
    /// A surface key row or a denial row it holds does not read back: each refusal.
    Refused(Vec<Refusal>),
}

impl RecordedRows {
    /// The surface key rows and the denial rows the binding record at `file` holds, each read back
    /// through the read of a row; none where there is no record; or why they do not read.
    pub fn recorded_in(file: &ContainedPath) -> Result<Self, RecordUnread> {
        let keys = KeyRowForm::recorded_in(file).map_err(RecordUnread::File)?;
        let denials = DenialRowForm::recorded_in(file).map_err(RecordUnread::File)?;
        let tools = ToolRowForm::recorded_in(file).map_err(RecordUnread::File)?;
        let removals = RemovalRowForm::recorded_in(file).map_err(RecordUnread::File)?;
        let mut held = Self::read(&keys, &denials).map_err(RecordUnread::Refused)?;
        held.read_calls(&tools, &removals)
            .map_err(RecordUnread::Refused)?;
        Ok(held)
    }

    /// The tool rows and the removal rows read back into the rows held, or each refusal of them.
    fn read_calls(
        &mut self,
        tools: &[ToolRowForm],
        removals: &[RemovalRowForm],
    ) -> Result<(), Vec<Refusal>> {
        let rows = &mut self.0;
        let mut refused = Vec::new();
        for form in tools {
            match form.read() {
                Ok(row) => {
                    rows.tools.insert(row.id.clone(), row);
                },
                Err(r) => refused.extend(r),
            }
        }
        for form in removals {
            match form.read() {
                Ok(row) => {
                    rows.removals.insert(row.id.clone(), row);
                },
                Err(r) => refused.extend(r),
            }
        }
        if refused.is_empty() { Ok(()) } else { Err(refused) }
    }

    /// The rows of `keys` and `denials` read back, or each refusal of them. Nothing else of the
    /// rows is held.
    fn read(keys: &[KeyRowForm], denials: &[DenialRowForm]) -> Result<Self, Vec<Refusal>> {
        let mut rows = Rows::default();
        let mut refused = Vec::new();
        for form in keys {
            match form.read() {
                Ok(row) => {
                    rows.keys.insert(row.id().as_str().to_string(), row);
                },
                Err(r) => refused.extend(r),
            }
        }
        for form in denials {
            match form.read() {
                Ok(row) => {
                    rows.denials.insert(row.id.clone(), row);
                },
                Err(r) => refused.extend(r),
            }
        }
        if refused.is_empty() { Ok(Self(rows)) } else { Err(refused) }
    }

    /// Write the binding record at `file` whole, a new file beside it renamed over it: the fields
    /// `record` writes, and with them, under `denials`, the denial rows of `rows` that the classes
    /// of `seat` give and no other row's, each in its row form, written where there are none too.
    /// The row form of a denial row is written by this alone, so a denial's text leaves the rows a
    /// load gave only into a binding record. A record that is no table, or a write that fails, is
    /// refused naming the file. What it answers is the text it wrote, the very bytes of the file
    /// the write left.
    pub fn write<R: Serialize>(
        file: &Path,
        record: &R,
        rows: &Rows,
        seat: &ComposedSeat,
    ) -> Result<String, String> {
        let refused = |what: &str| format!("the binding record {}: {what}", file.display());
        let held: Vec<&ClassRow> = seat
            .classes()
            .iter()
            .filter_map(|c| rows.classes().get(c.as_str()))
            .collect();
        let given = |pick: fn(&ClassRow) -> &Vec<String>| -> BTreeSet<&str> {
            held.iter()
                .flat_map(|c| pick(c).iter().map(String::as_str))
                .collect()
        };
        let denied = given(|c| &c.denies);
        let offered = given(|c| &c.tools);
        let removable = given(|c| &c.removes);
        let kept = given(|c| &c.keeps);
        let forms: Vec<DenialRowForm> = rows
            .denials()
            .values()
            .filter(|d| denied.contains(d.id.as_str()))
            .map(DenialRowForm::of)
            .collect();
        let tools: Vec<ToolRowForm> = rows
            .tools()
            .values()
            .filter(|t| offered.contains(t.id.as_str()))
            .map(ToolRowForm::of)
            .collect();
        let removals: Vec<RemovalRowForm> = rows
            .removals()
            .values()
            .filter(|r| removable.contains(r.id.as_str()) || kept.contains(r.id.as_str()))
            .map(RemovalRowForm::of)
            .collect();
        let toml::Value::Table(mut table) =
            toml::Value::try_from(record).map_err(|_| refused("is no table"))?
        else {
            return Err(refused("is no table"));
        };
        let denials = toml::Value::try_from(&forms).map_err(|_| refused("does not write"))?;
        table.insert("denials".into(), denials);
        // Written where there are none too, so a record that lacks them is of another shape.
        let tools = toml::Value::try_from(&tools).map_err(|_| refused("does not write"))?;
        table.insert("tools".into(), tools);
        let removals = toml::Value::try_from(&removals).map_err(|_| refused("does not write"))?;
        table.insert("removals".into(), removals);
        let text = toml::to_string(&table).map_err(|_| refused("does not write"))?;
        let dir = file.parent().ok_or_else(|| refused("has no directory"))?;
        std::fs::create_dir_all(dir).map_err(|e| refused(&e.to_string()))?;
        // One a process, so two binds at once never rename each other's half.
        let new = file.with_extension(format!("toml.{}.new", std::process::id()));
        std::fs::write(&new, &text).map_err(|e| refused(&e.to_string()))?;
        std::fs::rename(&new, file).map_err(|e| refused(&e.to_string()))?;
        Ok(text)
    }

    /// Why the denial `id` denies, as its row writes it, none where the record holds no such row.
    pub fn denial_reason(&self, id: &str) -> Option<DenialReason> {
        self.0
            .denials
            .get(id)
            .map(|d| DenialReason::of_row(&d.reason))
    }

    /// The form allowed in the place of what the denial `id` denies, as its row writes it, none
    /// where the record holds no such row.
    pub fn allowed_form(&self, id: &str) -> Option<AllowedForm> {
        self.0
            .denials
            .get(id)
            .map(|d| AllowedForm::of_row(&d.instead))
    }

    /// The rows as the plain rows they are, their denials' text left behind.
    pub fn into_rows(self) -> Rows {
        self.0
    }
}

impl Deref for RecordedRows {
    type Target = Rows;

    fn deref(&self) -> &Rows {
        &self.0
    }
}
