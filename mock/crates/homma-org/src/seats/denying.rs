//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The denial a call is refused by through a line with no parentheses. A line in parentheses is
//! matched against no call here: nothing of a shell command's text is read, and the host's own
//! line refuses a call such a line matches.

use super::matching::{Call, line_matches};
use super::recorded::RecordedRows;
use super::rows::DenialRow;
use crate::surface_keys::{Mark, RecordedCalls, RowId, Shown};

/// The lines of the denial `d` that have no parentheses: the tool it denies whole, and each of its
/// lines kept as written that names a tool.
fn lines_with_no_parentheses(d: &DenialRow) -> Vec<&str> {
    match (&d.tool, &d.lines) {
        (Some(tool), _) => vec![tool.as_str()],
        (None, Some(lines)) => {
            lines
                .iter()
                .map(String::as_str)
                .filter(|l| !l.contains('('))
                .collect()
        },
        (None, None) => Vec::new(),
    }
}

impl RecordedRows {
    /// The line that names the denial refusing a call of the tool `tool`, with its reason and its
    /// allowed form as the row writes them, none where no line refuses it. A line with no
    /// parentheses refuses a call when the seat's calls deny it and it matches the tool's name, a
    /// wildcard matching any text and a server's name every tool of that server. Of two denials
    /// that refuse a call the first by id is named. No line in parentheses is matched.
    pub fn refusing_a_call(&self, calls: &RecordedCalls, tool: &str) -> Option<Shown> {
        let call = Call::tool(tool);
        self.denials()
            .values()
            .find(|d| {
                lines_with_no_parentheses(d)
                    .into_iter()
                    .any(|line| calls.denies(line) && line_matches(line, &call))
            })
            .and_then(|d| {
                let (reason, form) = (self.denial_reason(&d.id)?, self.allowed_form(&d.id)?);
                let id = RowId::read(d.id.clone());
                Some(
                    Shown::line()
                        .open(Mark::TICK)
                        .id(&id)
                        .close(Mark::TICK)
                        .reason(&reason)
                        .allowed(&form),
                )
            })
    }
}
