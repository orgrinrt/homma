//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use homma_api::ContainedPath;
use homma_org::seats::Rows;
use homma_org::surface_keys::{
    GuardEntry,
    KeyLevels,
    KeyRow,
    KeyRowForm,
    PlaceGiven,
    VendorList,
    WriteRecord,
};

fn of_a_row(row: &KeyRow) -> &KeyLevels {
    row.key()
}

fn of_a_guarded_entry(entry: &GuardEntry) -> &KeyLevels {
    entry.levels()
}

fn of_the_vendor_s_list(file: &ContainedPath) -> Result<Vec<KeyLevels>, String> {
    Ok(VendorList::read(file)?.keys().to_vec())
}

fn of_the_write_record(file: &ContainedPath) -> Result<Vec<KeyLevels>, String> {
    let record = WriteRecord::read(file)?;
    Ok(record
        .keys()
        .iter()
        .filter_map(|k| record.levels(k))
        .collect())
}

fn of_the_write_record_updated_by_a_place_s_set(
    file: &ContainedPath,
    set: &PlaceGiven,
) -> Result<Vec<KeyLevels>, String> {
    let updated = WriteRecord::read(file)?.update(set);
    let record = updated.narrowed();
    Ok(record.stale(set, |_| true))
}

fn of_a_key_row_the_binding_record_holds(file: &ContainedPath) -> Result<Vec<KeyLevels>, String> {
    let forms = KeyRowForm::recorded_in(file)?;
    let rows = Rows::recorded(&forms).map_err(|_| "a row does not read".to_string())?;
    Ok(rows.keys().values().map(|r| r.key().clone()).collect())
}

fn main() {
    let _ = (
        of_a_key_row_the_binding_record_holds,
        of_a_row,
        of_a_guarded_entry,
        of_the_vendor_s_list,
        of_the_write_record,
        of_the_write_record_updated_by_a_place_s_set,
    );
}
