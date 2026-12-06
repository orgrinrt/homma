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
//! out; a `produced` row only once its value has been handed in. A variable
//! whose place is `env_dialog` and that is no secret is laid in the `env` of
//! both places as its copy. A secret is laid nowhere.

use std::collections::BTreeMap;

use homma_api::surface_keys::{ByHand, Form, Reachable};

use super::{Guarded, KeyRow, RowId, Shown, SurfaceValue, Writable, refused_by};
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
    key:  Writable,
    path: Vec<String>,
    put:  Put,
}

impl Laid {
    /// The id of the row that gives it.
    pub const fn row(&self) -> &RowId {
        &self.row
    }

    /// The key, as the guard passed it.
    pub const fn key(&self) -> &Writable {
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

/// The keys each place the generator reaches is given by a write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    user:    Vec<Laid>,
    project: Vec<Laid>,
}

impl Layout {
    /// The keys `place` is given, in the order of the rows' ids.
    pub fn at(&self, place: Reachable) -> &[Laid] {
        match place {
            Reachable::UserSettings => &self.user,
            Reachable::ProjectSettings => &self.project,
        }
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
    for (id, row) in rows.keys() {
        let Ok(key) = guarded.pass(row) else {
            continue;
        };
        let value = match row.value() {
            Some(SurfaceValue::Produced) => produced.get(id),
            Some(v) => Some(v),
            None => given.get(id),
        };
        let Some(put) = value.and_then(|v| spelled(row.form(), v)) else {
            continue;
        };
        if !reached(row) {
            continue;
        }
        let path = match row.form() {
            Form::Variable => {
                let mut p = vec!["env".to_string()];
                p.extend(row.key().as_slice().iter().cloned());
                p
            },
            _ => row.key().as_slice().to_vec(),
        };
        laid.push(Laid {
            row: row.id().clone(),
            key,
            path,
            put,
        });
    }
    Ok(Layout {
        user:    laid.clone(),
        project: laid,
    })
}

/// Whether the generator writes the row at the places it reaches: a row with
/// no place a person writes, and the copy of a variable of `env_dialog`. An
/// account setting is reached nowhere.
fn reached(row: &KeyRow) -> bool {
    if row.form().reached().is_empty() {
        return false;
    }
    row.by_hand().is_empty()
        || (row.form() == Form::Variable && row.by_hand().contains(&ByHand::EnvDialog))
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
