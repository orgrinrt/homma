//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface put <id>`: the value of a `produced` row, handed in by the
//! program that works it out, as JSON of a value's type on standard input,
//! and written to both places the generator reaches through the place
//! writer. Any other row, a guarded key, and a value that does not parse or
//! is of no type the row's form takes are refused, and the value is never
//! echoed: a refusal names the row by its key and says what was wrong.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;

use anyhow::{Context, Result};
use homma_api::surface_keys::{Form, PlaceWriter, Reachable};
use homma_core::Config;
use homma_org::surface_keys::{Said, Shown, SurfaceValue, layout, refused_by};
use serde_json::Value;

use super::place::Owned;
use super::write::writer;
use super::{Printer, bound_rows, guard};
use crate::cmd::Outcome;

/// `homma surface put <id>`.
pub fn put(cfg: &Config, manifest: &Path, id: &str, out: &mut Printer) -> Result<Outcome> {
    if super::home_moved(cfg)? {
        out.line(Shown::line().said(Said::HOME_IS_ANOTHER_SEAT_S));
    }
    // A bound seat's rows as its start read them, so a produced row no
    // commit carries is put into no place.
    let Some((rows, _)) = bound_rows(cfg, manifest, out)? else {
        return Ok(Outcome::Exit(1));
    };
    let Some(row) = rows.keys().values().find(|r| r.id().as_str() == id) else {
        out.line(Shown::line().said(Said::NO_ROW_OF_THAT_ID));
        return Ok(Outcome::Exit(1));
    };
    let guarded = guard(cfg);
    if guarded.pass(row).is_err() {
        for line in refused_by(&guarded, &rows) {
            out.line(line);
        }
        return Ok(Outcome::Exit(1));
    }
    if row.value() != Some(&SurfaceValue::Produced) {
        out.line(Shown::line().levels(row.key()).said(Said::NOT_PRODUCED));
        return Ok(Outcome::Exit(1));
    }
    let mut text = String::new();
    std::io::stdin()
        .read_to_string(&mut text)
        .context("reading standard input")?;
    let Some(value) = serde_json::from_str::<Value>(&text)
        .ok()
        .and_then(|v| value_of(row.form(), &v))
    else {
        out.line(
            Shown::line()
                .levels(row.key())
                .said(Said::NO_VALUE_OF_ITS_TYPE),
        );
        return Ok(Outcome::Exit(1));
    };
    let produced = BTreeMap::from([(id.to_string(), value)]);
    let laid = match layout(&guarded, &rows, &BTreeMap::new(), &produced) {
        Ok(l) => l,
        Err(refused) => {
            for line in refused {
                out.line(line);
            }
            return Ok(Outcome::Exit(1));
        },
    };
    let writer = writer(cfg)?;
    for place in [Reachable::UserSettings, Reachable::ProjectSettings] {
        let set = Owned {
            laid:  laid
                .at(place)
                .iter()
                .filter(|l| l.row().as_str() == id)
                .cloned()
                .collect(),
            lists: Vec::new(),
            hooks: None,
            whole: false,
        };
        writer
            .write(place, set)
            .with_context(|| format!("writing {}", place.as_str()))?;
    }
    Ok(Outcome::Ok)
}

/// The surface value `v` spells for a key of `form`: a variable takes text
/// or an integer, a setting text, an integer, a flag or a list of text; any
/// other value is none.
pub(super) fn value_of(form: Form, v: &Value) -> Option<SurfaceValue> {
    match (form, v) {
        (Form::Account, _) => None,
        (_, Value::String(t)) => Some(SurfaceValue::Text(t.clone())),
        (_, Value::Number(n)) => n.as_i64().map(SurfaceValue::Number),
        (Form::Setting, Value::Bool(b)) => Some(SurfaceValue::Flag(*b)),
        (Form::Setting, Value::Array(items)) => {
            let items = items
                .iter()
                .map(|i| i.as_str().map(str::to_string))
                .collect::<Option<Vec<String>>>()?;
            Some(SurfaceValue::Items {
                items,
                item_field: None,
            })
        },
        _ => None,
    }
}
