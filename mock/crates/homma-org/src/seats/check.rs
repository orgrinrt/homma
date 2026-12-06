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
use homma_api::composition::{Answer, Family};

use super::compose::{KeyedRefusal, compose_keyed, compose_union};
use super::composed::{ComposedSeat, SeatOf};
use super::families::{AgentFacet, Dispatches, MainThread};
use super::rows::{ClassRow, RoleRow, Rows, SeatRow};
use crate::catalogue::{is_agent, resolve};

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
    let wanted = |id: &str| only.is_empty() || only.iter().any(|o| o == id);
    let mut refused = classes(rows);
    let mut seats = Vec::new();
    for seat in rows.seats.values().filter(|s| wanted(&s.id)) {
        let identity = match identity(ws, seat) {
            Ok(i) => i,
            Err(r) => {
                refused.push(r);
                continue;
            },
        };
        match one_seat(rows, seat, identity) {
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

/// The handle of the entry a seat's identity answers to, through `resolve`:
/// none for a seat with no identity, refused where no entry answers it and
/// where the entry is the king's, since a session is an agent.
fn identity(ws: &Workspace, seat: &SeatRow) -> Result<Option<String>, Refusal> {
    let Some(name) = &seat.identity else {
        return Ok(None);
    };
    match resolve(ws, name) {
        None => {
            Err(Refusal::new(format!(
                "the seat `{}` works under `{name}`, and no entry of the catalogue answers it",
                seat.id
            )))
        },
        Some(entry) if !is_agent(entry.role) => {
            Err(Refusal::new(format!(
                "the seat `{}` works under `{name}`, the king's, and a seat's identity is an \
                 agent's",
                seat.id
            )))
        },
        Some(entry) => Ok(Some(entry.handle.clone())),
    }
}

/// One seat row composed, or its lines.
fn one_seat(
    rows: &Rows,
    seat: &SeatRow,
    identity: Option<String>,
) -> Result<ComposedSeat, Vec<Refusal>> {
    if seat.classes.is_empty() {
        return Err(vec![Refusal::new(format!(
            "the seat `{}` holds no class, and a seat is given everything by its classes",
            seat.id
        ))]);
    }
    let answer = match &seat.agent {
        None => Vec::new(),
        Some(a) if !seat.classes.contains(a) => {
            return Err(vec![Refusal::new(format!(
                "the seat `{}` names `{a}` in `agent`, a class it does not hold",
                seat.id
            ))]);
        },
        Some(a) => {
            let Some(template) = rows.classes.get(a).and_then(|c| c.agent.clone()) else {
                return Err(vec![Refusal::new(format!(
                    "the seat `{}` names `{a}` in `agent`, a class with no agent facet",
                    seat.id
                ))]);
            };
            vec![Answer::<AgentFacet>::new(MainThread, template)]
        },
    };
    compose(
        rows,
        SeatOf::Seat(seat.id.clone()),
        &seat.classes,
        identity,
        &answer,
    )
    .map_err(|refused| {
        refused
            .into_iter()
            .map(|r| {
                match r {
                    KeyedRefusal::Clash {
                        gifts,
                        ..
                    } => {
                        Refusal::new(format!(
                            "the seat `{}` clashes at the {} of the main thread: {}; its row \
                                 answers it in `agent`",
                            seat.id,
                            AgentFacet::NAME,
                            shown(&gifts)
                        ))
                    },
                    KeyedRefusal::AnswerToNothing {
                        ..
                    } => {
                        Refusal::new(format!(
                            "the seat `{}` answers the {} of the main thread in `agent` where \
                                 its classes do not clash, an answer to nothing",
                            seat.id,
                            AgentFacet::NAME
                        ))
                    },
                }
            })
            .collect()
    })
}

/// The seat `classes` compose to under `answer`, by the law, or its clashes.
fn compose(
    rows: &Rows,
    of: SeatOf,
    classes: &[String],
    identity: Option<String>,
    answer: &[Answer<AgentFacet>],
) -> Result<ComposedSeat, Vec<KeyedRefusal<MainThread, String>>> {
    let held: Vec<&ClassRow> = classes.iter().filter_map(|c| rows.classes.get(c)).collect();
    let facets: Vec<(String, Vec<(MainThread, String)>)> = held
        .iter()
        .map(|c| {
            (
                c.id.clone(),
                c.agent.iter().map(|t| (MainThread, t.clone())).collect(),
            )
        })
        .collect();
    let facets: Vec<(&str, &[(MainThread, String)])> = facets
        .iter()
        .map(|(c, g)| (c.as_str(), g.as_slice()))
        .collect();
    let mut agent = compose_keyed::<AgentFacet>(&facets, answer)?;
    let dispatches: Vec<(&str, &[String], &[String])> = held
        .iter()
        .map(|c| (c.id.as_str(), c.dispatches.as_slice(), &[][..]))
        .collect();
    Ok(ComposedSeat::new(
        of,
        classes.to_vec(),
        identity,
        agent.remove(&MainThread),
        compose_union::<Dispatches>(&dispatches),
    ))
}

/// What each class of a clash gives, a text printed as `text`.
fn shown(gifts: &[(String, String)]) -> String {
    gifts
        .iter()
        .map(|(c, _)| format!("`{c}` gives text"))
        .collect::<Vec<_>>()
        .join(", ")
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
            compose(rows, SeatOf::Formed(role.id.clone()), c, None, &[])
                .map(Some)
                .map_err(|refused| {
                    let gifts = refused
                        .into_iter()
                        .find_map(|r| {
                            match r {
                                KeyedRefusal::Clash {
                                    gifts,
                                    ..
                                } => Some(gifts),
                                KeyedRefusal::AnswerToNothing {
                                    ..
                                } => None,
                            }
                        })
                        .unwrap_or_default();
                    Refusal::new(format!(
                        "the role `{}` forms a seat that clashes at the {} of the main thread: \
                         {}; a role has no answers, so a mix that needs one is a seat",
                        role.id,
                        AgentFacet::NAME,
                        shown(&gifts)
                    ))
                })
        },
        (Some(_), None) => Ok(None),
    }
}

fn ticked(names: &[&str]) -> String {
    names
        .iter()
        .map(|n| format!("`{n}`"))
        .collect::<Vec<_>>()
        .join(" and ")
}
