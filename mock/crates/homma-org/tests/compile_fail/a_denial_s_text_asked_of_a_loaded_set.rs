//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A denial's reason and its allowed form are given by the rows a binding record holds, read back,
//! and by no other: the rows a load gave have neither method, and the text of a denial row is no
//! public field of it.
//!
//! Mutation that fails it: `reason` and `instead` public again on a denial row, or the two methods
//! given back to the rows a load gave; either makes a case compile and the test red.

use homma_org::seats::Rows;
use homma_org::surface_keys::{AllowedForm, DenialReason};

fn from_a_loaded_set(rows: &Rows) -> Option<(DenialReason, AllowedForm)> {
    Some((
        rows.denial_reason("no_fetch")?,
        rows.allowed_form("no_fetch")?,
    ))
}

fn from_the_row(rows: &Rows) -> String {
    let row = &rows.denials()["no_fetch"];
    format!("{} {}", row.reason, row.instead)
}

fn main() {
    let _ = (from_a_loaded_set, from_the_row);
}
