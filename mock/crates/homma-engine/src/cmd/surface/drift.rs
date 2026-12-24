//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The drifts a check names: each a key whose value at a place differs from its row, by the id of
//! its row and the word of its place. A drift at a place the generator writes never holds, and one
//! at a place a person writes holds where its row's miss rule is `stop`.

use homma_api::surface_keys::{KeyPlace, Miss};
use homma_org::surface_keys::{KeyRow, Shown};

use super::Printer;

/// The word of the shared project file as the place of a drift, which no key place names.
pub(crate) const SHARED_PLACE: &str = "shared_settings";

/// A drift the check found: the id of its row, the place it lies at by its word, and the line as
/// printed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Drift {
    /// The id of the drift's row: the levels of its key joined by a dot, as a miss's id is.
    pub(crate) row:   String,
    /// The word of the place.
    pub(crate) place: &'static str,
    /// The line as printed.
    pub(crate) line:  Shown,
}

/// The drifts a check has named so far, and the lines of those that stop.
#[derive(Default)]
pub(super) struct Drifts {
    /// Each row and place once, in the order named.
    pub(super) found:    Vec<Drift>,
    /// The lines of the drifts that stop the start.
    pub(super) stopping: Vec<Shown>,
}

impl Drifts {
    /// `line` printed as the drift of `row` at `place`, and kept once however many lines say it. A
    /// drift at a place the generator writes never stops, and one at a place a person writes stops
    /// where its row's miss rule is `stop`, which the caller says by `stops`.
    pub(super) fn name(
        &mut self,
        out: &mut Printer,
        row: String,
        place: KeyPlace,
        line: Shown,
        stops: bool,
    ) {
        out.line(line.clone());
        self.add(row, place.as_str(), line, stops);
    }

    /// The drift of `row` at the place `place` kept, and where it stops, its line.
    pub(super) fn add(&mut self, row: String, place: &'static str, line: Shown, stops: bool) {
        if self.found.iter().any(|d| d.row == row && d.place == place) {
            return;
        }
        if stops {
            self.stopping.push(line.clone());
        }
        self.found.push(Drift {
            row,
            place,
            line,
        });
    }
}

/// Whether the miss rule of `row` is to stop the start.
pub(super) fn stops(row: &KeyRow) -> bool {
    matches!(row.miss(), Some(Miss::Stop(_)))
}

/// The id of a row, or of a guarded entry, by the levels of its key.
pub(super) fn id_of(levels: &[String]) -> String {
    levels.join(".")
}
