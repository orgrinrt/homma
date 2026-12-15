//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The one comparer of a seat with a settings file: the settings the seat would be given and the
//! settings a file holds, both parsed. The permission lines and every list of a guarded key that
//! is a set are compared as sets, every other array by position, a produced key only for being
//! there. Each differing path is given with how it differs and, for a set, the two counts, and
//! never a value.

use std::collections::BTreeSet;

use homma_api::surface_keys::Form;
use serde_json::Value;

use super::given::RecordedList;
use super::lists::ListShape;
use super::value::SurfaceValue;
use crate::seats::Rows;

/// One step of a path into a settings file: a key of an object or a place in an array.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Step {
    /// A key of an object.
    Key(String),
    /// The place of an item in an array compared by position.
    At(usize),
}

/// How a path differs between the seat and the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How {
    /// Both hold the path and what each holds is not the same.
    Differs,
    /// The seat holds the path and the file lacks it.
    Missing,
    /// The file holds the path and the seat lacks it.
    Extra,
    /// A set both hold, the seat having `seat` items the file lacks and the file `file` the seat
    /// lacks.
    Set {
        /// The items the seat has and the file lacks.
        seat: usize,
        /// The items the file has and the seat lacks.
        file: usize,
    },
}

/// A path that differs, and how.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Difference {
    /// The path into the settings, from the file's root.
    pub path: Vec<Step>,
    /// How it differs.
    pub how:  How,
}

/// Which paths are compared otherwise than by what they hold: the arrays that are sets, and the
/// keys that are only for being there.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Kinds {
    sets:     BTreeSet<Vec<String>>,
    produced: BTreeSet<Vec<String>>,
}

impl Kinds {
    /// The kinds the permission lines give alone: `permissions.allow` and `permissions.deny` are
    /// sets.
    pub fn permissions() -> Self {
        Self::default()
            .set(&["permissions", "allow"])
            .set(&["permissions", "deny"])
    }

    /// The kinds of what a seat is given: the permission lines, every guarded key of `lists` that
    /// is a set, as the seat holds the lists, and the key of every produced row of `rows`. The
    /// lists are the seat's own, so a seat is compared by the kinds of what it holds.
    pub fn of(rows: &Rows, lists: &[RecordedList]) -> Self {
        let mut kinds = Self::permissions();
        for list in lists {
            let key = list.key();
            let at = |side: &str| key.iter().cloned().chain([side.to_string()]).collect();
            match list.shape() {
                ListShape::Items => {
                    kinds.sets.insert(key.to_vec());
                },
                ListShape::Sides => {
                    kinds.sets.insert(at("allow"));
                    kinds.sets.insert(at("deny"));
                },
                ListShape::Switches => {},
            }
        }
        for row in rows.keys().values() {
            if matches!(row.value(), Some(SurfaceValue::Produced)) && row.reached() {
                let mut path = Vec::new();
                if matches!(row.form(), Form::Variable) {
                    path.push("env".to_string());
                }
                path.extend(row.key().as_slice().iter().cloned());
                kinds.produced.insert(path);
            }
        }
        kinds
    }

    /// The kinds with the array at `path` a set.
    #[must_use]
    pub fn set(mut self, path: &[&str]) -> Self {
        self.sets
            .insert(path.iter().map(ToString::to_string).collect());
        self
    }

    /// The kinds with the key at `path` compared only for being there.
    #[must_use]
    pub fn produced(mut self, path: &[&str]) -> Self {
        self.produced
            .insert(path.iter().map(ToString::to_string).collect());
        self
    }
}

/// Every path at which `file` differs from what `seat` is given, in the order of the paths: each
/// object by its keys, each array by its places, under `kinds`.
pub fn compare(seat: &Value, file: &Value, kinds: &Kinds) -> Vec<Difference> {
    let mut out = Vec::new();
    walk(seat, file, &mut Vec::new(), kinds, &mut out);
    for path in &kinds.produced {
        if !held(file, path) {
            out.push(Difference {
                path: path.iter().cloned().map(Step::Key).collect(),
                how:  How::Missing,
            });
        }
    }
    out
}

/// Whether `file` holds the key at `path`.
fn held(file: &Value, path: &[String]) -> bool {
    path.iter()
        .try_fold(file, |at, key| at.as_object().and_then(|o| o.get(key)))
        .is_some()
}

/// The keys of `path`, where it holds none but keys.
fn keys(path: &[Step]) -> Option<Vec<String>> {
    path.iter()
        .map(|s| {
            match s {
                Step::Key(k) => Some(k.clone()),
                Step::At(_) => None,
            }
        })
        .collect()
}

/// Whether `path` is a produced key, which is compared only for being there.
fn is_produced(path: &[Step], kinds: &Kinds) -> bool {
    keys(path).is_some_and(|at| kinds.produced.contains(&at))
}

/// Whether a produced key lies beneath `path`, so what one side lacks there is compared past it
/// rather than given whole.
fn holds_produced(path: &[Step], kinds: &Kinds) -> bool {
    keys(path).is_some_and(|at| {
        kinds
            .produced
            .iter()
            .any(|p| p.len() > at.len() && p.starts_with(&at))
    })
}

fn walk(
    seat: &Value,
    file: &Value,
    path: &mut Vec<Step>,
    kinds: &Kinds,
    out: &mut Vec<Difference>,
) {
    let at = keys(path);
    if at.as_ref().is_some_and(|k| kinds.produced.contains(k)) {
        return;
    }
    let here = |how, path: &Vec<Step>| {
        Difference {
            path: path.clone(),
            how,
        }
    };
    match (seat, file) {
        (Value::Object(s), Value::Object(f)) => {
            let names: BTreeSet<&String> = s.keys().chain(f.keys()).collect();
            for name in names {
                path.push(Step::Key(name.clone()));
                match (s.get(name), f.get(name)) {
                    (Some(a), Some(b)) => walk(a, b, path, kinds, out),
                    (Some(_) | None, _) if is_produced(path, kinds) => {},
                    (Some(a), None) => {
                        if holds_produced(path, kinds) && a.is_object() {
                            walk(a, &Value::Object(Default::default()), path, kinds, out);
                        } else {
                            out.push(here(How::Missing, path));
                        }
                    },
                    (None, Some(b)) => {
                        if holds_produced(path, kinds) && b.is_object() {
                            walk(&Value::Object(Default::default()), b, path, kinds, out);
                        } else {
                            out.push(here(How::Extra, path));
                        }
                    },
                    (None, None) => {},
                }
                path.pop();
            }
        },
        (Value::Array(s), Value::Array(f)) => {
            if at.is_some_and(|k| kinds.sets.contains(&k)) {
                let only = |a: &[Value], b: &[Value]| {
                    let mut seen: Vec<&Value> = Vec::new();
                    for item in a {
                        if !b.contains(item) && !seen.contains(&item) {
                            seen.push(item);
                        }
                    }
                    seen.len()
                };
                let (seat_only, file_only) = (only(s, f), only(f, s));
                if seat_only + file_only > 0 {
                    out.push(here(
                        How::Set {
                            seat: seat_only,
                            file: file_only,
                        },
                        path,
                    ));
                }
            } else {
                for place in 0 .. s.len().max(f.len()) {
                    path.push(Step::At(place));
                    match (s.get(place), f.get(place)) {
                        (Some(a), Some(b)) => walk(a, b, path, kinds, out),
                        (Some(_), None) => out.push(here(How::Missing, path)),
                        (None, Some(_)) => out.push(here(How::Extra, path)),
                        (None, None) => {},
                    }
                    path.pop();
                }
            }
        },
        _ => {
            if seat != file {
                out.push(here(How::Differs, path));
            }
        },
    }
}
