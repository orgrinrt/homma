//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The rows of `changes`: every key row whose value, places or miss rule
//! differs between two sides, by its key, and every value a class gives that
//! differs, by its key and its row; the old and the new value where neither
//! is text, `text changed` where one is, and nothing of a secret but its key.

use std::collections::BTreeSet;

use homma_api::surface_keys::{KeyPlace, Miss};
use homma_org::seats::named::{self, Named};
use homma_org::seats::{ClassRow, Rows, StepMiss};
use homma_org::surface_keys::{KeyLevels, KeyRow, Said, Shown, SurfaceValue, ValueRow};

/// A line each of the `miss` of a `start_step` that differs between `old` and `new`, by the step's
/// id: the old word and the new where a step is in both and the words differ, `added` with `report`
/// where a step of `report` is new, and `taken out` with `stop` where a step of `stop`, written or by
/// absence, is gone. A step added with `stop` and a step of `report` taken out are listed for no
/// `miss`, since neither changes what a failure holds.
pub(super) fn steps(old: &Rows, new: &Rows) -> Vec<Shown> {
    let word = |m: StepMiss| {
        match m {
            StepMiss::Stop => Said::MISS_STOP,
            StepMiss::Report => Said::MISS_REPORT,
        }
    };
    let ids: BTreeSet<&String> = old.steps().keys().chain(new.steps().keys()).collect();
    let mut out = Vec::new();
    for id in ids {
        let line = |rows: &Rows| named::id(Shown::line(), rows, Named::Step, id);
        match (old.steps().get(id), new.steps().get(id)) {
            (Some(w), Some(n)) if w.miss != n.miss => {
                out.push(
                    line(new)
                        .said(word(w.miss))
                        .said(Said::TO)
                        .said(word(n.miss)),
                );
            },
            (None, Some(n)) if n.miss == StepMiss::Report => {
                out.push(line(new).said(Said::ADDED).said(Said::MISS_REPORT));
            },
            (Some(w), None) if w.miss == StepMiss::Stop => {
                out.push(line(old).said(Said::TAKEN_OUT).said(Said::MISS_STOP));
            },
            _ => {},
        }
    }
    out
}

/// A line each of what a seat may lose that differs between `old` and `new`: a `removal` row added,
/// taken out, or whose paths or limit changed, by its id with the old and new limit and no path; and
/// each removal a class gains or loses in `removes` or `keeps`, by the class's id and the removal's.
pub(super) fn removals(old: &Rows, new: &Rows) -> Vec<Shown> {
    let mut out = Vec::new();
    let line = |rows: &Rows, id: &str| named::the(Shown::line(), rows, Named::Removal, id);
    let ids: BTreeSet<&String> = old.removals().keys().chain(new.removals().keys()).collect();
    for id in ids {
        match (old.removals().get(id), new.removals().get(id)) {
            (Some(w), Some(n)) => {
                if w.paths != n.paths {
                    out.push(line(new, id).said(Said::PATHS_CHANGED));
                }
                if w.limit != n.limit {
                    out.push(
                        line(new, id)
                            .said(Said::LIMIT)
                            .number(w.limit)
                            .said(Said::TO)
                            .number(n.limit),
                    );
                }
            },
            (None, Some(_)) => out.push(line(new, id).said(Said::ADDED)),
            (Some(_), None) => out.push(line(old, id).said(Said::TAKEN_OUT)),
            (None, None) => {},
        }
    }
    let classes: BTreeSet<&String> = old.classes().keys().chain(new.classes().keys()).collect();
    for class in classes {
        for (field, said) in [(Gift::Removes, Said::REMOVES), (Gift::Keeps, Said::KEEPS)] {
            let given = |rows: &Rows| -> BTreeSet<String> {
                rows.classes()
                    .get(class)
                    .map(|c| field.of(c).iter().cloned().collect())
                    .unwrap_or_default()
            };
            let (was, now) = (given(old), given(new));
            for (ids, side, change) in [
                (now.difference(&was), new, Said::ADDED),
                (was.difference(&now), old, Said::TAKEN_OUT),
            ] {
                for id in ids {
                    let line = named::the(Shown::line(), side, Named::Class, class).said(said);
                    out.push(named::id(line, side, Named::Removal, id).said(change));
                }
            }
        }
    }
    out
}

/// Which of a class's two lists of removals a line is of.
#[derive(Clone, Copy)]
enum Gift {
    Removes,
    Keeps,
}

impl Gift {
    /// The ids the class holds in that list.
    fn of(self, class: &ClassRow) -> &[String] {
        match self {
            Self::Removes => &class.removes,
            Self::Keeps => &class.keeps,
        }
    }
}

/// A line each of the keys of `[start]` that a seat's losses rest on and that differ between the two
/// sides: the directories a removal may reach and the programs a removal never takes, neither
/// shown.
pub(super) fn start_keys(old: &StartKeys, new: &StartKeys) -> Vec<Shown> {
    let mut out = Vec::new();
    if old.removal_roots != new.removal_roots {
        out.push(Shown::line().said(Said::START_REMOVAL_ROOTS_CHANGED));
    }
    if old.floor_programs != new.floor_programs {
        out.push(Shown::line().said(Said::START_FLOOR_PROGRAMS_CHANGED));
    }
    out
}

/// The keys of `[start]` a commit's manifest sets that a seat's losses rest on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct StartKeys {
    /// `[start] removal_roots`.
    pub(super) removal_roots:  Option<Vec<String>>,
    /// `[start] floor_programs`.
    pub(super) floor_programs: Option<Vec<String>>,
}

/// A line each of what changed from the rows `old` to the rows `new`: the key
/// rows by their key, then the values classes give by their key and row.
pub(super) fn listed(old: &Rows, new: &Rows) -> Vec<Shown> {
    let mut out = Vec::new();
    let keys: BTreeSet<&KeyLevels> = old
        .keys()
        .values()
        .chain(new.keys().values())
        .map(KeyRow::key)
        .collect();
    for key in keys {
        match (key_of(old, key), key_of(new, key)) {
            (None, Some(n)) => {
                out.push(with(Shown::line().levels(key).said(Said::ADDED), n.value()))
            },
            (Some(_), None) => out.push(Shown::line().levels(key).said(Said::TAKEN_OUT)),
            (Some(w), Some(n)) => out.extend(key_row(w, n)),
            (None, None) => {},
        }
    }
    let ids: BTreeSet<&String> = old.values().keys().chain(new.values().keys()).collect();
    for id in ids {
        match (value_at(old, id), value_at(new, id)) {
            (Some((kw, w)), Some((kn, n))) if kw == kn => {
                if w.value() != n.value() {
                    out.push(change(
                        Shown::line().levels(kn).id(n.id()),
                        Some(w.value()),
                        Some(n.value()),
                    ));
                }
            },
            (was, now) => {
                if let Some((k, w)) = was {
                    out.push(Shown::line().levels(k).id(w.id()).said(Said::TAKEN_OUT));
                }
                if let Some((k, n)) = now {
                    out.push(
                        Shown::line()
                            .levels(k)
                            .id(n.id())
                            .said(Said::ADDED)
                            .value(n.value()),
                    );
                }
            },
        }
    }
    out
}

/// A line each of what of a key row's value, places and miss rule differs.
fn key_row(was: &KeyRow, now: &KeyRow) -> Vec<Shown> {
    let mut out = Vec::new();
    let line = || Shown::line().levels(now.key());
    if was.value() != now.value() {
        out.push(change(line(), was.value(), now.value()));
    }
    let (pw, pn) = (was.places(), now.places());
    if pw != pn {
        let both = places(places(line().said(Said::PLACES), &pw).said(Said::TO), &pn);
        out.push(both);
    }
    if was.miss() != now.miss() {
        let both = miss(
            miss(line().said(Said::MISS_RULE), was.miss()).said(Said::TO),
            now.miss(),
        );
        out.push(both);
    }
    out
}

/// `line` with the change of a value: `text changed` where either side is
/// text, `items changed` where both are items, else the old and the new.
fn change(line: Shown, was: Option<&SurfaceValue>, now: Option<&SurfaceValue>) -> Shown {
    let line = line.said(Said::VALUE);
    let is = |v: Option<&SurfaceValue>, text: bool| {
        match v {
            Some(SurfaceValue::Text(_)) => text,
            Some(SurfaceValue::Items {
                ..
            }) => !text,
            _ => false,
        }
    };
    if is(was, true) || is(now, true) {
        line.said(Said::TEXT_CHANGED)
    } else if is(was, false) && is(now, false) {
        line.said(Said::ITEMS_CHANGED)
    } else {
        with(with(line, was).said(Said::TO), now)
    }
}

/// `line` with a key row's value, or that classes give it.
fn with(line: Shown, value: Option<&SurfaceValue>) -> Shown {
    match value {
        Some(v) => line.value(v),
        None => line.said(Said::GIVEN_BY_CLASSES),
    }
}

/// The key row of the key `key` in `rows`.
fn key_of<'a>(rows: &'a Rows, key: &KeyLevels) -> Option<&'a KeyRow> {
    rows.keys().values().find(|r| r.key() == key)
}

/// The value row of the id `id` in `rows`, with the levels of the key it is
/// given at.
fn value_at<'a>(rows: &'a Rows, id: &str) -> Option<(&'a KeyLevels, &'a ValueRow)> {
    let row = rows.values().get(id)?;
    Some((rows.keys().get(row.key().as_str())?.key(), row))
}

/// `line` with each of `places`.
fn places(line: Shown, places: &[KeyPlace]) -> Shown {
    places.iter().fold(line, |line, p| line.key_place(*p))
}

/// `line` with a miss rule.
fn miss(line: Shown, rule: Option<Miss>) -> Shown {
    match rule {
        Some(Miss::Stop(place)) => {
            line.said(Said::MISS_STOP)
                .key_place(KeyPlace::ByHand(place))
        },
        Some(Miss::Report) => line.said(Said::MISS_REPORT),
        None => line.said(Said::NO_MISS_RULE),
    }
}
