//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A denial's reason and its allowed form come from the rows a binding record holds, read from its
//! file, and from no row forms a caller hands in: the row form of a denial row is private to the
//! crate, and so is the read of the rows from forms. The control is
//! `tests/compile_pass/denials/the_record_s_write_and_read_give_a_denial_s_text.rs`.
//!
//! Mutation that fails it: the row form public again with its `of`, and `RecordedRows::read` public
//! again; the case then compiles and the test is red.

use homma_org::seats::{RecordedRows, Rows};
use homma_org::surface_keys::{AllowedForm, DenialReason, DenialRowForm};

fn through_forms(rows: &Rows) -> Option<(DenialReason, AllowedForm)> {
    let forms: Vec<DenialRowForm> = rows.denials().values().map(DenialRowForm::of).collect();
    let held = RecordedRows::read(&[], &forms).ok()?;
    Some((
        held.denial_reason("no_fetch")?,
        held.allowed_form("no_fetch")?,
    ))
}

fn main() {
    let _ = through_forms;
}
