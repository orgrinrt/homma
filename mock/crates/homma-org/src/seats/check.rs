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
//! class with no facet; two classes naming one template; a clash a seat
//! leaves open or a role's classes make; and two answers of a seat at one
//! key, or an answer whose value none of the clashing classes gives, each
//! line made beside it, in the module of clashes. A seat with no class and a role naming
//! both a seat and classes, neither, or an empty list are the load's, which
//! hands over a [`RoleTarget`] and a [`ClassList`].

use std::collections::BTreeMap;
use std::fmt;

use homma_api::Workspace;
use homma_api::composition::{Answer, Union};

use super::clash::{Clash, role_at, seat_line};
use super::compose::{Items, compose_keyed, compose_union};
use super::composed::{ComposedList, ComposedRepository, ComposedSeat, ResolvedIdentity, SeatOf};
use super::families::{
    AgentFacet,
    Calls,
    Dispatches,
    GuardedLists,
    MainThread,
    PromptFields,
    Pushes,
    Reads,
    Steps,
    SurfaceValues,
};
use super::named::{self, Named};
use super::rows::{ClassList, ClassRow, RoleRow, RoleTarget, Rows, SeatRow};
use super::steps;
use crate::catalogue::{is_agent, resolve};
use crate::surface_keys::{ListItem, ListShape, Mark, Said, Shown, SurfaceValue};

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

    /// The refusal a line of the printer says.
    pub(crate) fn shown(line: &Shown) -> Self {
        Self::new(line.to_string())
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
    refused.extend(steps::rows_refusals(rows));
    refused.extend(super::calls::rows_refusals(rows));
    refused.extend(super::removals::rows_refusals(rows));
    for name in only {
        if !rows.seats.contains_key(name) && !rows.roles.contains_key(name) {
            let line = Shown::line().said(Said::NO_SEAT_OR_ROLE_ROW_ANSWERS_A_NAME_GIVEN);
            let seats = rows.seats.keys().map(String::as_str);
            let line = named::ids(line, rows, Named::Seat, seats, Said::NONE)
                .close(Mark::COMMA)
                .said(Said::AND_THE_ROLES);
            let roles = rows.roles.keys().map(String::as_str);
            refused.push(Refusal::shown(&named::ids(
                line,
                rows,
                Named::Role,
                roles,
                Said::NONE,
            )));
        }
    }
    // The binding record and the report of what a session loads write these
    // words where an id stands, so no seat or role row takes one as its id.
    for (kind, id) in rows
        .seats
        .keys()
        .map(|id| (Named::Seat, id))
        .chain(rows.roles.keys().map(|id| (Named::Role, id)))
    {
        if RESERVED.contains(&id.as_str()) && wanted(id) {
            refused.push(Refusal::shown(
                &named::the(Shown::line(), rows, kind, id)
                    .said(Said::TAKES_A_WORD_WRITTEN_WHERE_AN_ID_STANDS),
            ));
        }
    }
    let mut seats = Vec::new();
    for seat in rows
        .seats
        .values()
        .filter(|s| wanted(&s.id) && !RESERVED.contains(&s.id.as_str()))
    {
        let identity = match identity(rows, ws, seat) {
            Ok(i) => i,
            Err(r) => {
                refused.push(r);
                continue;
            },
        };
        refused.extend(start_lines(
            rows,
            &format!("the seat `{}`", seat.id),
            &seat.classes,
        ));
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
        if let RoleTarget::Classes(c) = &role.target {
            refused.extend(start_lines(
                rows,
                &format!("the seat the role `{}` forms", role.id),
                c,
            ));
        }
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
                let line =
                    named::the(Shown::line(), rows, Named::Class, &class.id).said(Said::DISPATCHES);
                refused.push(Refusal::shown(
                    &named::id(line, rows, Named::Class, d)
                        .close(Mark::COMMA)
                        .said(Said::A_CLASS_WITH_NO_AGENT_FACET_IS_NOT_DISPATCHED),
                ));
            }
        }
        if let Some(t) = &class.agent {
            by_template.entry(t).or_default().push(&class.id);
        }
    }
    // The template is no row's id, so the line names the classes alone.
    for (_, named) in by_template.into_iter().filter(|(_, n)| n.len() > 1) {
        let line = Shown::line().said(Said::THE_CLASSES);
        refused.push(Refusal::shown(
            &named::ids(line, rows, Named::Class, named, Said::NONE)
                .said(Said::ALL_NAME_ONE_TEMPLATE),
        ));
    }
    refused
}

/// One line a class whose agent facet names a template that is not among `held`, the names of the
/// templates the agent corpus holds. The template is no row's id, so a line names the class alone.
///
/// The corpus is read by the caller, where `homma agents` reads it, so the check holds no path.
pub fn unauthored(rows: &Rows, held: &[&str]) -> Vec<Refusal> {
    rows.classes
        .values()
        .filter(|class| class.agent.as_deref().is_some_and(|t| !held.contains(&t)))
        .map(|class| {
            let line = named::the(Shown::line(), rows, Named::Class, &class.id);
            Refusal::shown(&line.said(Said::NAMES_A_TEMPLATE_THAT_IS_NOT_AUTHORED))
        })
        .collect()
}

/// The identity of the entry a seat's identity answers to, through `resolve`: the entry's handle
/// and its agent address, the first the catalogue's index of agent addresses holds for it. None
/// for a seat with no identity, refused where no entry answers it and where the entry is the
/// king's, since a session is an agent.
fn identity(
    rows: &Rows,
    ws: &Workspace,
    seat: &SeatRow,
) -> Result<Option<ResolvedIdentity>, Refusal> {
    let Some(name) = &seat.identity else {
        return Ok(None);
    };
    // The identity is no row's id, so the line names the seat alone.
    let the_seat = || named::the(Shown::line(), rows, Named::Seat, &seat.id);
    match resolve(ws, name) {
        None => {
            Err(Refusal::shown(
                &the_seat().said(Said::WORKS_UNDER_AN_IDENTITY_NO_ENTRY_ANSWERS),
            ))
        },
        Some(entry) if !is_agent(entry.role) => {
            Err(Refusal::shown(
                &the_seat().said(Said::WORKS_UNDER_THE_KING_S_IDENTITY),
            ))
        },
        Some(entry) => {
            let address = crate::OrgRegistry::new(ws)
                .agent_addresses()
                .into_iter()
                .find(|(_, id)| id.handle == entry.handle)
                .map(|(address, _)| address);
            Ok(Some(ResolvedIdentity::new(entry.handle.clone(), address)))
        },
    }
}

/// One seat row composed, or its lines.
fn one_seat(
    rows: &Rows,
    seat: &SeatRow,
    identity: Option<ResolvedIdentity>,
) -> Result<ComposedSeat, Vec<Refusal>> {
    let answer = match &seat.agent {
        None => Vec::new(),
        Some(a) if !seat.classes.contains(a) => {
            return Err(vec![agent_line(
                rows,
                seat,
                a,
                Said::IN_AGENT_A_CLASS_IT_DOES_NOT_HOLD,
            )]);
        },
        Some(a) => {
            let Some(template) = rows.classes.get(a).and_then(|c| c.agent.clone()) else {
                return Err(vec![agent_line(
                    rows,
                    seat,
                    a,
                    Said::IN_AGENT_A_CLASS_WITH_NO_AGENT_FACET,
                )]);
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
            .map(|r| seat_line(rows, &seat.id, r))
            .collect()
    })
}

/// The line of a seat whose `agent` names `class` and is refused for `why`.
fn agent_line(rows: &Rows, seat: &SeatRow, class: &str, why: Said) -> Refusal {
    let line = named::the(Shown::line(), rows, Named::Seat, &seat.id).said(Said::NAMES);
    Refusal::shown(&named::id(line, rows, Named::Class, class).said(why))
}

/// The seat `classes` compose to under `answer` and the seat's answers of
/// surface values `answers`, by the law, or its clashes.
fn compose(
    rows: &Rows,
    of: SeatOf,
    classes: &ClassList,
    identity: Option<ResolvedIdentity>,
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
    let steps = given_of::<Steps>(&held, |c| &c.steps);
    let fields = given_of::<PromptFields>(&held, |c| &c.prompt_fields);
    let plan = steps::plan(rows, &steps, !fields.is_empty());
    let reads = given_of::<Reads>(&held, |c| &c.reads);
    let pushes = given_of::<Pushes>(&held, |c| &c.pushes);
    // The rows of every repository the seat needs; a reference no row answers is refused by the
    // check of the references, so none is missing here.
    let repository_rows: Vec<ComposedRepository> = reads
        .keys()
        .chain(pushes.keys())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .filter_map(|id| rows.repositories.get(id))
        .map(|r| {
            ComposedRepository {
                id:        r.id.clone(),
                remote:    r.remote.clone(),
                directory: r.directory.clone(),
            }
        })
        .collect();
    Ok(ComposedSeat::new(
        of,
        classes.clone(),
        identity,
        agent.remove(&MainThread),
        compose_union::<Dispatches>(&dispatches),
        values,
    )
    .with_lists(lists(rows, &held))
    .with_calls(calls(rows, &held))
    .with_removals(super::removals::composed(&held))
    .with_start(
        plan,
        reads.into_keys().collect(),
        pushes.into_keys().collect(),
        fields.into_keys().collect(),
        repository_rows,
    ))
}

/// What the classes `held` give in a set family of text items with no denying side, each item
/// with the classes that gave it, `pick` taking the gift of a class.
fn given_of<F: Union<Item = String>>(
    held: &[&ClassRow],
    pick: impl Fn(&ClassRow) -> &[String],
) -> BTreeMap<String, Vec<String>> {
    let gifts: Vec<(&str, &[String], &[String])> = held
        .iter()
        .map(|c| (c.id.as_str(), pick(c), &[][..]))
        .collect();
    compose_union::<F>(&gifts).allowed
}

/// The refusals of a start's rows a seat holding `classes` is given, `who` naming the seat.
fn start_lines(rows: &Rows, who: &str, classes: &ClassList) -> Vec<Refusal> {
    let held: Vec<&ClassRow> = classes.iter().filter_map(|c| rows.classes.get(c)).collect();
    let mut refused = steps::seat_refusals(rows, who, &held);
    refused.extend(super::removals::seat_refusals(rows, who, &held));
    refused
}

/// The calls the classes `held` give, composed by the law of a set with a denying side: the lines
/// of each tool row allowed, the lines of each denial denied.
fn calls(rows: &Rows, held: &[&ClassRow]) -> Items<String> {
    let gifts = super::calls::gifts(rows, held);
    let gifts: Vec<(&str, &[String], &[String])> = gifts
        .iter()
        .map(|(c, a, d)| (c.as_str(), a.as_slice(), d.as_slice()))
        .collect();
    compose_union::<Calls>(&gifts)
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

/// The seat a role naming classes forms, or its clash; nothing for a role
/// naming a seat.
fn one_role(rows: &Rows, role: &RoleRow) -> Result<Option<ComposedSeat>, Refusal> {
    match &role.target {
        RoleTarget::Classes(c) => {
            compose(rows, SeatOf::Formed(role.id.clone()), c, None, &[], &[])
                .map(Some)
                .map_err(|refused| {
                    let mut line = named::the(Shown::line(), rows, Named::Role, &role.id)
                        .said(Said::FORMS_A_SEAT_THAT_CLASHES_AT);
                    for clash in refused {
                        match role_at(line, rows, clash) {
                            Ok(at) => {
                                line = at;
                                break;
                            },
                            Err(unchanged) => line = unchanged,
                        }
                    }
                    Refusal::shown(
                        &line
                            .close(Mark::SEMICOLON)
                            .said(Said::A_ROLE_HAS_NO_ANSWERS),
                    )
                })
        },
        RoleTarget::Seat(_) => Ok(None),
    }
}
