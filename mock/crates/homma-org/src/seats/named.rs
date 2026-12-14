//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The names a line of `homma seat` carries. A seat, a role, a class or a
//! surface key reaches a line only as the id of the row its name answers in
//! the rows the verb reads; a name no row answers is not printed, and the line
//! says that no row answers it. Whatever gave the name, an argument, a
//! variable, the key or the binding record, the name itself is never printed.

use super::rows::Rows;
use crate::surface_keys::{Mark, RowId, Said, Shown};

/// The kind of row a name of a line of `homma seat` is looked for in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Named {
    /// A `seat` row.
    Seat,
    /// A `role` row.
    Role,
    /// A `seat_class` row.
    Class,
    /// A `surface_key` row.
    Key,
    /// A `start_step` row.
    Step,
    /// A `removal` row.
    Removal,
}

impl Named {
    /// The words ahead of the id of a row of this kind.
    const fn the(self) -> Said {
        match self {
            Named::Seat => Said::THE_SEAT,
            Named::Role => Said::THE_ROLE,
            Named::Class => Said::THE_CLASS,
            Named::Key => Said::THE_SURFACE_KEY,
            Named::Step => Said::THE_START_STEP,
            Named::Removal => Said::THE_REMOVAL,
        }
    }

    /// The words in place of a name no row of this kind answers.
    const fn unanswered(self) -> Said {
        match self {
            Named::Seat => Said::A_SEAT_NO_ROW_ANSWERS,
            Named::Role => Said::A_ROLE_NO_ROW_ANSWERS,
            Named::Class => Said::A_CLASS_NO_ROW_ANSWERS,
            Named::Key => Said::A_SURFACE_KEY_NO_ROW_ANSWERS,
            Named::Step => Said::A_START_STEP_NO_ROW_ANSWERS,
            Named::Removal => Said::A_REMOVAL_NO_ROW_ANSWERS,
        }
    }
}

impl Rows {
    /// The id of the row of `kind` that `name` answers, where one does.
    pub fn answering(&self, kind: Named, name: &str) -> Option<RowId> {
        match kind {
            Named::Seat => self.seats.get(name).map(|r| RowId::read(r.id.clone())),
            Named::Role => self.roles.get(name).map(|r| RowId::read(r.id.clone())),
            Named::Class => self.classes.get(name).map(|r| RowId::read(r.id.clone())),
            Named::Key => self.keys.get(name).map(|r| r.id().clone()),
            Named::Step => self.steps.get(name).map(|r| RowId::read(r.id.clone())),
            Named::Removal => self.removals.get(name).map(|r| RowId::read(r.id.clone())),
        }
    }
}

/// `line` with an id between backticks.
fn ticked(line: Shown, id: &RowId) -> Shown {
    line.open(Mark::TICK).id(id).close(Mark::TICK)
}

/// `line` with the id of the row of `kind` that `name` answers, between
/// backticks, or the words that no row of that kind answers it.
pub fn id(line: Shown, rows: &Rows, kind: Named, name: &str) -> Shown {
    match rows.answering(kind, name) {
        Some(id) => ticked(line, &id),
        None => line.said(kind.unanswered()),
    }
}

/// `line` with the kind's words and the id of the row of `kind` that `name`
/// answers, or the words that no row of that kind answers it.
pub fn the(line: Shown, rows: &Rows, kind: Named, name: &str) -> Shown {
    match rows.answering(kind, name) {
        Some(id) => ticked(line.said(kind.the()), &id),
        None => line.said(kind.unanswered()),
    }
}

/// `line` with the ids of the rows of `kind` that `names` answer, in their
/// order, joined by commas, and then the count of those no row answers; with
/// `empty` where there are none of either.
pub fn ids<'a>(
    line: Shown,
    rows: &Rows,
    kind: Named,
    names: impl IntoIterator<Item = &'a str>,
    empty: Said,
) -> Shown {
    let mut line = line;
    let mut printed = 0_usize;
    let mut unanswered = 0_usize;
    for name in names {
        match rows.answering(kind, name) {
            Some(id) => {
                if printed > 0 {
                    line = line.close(Mark::COMMA);
                }
                line = ticked(line, &id);
                printed += 1;
            },
            None => unanswered += 1,
        }
    }
    if unanswered > 0 {
        if printed > 0 {
            line = line.said(Said::AND);
        }
        return line.count(unanswered).said(Said::THAT_NO_ROW_ANSWERS);
    }
    if printed == 0 { line.said(empty) } else { line }
}
