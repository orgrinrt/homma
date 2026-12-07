//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use std::collections::BTreeSet;

use homma_api::ContainedPath;
use homma_org::surface_keys::{KeyLevels, WriteRecord};

fn by_default() -> Option<KeyLevels> {
    let made = WriteRecord::default();
    made.levels(&["SENTINEL".to_string()])
}

fn widened(file: &ContainedPath) -> Option<KeyLevels> {
    let read = WriteRecord::read(file).ok()?;
    let held = read.holding(
        BTreeSet::from([vec!["SENTINEL".to_string()]]),
        BTreeSet::new(),
    );
    held.levels(&["SENTINEL".to_string()])
}

fn main() {
    let _ = (by_default, widened);
}
