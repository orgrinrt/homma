//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The lines of `homma seat bind` and `may-dispatch`, through the printer. Each
//! seat, role or class a line names is the id of the row the name answers in
//! the rows the verb reads, whether the name came from an argument, the
//! variable, the key or the binding record; a name no row answers is said to
//! answer none and is not printed.

use homma_org::seats::named::{self, Named};
use homma_org::seats::{ComposedSeat, Rows, SeatOf};
use homma_org::surface_keys::{Mark, Said, Shown};

use super::record::{Recorded, RecordedOf};

/// The roles a start read where the variable's differs from the key's: the
/// variable's, the key's, and `--role`'s where it is given.
pub(super) struct Override {
    pub(super) var:    String,
    pub(super) key:    String,
    pub(super) option: Option<String>,
}

/// The line saying both roles where the variable's differs from the key's, and
/// which is taken.
pub(super) fn overridden(rows: &Rows, o: &Override) -> Shown {
    let line = Shown::line().said(Said::THE_ROLE_VARIABLE_NAMES);
    let line = named::the(line, rows, Named::Role, &o.var).said(Said::AND_THE_ROLE_KEY_NAMES);
    let line = named::the(line, rows, Named::Role, &o.key).close(Mark::SEMICOLON);
    match &o.option {
        None => line.said(Said::THE_VARIABLE_S_IS_TAKEN),
        Some(option) => {
            named::id(
                line.said(Said::THE_ROLE_OPTION_NAMES),
                rows,
                Named::Role,
                option,
            )
            .close(Mark::COMMA)
            .said(Said::AND_IT_IS_TAKEN_OVER_BOTH)
        },
    }
}

/// The line a bind prints: the role and the seat it bound, or the classes of
/// the seat the role forms.
pub(super) fn bound(rows: &Rows, role: &str, composed: &ComposedSeat) -> Shown {
    let line = named::the(Shown::line().said(Said::BOUND), rows, Named::Role, role);
    match composed.of() {
        SeatOf::Seat(s) => named::the(line.said(Said::TO), rows, Named::Seat, s),
        SeatOf::Formed(_) => {
            let classes = composed.classes().iter().map(String::as_str);
            named::ids(
                line.said(Said::TO_A_SEAT_FORMED_OF),
                rows,
                Named::Class,
                classes,
                Said::NONE,
            )
        },
    }
}

/// The refusal of a role no row answers, naming the roles there are.
pub(super) fn no_role(rows: &Rows) -> Shown {
    let roles = rows.roles().keys().map(String::as_str);
    named::ids(
        Shown::line().said(Said::THE_ROLE_GIVEN_ANSWERS_NO_ROW),
        rows,
        Named::Role,
        roles,
        Said::NONE,
    )
}

/// The refusal of a role whose classes compose no seat.
pub(super) fn composes_no_seat(rows: &Rows, role: &str) -> Shown {
    named::the(Shown::line(), rows, Named::Role, role).said(Said::COMPOSES_NO_SEAT)
}

/// `line` with the seat the record names: the seat's id, or the role's and
/// the classes it forms its seat of.
fn who(line: Shown, rows: &Rows, record: &Recorded) -> Shown {
    match &record.composed.of {
        RecordedOf::Seat(_) => named::the(line, rows, Named::Seat, &record.seat),
        RecordedOf::Formed(role) => {
            let line = named::the(line, rows, Named::Role, role)
                .close(Mark::COMMA)
                .said(Said::FORMED_OF);
            let classes = record.classes.iter().map(String::as_str);
            named::ids(line, rows, Named::Class, classes, Said::NONE)
        },
    }
}

/// The refusal of `seat identity` for a seat the record holds that names no identity, a seat
/// formed of a role's classes among them.
pub(super) fn no_identity(rows: &Rows, record: &Recorded) -> Shown {
    who(Shown::line(), rows, record).said(Said::WORKS_UNDER_NO_IDENTITY_SO_NONE_IS_POSTED)
}

/// The refusal of `seat identity --address` for a seat whose identity's entry holds no address.
pub(super) fn no_address(rows: &Rows, record: &Recorded) -> Shown {
    who(Shown::line(), rows, record).said(Said::THE_ENTRY_OF_ITS_IDENTITY_HOLDS_NO_ADDRESS)
}

/// The answer that the class `class` may be dispatched, and the seat it runs
/// under.
pub(super) fn may(rows: &Rows, record: &Recorded, class: &str) -> Shown {
    let line = named::id(Shown::line(), rows, Named::Class, class)
        .said(Said::MAY_BE_DISPATCHED_AND_RUNS_UNDER);
    who(line, rows, record)
}

/// The refusal of the class `class`, naming the classes the seat may
/// dispatch.
pub(super) fn may_not(rows: &Rows, record: &Recorded, class: &str, may: &[&str]) -> Shown {
    let line = who(Shown::line(), rows, record).said(Said::MAY_NOT_DISPATCH);
    let line = named::id(line, rows, Named::Class, class)
        .close(Mark::SEMICOLON)
        .said(Said::IT_MAY_DISPATCH);
    named::ids(line, rows, Named::Class, may.iter().copied(), Said::NOTHING)
}
