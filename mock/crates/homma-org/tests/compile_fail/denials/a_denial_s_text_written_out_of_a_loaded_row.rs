//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The text of a denial row the load gave is written out by no caller: its row form, whose
//! `Serialize` writes the reason and the allowed form, is private to the crate and written only by
//! the bind's write of the binding record. The control is
//! `tests/compile_pass/denials/the_record_s_write_and_read_give_a_denial_s_text.rs`.
//!
//! Mutation that fails it: the row form public again with its `of`; the case then compiles and the
//! test is red.

use homma_org::seats::Rows;
use homma_org::surface_keys::DenialRowForm;

fn written_out(rows: &Rows) -> Option<String> {
    let row = rows.denials().get("no_fetch")?;
    toml::to_string(&DenialRowForm::of(row)).ok()
}

fn main() {
    let _ = written_out;
}
