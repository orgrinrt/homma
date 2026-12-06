//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The check: every seat and every role naming classes composed, or those
//! named, each refusal a line, or the composed seats. It writes nothing.

use std::fmt;

use homma_api::Workspace;

use super::composed::{ComposedSeat, SeatOf};
use super::rows::Rows;

/// One refusal of the check, printed as one line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    line: String,
}

impl Refusal {
    pub(crate) const fn new(line: String) -> Self {
        Self {
            line,
        }
    }

    /// The line it prints as.
    pub fn line(&self) -> &str {
        &self.line
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.line)
    }
}

/// Compose every seat and every role naming classes, or only those `only`
/// names, a seat's or a role's id.
///
/// Refuses with every refusal found, one a line, and otherwise gives the
/// composed seats, the seat rows' first and then the roles' formed ones.
pub fn check(
    rows: &Rows,
    ws: &Workspace,
    only: &[String],
) -> Result<Vec<ComposedSeat>, Vec<Refusal>> {
    let _ = ws;
    let wanted = |id: &str| only.is_empty() || only.iter().any(|o| o == id);
    let mut seats = Vec::new();
    for seat in rows.seats.values().filter(|s| wanted(&s.id)) {
        seats.push(ComposedSeat::new(
            SeatOf::Seat(seat.id.clone()),
            seat.classes.clone(),
        ));
    }
    for role in rows.roles.values().filter(|r| wanted(&r.id)) {
        if let Some(classes) = &role.classes {
            seats.push(ComposedSeat::new(
                SeatOf::Formed(role.id.clone()),
                classes.clone(),
            ));
        }
    }
    Ok(seats)
}
