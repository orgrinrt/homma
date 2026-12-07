//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The check: every seat and every role naming classes composed, or those
//! named, each refusal a line, or the composed seats. It writes nothing.
//!
//! The lines the load does not give, over the whole set of rows before
//! anything is composed: a seat's `agent` naming a class it does not hold, one
//! with no facet, or set where its classes do not clash; a class dispatching a
//! class with no facet; two classes naming one template; and a clash a seat
//! leaves open or a role's classes make. A seat with no class and a role naming
//! both a seat and classes, neither, or an empty list are the load's, which
//! hands over a [`RoleTarget`] and a [`ClassList`].

use std::collections::BTreeMap;
use std::fmt;

use homma_api::Workspace;
use homma_api::composition::{Answer, Family};

use super::compose::{KeyedRefusal, compose_keyed, compose_union};
use super::composed::{ComposedList, ComposedSeat, SeatOf};
use super::families::{AgentFacet, Dispatches, GuardedLists, MainThread, SurfaceValues};
use super::rows::{ClassList, ClassRow, RoleRow, RoleTarget, Rows, SeatRow};
use crate::catalogue::{is_agent, resolve};
use crate::surface_keys::{ListItem, ListShape, SurfaceValue};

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

/// The words the binding record and the report of what a session loads write
/// where an id stands.
const RESERVED: [&str; 2] = ["formed", "any"];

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
    for name in only {
        if !rows.seats.contains_key(name) && !rows.roles.contains_key(name) {
            refused.push(Refusal::new(format!(
                "no seat row and no role row is `{name}`; the seats there are {}, and the roles {}",
                listed(rows.seats.keys()),
                listed(rows.roles.keys())
            )));
        }
    }
    // The binding record and the report of what a session loads write these
    // words where an id stands, so no seat or role row takes one as its id.
    for (kind, id) in rows
        .seats
        .keys()
        .map(|id| ("seat", id))
        .chain(rows.roles.keys().map(|id| ("role", id)))
    {
        if RESERVED.contains(&id.as_str()) && wanted(id) {
            refused.push(Refusal::new(format!(
                "the {kind} row `{id}` takes a word the binding record writes where an id \
                 stands, and no {kind} row may be `formed` or `any`"
            )));
        }
    }
    let mut seats = Vec::new();
    for seat in rows
        .seats
        .values()
        .filter(|s| wanted(&s.id) && !RESERVED.contains(&s.id.as_str()))
    {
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
    for role in rows
        .roles
        .values()
        .filter(|r| wanted(&r.id) && !RESERVED.contains(&r.id.as_str()))
    {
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
    let answers: Vec<Answer<SurfaceValues>> = seat
        .answers
        .iter()
        .filter_map(|a| rows.values.get(a))
        .map(|v| Answer::new(v.key().as_str().to_string(), v.value().clone()))
        .collect();
    compose(
        rows,
        SeatOf::Seat(seat.id.clone()),
        &seat.classes,
        identity,
        &answer,
        &answers,
    )
    .map_err(|refused| {
        refused
            .into_iter()
            .map(|r| {
                match r {
                    Clash::Agent(KeyedRefusal::Clash {
                        gifts,
                        ..
                    }) => {
                        Refusal::new(format!(
                            "the seat `{}` clashes at the {} of the main thread: {}; its row \
                                 answers it in `agent`",
                            seat.id,
                            AgentFacet::NAME,
                            shown(&gifts)
                        ))
                    },
                    Clash::Agent(KeyedRefusal::AnswerToNothing {
                        ..
                    }) => {
                        Refusal::new(format!(
                            "the seat `{}` answers the {} of the main thread in `agent` where \
                                 its classes do not clash, an answer to nothing",
                            seat.id,
                            AgentFacet::NAME
                        ))
                    },
                    Clash::Value(KeyedRefusal::Clash {
                        key,
                        gifts,
                    }) => {
                        Refusal::new(format!(
                            "the seat `{}` clashes at the surface key `{key}`: {}; its row \
                             answers it in `answers`",
                            seat.id,
                            shown_values(&gifts)
                        ))
                    },
                    Clash::Value(KeyedRefusal::AnswerToNothing {
                        key,
                    }) => {
                        Refusal::new(format!(
                            "the seat `{}` answers the surface key `{key}` in `answers` where its \
                             classes do not clash, an answer to nothing",
                            seat.id
                        ))
                    },
                }
            })
            .collect()
    })
}

/// Why a seat's classes do not compose: a clash of the agent facet or of a
/// surface value.
enum Clash {
    Agent(KeyedRefusal<MainThread, String>),
    Value(KeyedRefusal<String, SurfaceValue>),
}

/// The seat `classes` compose to under `answer` and the seat's answers of
/// surface values `answers`, by the law, or its clashes.
fn compose(
    rows: &Rows,
    of: SeatOf,
    classes: &ClassList,
    identity: Option<String>,
    answer: &[Answer<AgentFacet>],
    answers: &[Answer<SurfaceValues>],
) -> Result<ComposedSeat, Vec<Clash>> {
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
    let agent = compose_keyed::<AgentFacet>(&facets, answer);
    let gifts: Vec<(String, Vec<(String, SurfaceValue)>)> = held
        .iter()
        .map(|c| {
            (
                c.id.clone(),
                c.values
                    .iter()
                    .filter_map(|v| rows.values.get(v))
                    .map(|v| (v.key().as_str().to_string(), v.value().clone()))
                    .collect(),
            )
        })
        .collect();
    let gifts: Vec<(&str, &[(String, SurfaceValue)])> = gifts
        .iter()
        .map(|(c, g)| (c.as_str(), g.as_slice()))
        .collect();
    let values = compose_keyed::<SurfaceValues>(&gifts, answers);
    let (mut agent, values) = match (agent, values) {
        (Ok(a), Ok(v)) => (a, v),
        (a, v) => {
            let mut refused: Vec<Clash> = a.err().into_iter().flatten().map(Clash::Agent).collect();
            refused.extend(v.err().into_iter().flatten().map(Clash::Value));
            return Err(refused);
        },
    };
    let dispatches: Vec<(&str, &[String], &[String])> = held
        .iter()
        .map(|c| (c.id.as_str(), c.dispatches.as_slice(), &[][..]))
        .collect();
    Ok(ComposedSeat::new(
        of,
        classes.clone(),
        identity,
        agent.remove(&MainThread),
        compose_union::<Dispatches>(&dispatches),
        values,
    )
    .with_lists(lists(rows, &held)))
}

/// The guarded lists the classes `held` give, composed by the law of a set
/// with a denying side, one entry a guarded key, each spelled as its lists
/// spell it.
fn lists(rows: &Rows, held: &[&ClassRow]) -> Vec<ComposedList> {
    let mut shapes: BTreeMap<Vec<String>, ListShape> = BTreeMap::new();
    let gifts: Vec<(&str, Vec<ListItem>, Vec<ListItem>)> = held
        .iter()
        .map(|c| {
            let read: Vec<_> = c.lists.iter().filter_map(|n| rows.lists.get(n)).collect();
            for l in &read {
                shapes.extend(l.shapes().iter().map(|(k, s)| (k.clone(), *s)));
            }
            (
                c.id.as_str(),
                read.iter()
                    .flat_map(|l| l.allow().iter().cloned())
                    .collect(),
                read.iter().flat_map(|l| l.deny().iter().cloned()).collect(),
            )
        })
        .collect();
    let gifts: Vec<(&str, &[ListItem], &[ListItem])> = gifts
        .iter()
        .map(|(c, a, d)| (*c, a.as_slice(), d.as_slice()))
        .collect();
    let items = compose_union::<GuardedLists>(&gifts);
    shapes
        .into_iter()
        .map(|(key, shape)| {
            let of = |m: &BTreeMap<ListItem, Vec<String>>| {
                m.iter()
                    .filter(|(i, _)| i.key == key)
                    .map(|(i, from)| (i.item.clone(), from.clone()))
                    .collect()
            };
            ComposedList {
                allowed: of(&items.allowed),
                denied: of(&items.denied),
                key,
                shape,
            }
        })
        .collect()
}

/// What each class of a clash gives, a text printed as `text`.
fn shown(gifts: &[(String, String)]) -> String {
    gifts
        .iter()
        .map(|(c, _)| format!("`{c}` gives text"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// What each class of a clash of a surface value gives: a number or a flag
/// printed, any other value by the word of its field.
fn shown_values(gifts: &[(String, SurfaceValue)]) -> String {
    gifts
        .iter()
        .map(|(c, v)| {
            match v {
                SurfaceValue::Number(n) => format!("`{c}` gives number {n}"),
                SurfaceValue::Flag(b) => format!("`{c}` gives flag {b}"),
                other => format!("`{c}` gives {}", other.field()),
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The seat a role naming classes forms, or its clash; nothing for a role
/// naming a seat.
fn one_role(rows: &Rows, role: &RoleRow) -> Result<Option<ComposedSeat>, Refusal> {
    match &role.target {
        RoleTarget::Classes(c) => {
            compose(rows, SeatOf::Formed(role.id.clone()), c, None, &[], &[])
                .map(Some)
                .map_err(|refused| {
                    let at = refused
                        .into_iter()
                        .find_map(|r| {
                            match r {
                                Clash::Agent(KeyedRefusal::Clash {
                                    gifts,
                                    ..
                                }) => {
                                    Some(format!(
                                        "the {} of the main thread: {}",
                                        AgentFacet::NAME,
                                        shown(&gifts)
                                    ))
                                },
                                Clash::Value(KeyedRefusal::Clash {
                                    key,
                                    gifts,
                                }) => {
                                    Some(format!(
                                        "the surface key `{key}`: {}",
                                        shown_values(&gifts)
                                    ))
                                },
                                Clash::Agent(KeyedRefusal::AnswerToNothing {
                                    ..
                                })
                                | Clash::Value(KeyedRefusal::AnswerToNothing {
                                    ..
                                }) => None,
                            }
                        })
                        .unwrap_or_default();
                    Refusal::new(format!(
                        "the role `{}` forms a seat that clashes at {at}; a role has no answers, \
                         so a mix that needs one is a seat",
                        role.id,
                    ))
                })
        },
        RoleTarget::Seat(_) => Ok(None),
    }
}

/// Ids ticked and joined by commas, or `none`.
fn listed<'a>(ids: impl Iterator<Item = &'a String>) -> String {
    let ids: Vec<String> = ids.map(|i| format!("`{i}`")).collect();
    if ids.is_empty() { "none".to_string() } else { ids.join(", ") }
}

fn ticked(names: &[&str]) -> String {
    names
        .iter()
        .map(|n| format!("`{n}`"))
        .collect::<Vec<_>>()
        .join(" and ")
}
