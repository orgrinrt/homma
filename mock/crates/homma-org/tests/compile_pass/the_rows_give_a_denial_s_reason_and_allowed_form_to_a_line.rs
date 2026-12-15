//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The control of the cases beside it: the rows a binding record holds, read back, hand a line a
//! denial's reason and the form allowed in its place.

use homma_org::seats::RecordedRows;
use homma_org::surface_keys::Shown;

fn line(rows: &RecordedRows, id: &str) -> Option<Shown> {
    let reason = rows.denial_reason(id)?;
    let form = rows.allowed_form(id)?;
    Some(Shown::line().reason(&reason).allowed(&form))
}

fn main() {
    let _ = line;
}
