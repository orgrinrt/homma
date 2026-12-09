//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat given`: what a seat is given, through the printer.

use std::path::Path;

use anyhow::Result;
use homma_api::Workspace;
use homma_api::surface_keys::KeyPlace;
use homma_core::Config;
use homma_org::seats::Rows;
use homma_org::seats::named::{self, Named};
use homma_org::surface_keys::route::UserHook;
use homma_org::surface_keys::{
    Guarded,
    HookEvent,
    PlaceGiven,
    Put,
    ReachedPlace,
    Said,
    Shown,
    SurfaceValue,
    Word,
    Writable,
};

use super::against::compared;
use super::compose::{composed, of_role};
use super::rows_now;
use crate::cmd::Outcome;
use crate::cmd::surface::{Given, Printer, entry_of, guard};

/// `homma seat given [<id>]`: with no id, the bound seat from the binding record; with a seat's or
/// a role's id, that seat composed from the checked-out head and nothing written. For each place
/// the generator reaches, the user settings first: each key the layout gives it, a guarded key
/// and each hook registration of the user settings. With `against`, the user settings the seat
/// would be given are compared with that file instead, and only the differences are printed; `list`
/// names the vendor's list of keys, which names more of the paths that differ.
pub fn given(
    cfg: &Config,
    manifest: &Path,
    ws: &Workspace,
    id: Option<&str>,
    against: Option<&Path>,
    list: Option<&Path>,
    out: &mut Printer,
) -> Result<Outcome> {
    let given = match id {
        None => {
            let Some(record) = super::bound_record(&cfg.workspace.path)? else {
                out.line(Shown::line().said(Said::NO_SEAT_IS_BOUND_SO_NOTHING_IS_GIVEN));
                return Ok(Outcome::Ok);
            };
            Given::read(cfg, manifest, record, out)?
        },
        Some(id) => {
            let (rows, seats) = match composed(cfg, manifest, ws, &[id.to_string()])? {
                Ok(c) => c,
                Err(refused) => {
                    for line in refused {
                        out.refusal(&line);
                    }
                    return Ok(Outcome::Exit(1));
                },
            };
            let seat = match seats.into_iter().find(|s| s.row_id().as_str() == id) {
                Some(seat) => seat,
                None => {
                    match of_role(&rows, ws, id) {
                        Ok(seat) => seat,
                        Err(refused) => {
                            for line in refused {
                                out.refusal(&line);
                            }
                            return Ok(Outcome::Exit(1));
                        },
                    }
                },
            };
            Given::of_composed(cfg, rows, &seat, out)?
        },
    };
    let Some(given) = given else {
        return Ok(Outcome::Exit(1));
    };
    let guarded = guard(cfg);
    // The binding record holds the key rows and the denial rows alone, so the classes that gave a
    // value are named by the rows as they now are, where they load.
    let head = id.is_none().then(|| rows_now(cfg, manifest)).flatten();
    let names = head.as_ref().unwrap_or(&given.rows);
    if let Some(file) = against {
        return compared(cfg, &given, names, &guarded, file, list, out);
    }
    for place in given.laid.places() {
        out.line(Shown::line().key_place(KeyPlace::Reachable(place.reached())));
        keys(&given, names, place, out);
        let owned = given.owned(place);
        guarded_keys(&guarded, &owned, out);
        if let Some(hooks) = owned.hooks() {
            registrations(hooks, out);
        }
    }
    Ok(Outcome::Ok)
}

/// One line each key the layout gives `place`: its levels, its value where it is a number, a flag,
/// `absent` or `produced` and the word `text` or `items` where it is not, and the classes that
/// gave it or the word `row` where it is the key row's own value.
fn keys(given: &Given, names: &Rows, place: ReachedPlace, out: &mut Printer) {
    for laid in given.laid.at(place) {
        let Some(row) = given.rows.keys().get(laid.row().as_str()) else {
            continue;
        };
        let line = Shown::line().levels(laid.key().levels());
        let line = match laid.put() {
            Put::Set(v) => line.value(v),
            Put::Take => line.word(Word::Absent),
        };
        out.line(from(
            given,
            names,
            row.value().is_some(),
            laid.row().as_str(),
            line,
        ));
    }
    for row in given.rows.keys().values() {
        if row.value() == Some(&SurfaceValue::Produced) && row.reached() {
            let line = Shown::line().levels(row.key()).word(Word::Produced);
            out.line(line.said(Said::ROW));
        }
    }
}

/// `line` with the classes that gave the value of the row `id`, or the word `row` where the row
/// holds its own.
fn from(given: &Given, names: &Rows, own: bool, id: &str, line: Shown) -> Shown {
    if own {
        return line.said(Said::ROW);
    }
    let classes = given.from.get(id).map(Vec::as_slice).unwrap_or_default();
    named::ids(
        line.said(Said::GIVEN_BY),
        names,
        Named::Class,
        classes.iter().map(String::as_str),
        Said::NONE,
    )
}

/// One line each guarded key and side the seat gives: the guarded entry's levels and the count of
/// its allowed or denied items, the permission lines among them.
fn guarded_keys(guarded: &Guarded, owned: &PlaceGiven, out: &mut Printer) {
    let mut line_of = |path: &[String], items: &serde_json::Value| {
        let Some(entry) = entry_of(guarded, path) else {
            return;
        };
        let line = Shown::line().levels(entry.levels());
        let (allowed, denied) = counts(path, items);
        let line = match (allowed, denied) {
            (a, 0) => line.said(Said::ALLOWED).count(a),
            (0, d) => line.said(Said::DENIED).count(d),
            (a, d) => {
                line.said(Said::ALLOWED)
                    .count(a)
                    .said(Said::DENIED)
                    .count(d)
            },
        };
        out.line(line);
    };
    for list in owned.lists() {
        line_of(list.key().path().as_slice(), list.items());
    }
    for side in owned.permissions() {
        line_of(&side.key().path(), side.items());
    }
}

/// The count of allowed and of denied items a guarded key's items hold: an array is the denied
/// ones where its path ends on the deny side and the allowed ones otherwise, and an object holds
/// each item with whether it is given.
fn counts(path: &[String], items: &serde_json::Value) -> (usize, usize) {
    match items {
        serde_json::Value::Array(a) if path.last().is_some_and(|l| l == "deny") => (0, a.len()),
        serde_json::Value::Array(a) => (a.len(), 0),
        serde_json::Value::Object(o) => {
            let given = o.values().filter(|v| v.as_bool() == Some(true)).count();
            (given, o.len() - given)
        },
        _ => (0, 0),
    }
}

/// One line each event the registrations of the user settings are on, with their count.
fn registrations(hooks: &[Writable<UserHook>], out: &mut Printer) {
    for (event, count) in HookEvent::counted(hooks) {
        out.line(
            Shown::line()
                .said(Said::REGISTRATIONS_ON)
                .event(&event)
                .count(count),
        );
    }
}
