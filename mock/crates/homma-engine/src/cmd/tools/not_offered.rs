//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The second question of `homma tools uncovered`: a `homma` command a rule, a principle, a skill
//! or a mode names that a seat which loads it is not offered.
//!
//! A session of a seat is a session bound to a role that gives the seat: the role a seat row
//! names, or the role that forms the seat from its classes, at either place. An item is asked of
//! a seat where the one function that admits an item admits it for a session of that seat, so an
//! item withheld from every session of a seat is not asked of it, and a seat no role gives has no
//! session and is asked nothing. A command is one of a code span, read as a shell call
//! is, whose first word is `homma`; it is offered where an offered verb's command is its first words, the one meaning of offered that
//! `homma seat offered` lists, so an allow line of a guarded list covering it makes nothing
//! offered.

use std::collections::BTreeSet;

use homma_api::Wrapper;
use homma_api::session::{Audience, Place, RoleName, Session};
use homma_org::admit::admits;
use homma_org::seats::{ComposedSeat, RoleTarget, Rows, SeatOf};

use super::named::commands;
use crate::cmd::seat;

/// An item of a corpus a session loads, the code spans of its text and the audience it declares.
pub(super) struct Item<'a> {
    /// What the item is: `rule`, `principle`, `skill` or `mode`.
    pub kind:     &'static str,
    /// The item's name.
    pub name:     &'a str,
    /// Whom the item declares itself for.
    pub audience: &'a dyn Audience,
    /// The code spans of its text.
    pub spans:    Vec<String>,
}

/// Whether the first word of `command` is `homma`.
pub(super) fn runs_homma(command: &str) -> bool {
    command.split_whitespace().next() == Some("homma")
}

/// The roles that give `seat`: the roles whose row names it, or the one that forms it.
fn roles_of(rows: &Rows, seat: &ComposedSeat) -> Vec<RoleName> {
    match seat.of() {
        SeatOf::Formed(role) => RoleName::new(role).into_iter().collect(),
        SeatOf::Seat(id) => {
            rows.roles()
                .values()
                .filter(|r| matches!(&r.target, RoleTarget::Seat(s) if s == id))
                .filter_map(|r| RoleName::new(&r.id).ok())
                .collect()
        },
    }
}

/// One line a command of `items` that a seat of `seats` loads and is not offered: the seat, the
/// item's kind and name, the command and `not offered`, apart by tabs, in that order of their
/// text.
pub(super) fn named(
    rows: &Rows,
    seats: &[ComposedSeat],
    shell: &str,
    wrappers: &[Wrapper],
    items: &[Item<'_>],
) -> BTreeSet<String> {
    let mut lines = BTreeSet::new();
    for seat in seats {
        let sessions: Vec<Session> = roles_of(rows, seat)
            .into_iter()
            .flat_map(|role| {
                Place::ALL.into_iter().map(move |place| {
                    Session {
                        role: Some(role.clone()),
                        place,
                    }
                })
            })
            .collect();
        let offered = seat::of_seat(rows, seat, shell);
        for item in items {
            if !sessions.iter().any(|s| admits(s, item.audience)) {
                continue;
            }
            let named = item.spans.iter().flat_map(|s| commands(s, wrappers));
            for command in named.filter(|c| runs_homma(c)) {
                let words: Vec<&str> = command.split_whitespace().collect();
                if !offered.offered.iter().any(|t| t.runs(&words)) {
                    lines.insert(format!(
                        "{}\t{}\t{}\t{command}\tnot offered",
                        seat.row_id().as_str(),
                        item.kind,
                        item.name
                    ));
                }
            }
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    // Mutation that fails it: a first word read by a prefix test, which takes `hommaa` and `homma-x`
    // for the program, or a span that begins with a quote or a space read as a command.
    #[test]
    fn a_command_of_homma_is_one_whose_first_word_is_homma_alone() {
        assert!(runs_homma(" homma a b "));
        assert!(runs_homma("homma"));
        assert!(!runs_homma("hommaa a"));
        assert!(!runs_homma("homma-x a"));
        assert!(!runs_homma("\"homma\" a"));
        assert!(!runs_homma("tools/lint/run a"));
        assert!(!runs_homma("  "));
    }
}
