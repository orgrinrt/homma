//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The check: every seat and every role naming classes composed, or those
//! named, each refusal a line, or the composed seats. It writes nothing.
//!
//! The lines the registry's load does not give, over the whole set of rows
//! before anything is composed: a seat with no class; a seat's `agent` naming a
//! class it does not hold, one with no facet, or set where its classes do not
//! clash; a class dispatching a class with no facet; two classes naming one
//! template; a role naming both a seat and classes, neither, or an empty list;
//! and a clash a seat leaves open or a role's classes make.

use std::collections::BTreeMap;
use std::fmt;

use homma_api::Workspace;

use super::composed::{ComposedSeat, SeatOf};
use super::rows::{RoleRow, Rows, SeatRow};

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
    let mut refused = classes(rows);
    let mut seats = Vec::new();
    for seat in rows.seats.values().filter(|s| wanted(&s.id)) {
        match one_seat(rows, seat) {
            Ok(s) => seats.push(s),
            Err(mut r) => refused.append(&mut r),
        }
    }
    for role in rows.roles.values().filter(|r| wanted(&r.id)) {
        match one_role(rows, role) {
            Ok(Some(s)) => seats.push(s),
            Ok(None) => {},
            Err(r) => refused.push(r),
        }
    }
    if refused.is_empty() { Ok(seats) } else { Err(refused) }
}

/// The lines over the classes alone: a dispatch of a class with no facet, and
/// two classes naming one template.
fn classes(rows: &Rows) -> Vec<Refusal> {
    let mut refused = Vec::new();
    let mut by_template: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for class in rows.classes.values() {
        for d in &class.dispatches {
            if rows.classes.get(d).is_some_and(|c| c.agent.is_none()) {
                refused.push(Refusal::new(format!(
                    "the class `{}` dispatches `{d}`, a class with no agent facet, and only a \
                     class with one can be dispatched",
                    class.id
                )));
            }
        }
        if let Some(t) = &class.agent {
            by_template.entry(t).or_default().push(&class.id);
        }
    }
    for (template, named) in by_template.into_iter().filter(|(_, n)| n.len() > 1) {
        refused.push(Refusal::new(format!(
            "the classes {} all name the template `{template}`, and each would own its one file",
            ticked(&named)
        )));
    }
    refused
}

/// One seat row composed, or its lines.
fn one_seat(rows: &Rows, seat: &SeatRow) -> Result<ComposedSeat, Vec<Refusal>> {
    if seat.classes.is_empty() {
        return Err(vec![Refusal::new(format!(
            "the seat `{}` holds no class, and a seat is given everything by its classes",
            seat.id
        ))]);
    }
    let facets = facets(rows, &seat.classes);
    let mut refused = Vec::new();
    match &seat.agent {
        Some(a) if !seat.classes.contains(a) => {
            refused.push(Refusal::new(format!(
                "the seat `{}` names `{a}` in `agent`, a class it does not hold",
                seat.id
            )));
        },
        Some(a) if rows.classes.get(a).is_none_or(|c| c.agent.is_none()) => {
            refused.push(Refusal::new(format!(
                "the seat `{}` names `{a}` in `agent`, a class with no agent facet",
                seat.id
            )));
        },
        Some(_) if !clash(&facets) => {
            refused.push(Refusal::new(format!(
                "the seat `{}` answers the agent facet of the main thread in `agent` where its \
                 classes do not clash, an answer to nothing",
                seat.id
            )));
        },
        None if clash(&facets) => {
            refused.push(Refusal::new(format!(
                "the seat `{}` clashes at the agent facet of the main thread: {}; its row \
                 answers it in `agent`",
                seat.id,
                gifts(&facets)
            )));
        },
        _ => {},
    }
    if refused.is_empty() {
        Ok(ComposedSeat::new(
            SeatOf::Seat(seat.id.clone()),
            seat.classes.clone(),
        ))
    } else {
        Err(refused)
    }
}

/// One role checked, and the seat it forms where it names classes.
fn one_role(rows: &Rows, role: &RoleRow) -> Result<Option<ComposedSeat>, Refusal> {
    match (&role.seat, &role.classes) {
        (Some(_), Some(_)) => {
            Err(Refusal::new(format!(
                "the role `{}` names both a seat and classes, and names exactly one",
                role.id
            )))
        },
        (None, None) => {
            Err(Refusal::new(format!(
                "the role `{}` names neither a seat nor classes, and names exactly one",
                role.id
            )))
        },
        (None, Some(c)) if c.is_empty() => {
            Err(Refusal::new(format!(
                "the role `{}` names an empty list of classes",
                role.id
            )))
        },
        (None, Some(c)) => {
            let facets = facets(rows, c);
            if clash(&facets) {
                return Err(Refusal::new(format!(
                    "the role `{}` forms a seat that clashes at the agent facet of the main \
                     thread: {}; a role has no answers, so a mix that needs one is a seat",
                    role.id,
                    gifts(&facets)
                )));
            }
            Ok(Some(ComposedSeat::new(
                SeatOf::Formed(role.id.clone()),
                c.clone(),
            )))
        },
        (Some(_), None) => Ok(None),
    }
}

/// Each class of `classes` that carries an agent facet, with its template.
fn facets<'a>(rows: &'a Rows, classes: &'a [String]) -> Vec<(&'a str, &'a str)> {
    classes
        .iter()
        .filter_map(|c| {
            rows.classes
                .get(c)
                .and_then(|r| r.agent.as_deref())
                .map(|t| (c.as_str(), t))
        })
        .collect()
}

/// Whether two of the facets differ.
fn clash(facets: &[(&str, &str)]) -> bool {
    facets.windows(2).any(|w| w[0].1 != w[1].1)
}

/// What each class gives, a text printed as `text`.
fn gifts(facets: &[(&str, &str)]) -> String {
    facets
        .iter()
        .map(|(c, _)| format!("`{c}` gives text"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn ticked(names: &[&str]) -> String {
    names
        .iter()
        .map(|n| format!("`{n}`"))
        .collect::<Vec<_>>()
        .join(" and ")
}
