//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The rows a binding record holds, read back: the surface key rows and the denial rows a start
//! read, each read again through the read of a row. A denial's reason and the form allowed in its
//! place are given by these rows alone, never by the rows a load gave.

use std::ops::Deref;

use super::check::Refusal;
use super::rows::Rows;
use crate::surface_keys::{AllowedForm, DenialReason, DenialRowForm, KeyRowForm};

/// The rows a binding record holds, read back from their row forms.
///
/// It is made by [`RecordedRows::read`] alone, and it is the only holder of a denial's reason and
/// allowed form: the text of a denial row is private to the crate, so the rows a load gave carry no
/// way to either type. It reads as the [`Rows`] it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedRows(Rows);

impl RecordedRows {
    /// The surface key rows and the denial rows a start read, from their row forms as the binding
    /// record holds them, each read back through the read of a row; or each refusal of them.
    /// Nothing else of the rows is held.
    pub fn read(keys: &[KeyRowForm], denials: &[DenialRowForm]) -> Result<Self, Vec<Refusal>> {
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
