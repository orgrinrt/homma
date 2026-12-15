//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The two texts of a denial row a line may carry: why a call is denied and the form that is
//! allowed in its place. Each is built only by the read of a denial row, through the rows a read
//! gave, so no other text reaches a line by them.

use serde::Serialize;

/// Why a call is denied, as the denial row that denies it writes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct DenialReason(String);

impl DenialReason {
    /// The reason of a denial row the read gave.
    pub(crate) fn of_row(text: &str) -> Self {
        Self(text.to_string())
    }

    /// The reason as the row writes it.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The form that is allowed in the place of a denied call, as the denial row writes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct AllowedForm(String);

impl AllowedForm {
    /// The allowed form of a denial row the read gave.
    pub(crate) fn of_row(text: &str) -> Self {
        Self(text.to_string())
    }

    /// The form as the row writes it.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
