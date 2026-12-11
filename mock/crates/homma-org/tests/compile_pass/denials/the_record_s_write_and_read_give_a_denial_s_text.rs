//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The control of the cases beside it: the bind's write of the binding record writes the denial
//! rows of a seat's classes, and the read of the record's file under a contained root gives a
//! denial's reason and allowed form to a line.

use std::path::Path;

use homma_api::ContainedPath;
use homma_org::seats::{ComposedSeat, RecordedRows, Rows};
use homma_org::surface_keys::Shown;

fn written(file: &Path, rows: &Rows, seat: &ComposedSeat) -> Result<String, String> {
    let mut record = toml::Table::new();
    record.insert("keys".into(), toml::Value::Array(Vec::new()));
    RecordedRows::write(file, &record, rows, seat)
}

fn line(file: &ContainedPath, id: &str) -> Option<Shown> {
    let rows = RecordedRows::recorded_in(file).ok()?;
    let reason = rows.denial_reason(id)?;
    let form = rows.allowed_form(id)?;
    Some(Shown::line().reason(&reason).allowed(&form))
}

fn main() {
    let _ = (written, line);
}
