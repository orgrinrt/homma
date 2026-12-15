//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The reported lines of a start: the one line a step whose failure its row lets pass says, which
//! `wait` prints, and which a prompt that exits 0, or a start that keeps the binding, prints once and
//! marks printed in the record.

use std::path::Path;

use anyhow::Result;

use super::record::{Loaded, Outcome, Record, Step};

/// The one line of the reported step `step`: that it failed and its row lets the calls pass, with
/// the last line the failed program wrote where it wrote one.
pub(super) fn line(step: &Step) -> String {
    let said = format!(
        "the step `{}` failed and its row says `report`, so the calls are not held",
        step.id
    );
    match step.kept.iter().rev().find(|l| !l.trim().is_empty()) {
        Some(last) => format!("{said}: {last}"),
        None => said,
    }
}

/// Whether the step is reported and its line was printed by no prompt or start.
fn owed(step: &Step) -> bool {
    step.outcome == Outcome::Reported && !step.printed
}

/// The reported lines no earlier prompt or start printed, in the record's order, each marked printed
/// in the record at `path` as it is taken, so no later prompt takes it again. Nothing where there is no
/// record, or none holds a line owed: the record is read first and written only where it changes.
///
/// # Errors
/// The record cannot be read or written.
pub(super) fn take(path: &Path) -> Result<Vec<String>> {
    match Record::load(path)? {
        Loaded::Record(rec) if rec.steps.iter().any(owed) => {},
        _ => return Ok(Vec::new()),
    }
    Record::update(path, |rec| {
        let mut lines = Vec::new();
        for step in rec.steps.iter_mut().filter(|s| owed(s)) {
            lines.push(line(step));
            step.printed = true;
        }
        lines
    })
}
