//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The layout of a write: from the rows to the keys each place the generator
//! reaches is given. It reads and writes nothing; the engine's place writer
//! takes a layout and writes it.
//!
//! For each row, the places the generator reaches by its form, the key's path
//! in each (a setting at its levels, a variable under `env`), and the value as
//! the place spells it, a variable's as text; an `absent` row as a key to take
//! out; a `produced` row only once its value has been handed in, the key of
//! one with no value handed in kept as the place's file holds it. A variable
//! whose place is `env_dialog` and that is no secret is laid in the `env` of
//! both places as its copy. A secret is laid nowhere. The layout builds the
//! set a place is given, `PlaceGiven`, which the writer takes and nothing
//! else.

use std::collections::BTreeMap;

use homma_api::surface_keys::{Form, Reachable};

use super::record::Held;
use super::route::Row;
use super::{Guarded, RowId, Shown, SurfaceValue, Writable, refused_by};
use crate::seats::Rows;

/// What a place is given at a key's path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Put {
    /// The value, as the place spells it: never `absent`, `produced` or
    /// `secret`.
    Set(SurfaceValue),
    /// The key taken out.
    Take,
}

/// One key a place is given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Laid {
    row:  RowId,
    key:  Writable<Row>,
    form: Form,
    path: Vec<String>,
    put:  Put,
}

impl Laid {
    /// The key as the write record holds it, by its levels and its form.
    pub(crate) fn held(&self) -> Option<Held> {
        Held::of(self.form, self.key.levels().as_slice())
    }

    /// The id of the row that gives it.
    pub const fn row(&self) -> &RowId {
        &self.row
    }

    /// The key, as the guard passed it.
    pub const fn key(&self) -> &Writable<Row> {
        &self.key
    }

    /// The path in the place's file, outermost first.
    pub fn path(&self) -> &[String] {
        &self.path
    }

    /// What is put at the path.
    pub const fn put(&self) -> &Put {
        &self.put
    }
}

/// A place the generator reaches, as the layout reads a row's places. The
/// place writer takes only this, so a place is handed to it only from a layout:
/// nothing outside this crate builds one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ReachedPlace {
    reached: Reachable,
}

impl ReachedPlace {
    /// The place the generator reaches that this names.
    pub const fn reached(self) -> Reachable {
        self.reached
    }
}

/// The keys each place the generator reaches is given by a write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    user:    Vec<Laid>,
    project: Vec<Laid>,
    kept:    Vec<Held>,
}

impl Layout {
    /// The user settings, a place every layout reaches.
    pub const fn user(&self) -> ReachedPlace {
        ReachedPlace {
            reached: Reachable::UserSettings,
        }
    }

    /// The project's local settings, a place every layout reaches.
    pub const fn project(&self) -> ReachedPlace {
        ReachedPlace {
            reached: Reachable::ProjectSettings,
        }
    }

    /// Every place the layout reaches, the user settings first.
    pub const fn places(&self) -> [ReachedPlace; 2] {
        [self.user(), self.project()]
    }

    /// The keys `place` is given, in the order of the rows' ids.
    pub fn at(&self, place: ReachedPlace) -> &[Laid] {
        match place.reached {
            Reachable::UserSettings => &self.user,
            Reachable::ProjectSettings => &self.project,
        }
    }

    /// The keys of the `produced` rows no value was handed for, at both
    /// places: each laid nowhere, still a key the rows give, and so left as
    /// the place holds it rather than taken away.
    pub(crate) fn kept(&self) -> &[Held] {
        &self.kept
    }
}

/// The layout of `rows` under `guarded`, with `given` the values the seat's
/// classes compose at a key only classes give and `produced` the values
/// handed in for `produced` rows, each by the key row's id; or one line for
/// each row the guard refuses, and then no layout.
pub fn layout(
    guarded: &Guarded,
    rows: &Rows,
    given: &BTreeMap<String, SurfaceValue>,
    produced: &BTreeMap<String, SurfaceValue>,
) -> Result<Layout, Vec<Shown>> {
    let refused = refused_by(guarded, rows);
    if !refused.is_empty() {
        return Err(refused);
    }
    let mut laid = Vec::new();
    let mut kept = Vec::new();
    for (id, row) in rows.keys() {
        let Ok(key) = guarded.pass(row) else {
            continue;
        };
        let path = match row.form() {
            Form::Variable => {
                let mut p = vec!["env".to_string()];
                p.extend(row.key().as_slice().iter().cloned());
                p
            },
            _ => row.key().as_slice().to_vec(),
        };
        let value = match row.value() {
            Some(SurfaceValue::Produced) => produced.get(id),
            Some(v) => Some(v),
            None => given.get(id),
        };
        let Some(put) = value.and_then(|v| spelled(row.form(), v)) else {
            // A produced row no value was handed for still gives its key:
            // it is laid nowhere and kept as the place holds it.
            if row.value() == Some(&SurfaceValue::Produced) && row.reached() {
                kept.extend(Held::of(row.form(), row.key().as_slice()));
            }
            continue;
        };
        if !row.reached() {
            continue;
        }
        laid.push(Laid {
            row: row.id().clone(),
            key,
            form: row.form(),
            path,
            put,
        });
    }
    Ok(Layout {
        user: laid.clone(),
        project: laid,
        kept,
    })
}

/// What a place of a row of `form` is given for `value`: a variable's number
/// as text, `absent` as the key taken out, and nothing for a value that is
/// not held.
fn spelled(form: Form, value: &SurfaceValue) -> Option<Put> {
    match value {
        SurfaceValue::Absent => Some(Put::Take),
        SurfaceValue::Produced | SurfaceValue::Secret => None,
        SurfaceValue::Number(n) if form == Form::Variable => {
            Some(Put::Set(SurfaceValue::Text(n.to_string())))
        },
        v => Some(Put::Set(v.clone())),
    }
}
