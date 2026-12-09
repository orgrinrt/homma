//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The refusals over the rows of the calls a seat is given, `tool` and
//! `denial`, that need no engine: the shape of a denial and the pairs of tool
//! rows. A reference of a class to no row is the load's, which reads every
//! reference field of homma's kinds.

use std::collections::BTreeMap;

use super::check::Refusal;
use super::rows::{DenialRow, Rows, ToolRow};

/// Every refusal of the tool and denial rows alone, each naming the row by its
/// id and the file it lies in.
pub(crate) fn rows_refusals(rows: &Rows) -> Vec<Refusal> {
    let mut refused: Vec<Refusal> = rows.denials.values().flat_map(shape).collect();
    refused.extend(rows.tools.values().filter_map(reach));
    refused.extend(pairs(rows));
    refused
}

/// A denial's shape: exactly one of `tool`, `words` and `lines`, no `options`
/// beside `tool` or `lines`, and neither `words` nor `lines` empty.
fn shape(d: &DenialRow) -> Vec<Refusal> {
    let mut refused = Vec::new();
    let said = |what: &str| Refusal::new(format!("the denial `{}` in {} {what}", d.id, d.file));
    let given = usize::from(d.tool.is_some())
        + usize::from(d.words.is_some())
        + usize::from(d.lines.is_some());
    if given != 1 {
        refused.push(said(
            "holds none or several of `tool`, `words` and `lines`, and holds exactly one",
        ));
    }
    if !d.options.is_empty() && d.words.is_none() {
        refused.push(said(
            "has `options` beside `tool` or `lines`, and they go only beside `words`",
        ));
    }
    if d.words.as_ref().is_some_and(Vec::is_empty) {
        refused.push(said("has an empty `words`"));
    }
    if d.lines.as_ref().is_some_and(Vec::is_empty) {
        refused.push(said("has an empty `lines`"));
    }
    refused
}

/// A tool row's `reach` is `host` or `workspace`, and its `verb` is not empty.
fn reach(t: &ToolRow) -> Option<Refusal> {
    if t.verb.is_empty() {
        return Some(Refusal::new(format!(
            "the tool `{}` in {} has an empty `verb`, and a verb is the words that run it",
            t.id, t.file
        )));
    }
    if t.reach == "host" || t.reach == "workspace" {
        return None;
    }
    Some(Refusal::new(format!(
        "the tool `{}` in {} has a `reach` that is neither `host` nor `workspace`",
        t.id, t.file
    )))
}

/// Two tool rows with one verb, and two whose `stands_for` share an entry,
/// each naming both rows.
fn pairs(rows: &Rows) -> Vec<Refusal> {
    let mut refused = Vec::new();
    let mut by_verb: BTreeMap<&[String], &ToolRow> = BTreeMap::new();
    let mut by_entry: BTreeMap<&str, &ToolRow> = BTreeMap::new();
    for t in rows.tools.values() {
        if let Some(first) = by_verb.insert(&t.verb, t).filter(|_| !t.verb.is_empty()) {
            refused.push(Refusal::new(format!(
                "the tools `{}` and `{}` have one verb, and no two verbs stand over one command",
                first.id, t.id
            )));
        }
        for entry in &t.stands_for {
            if let Some(first) = by_entry.insert(entry, t).filter(|f| f.id != t.id) {
                refused.push(Refusal::new(format!(
                    "the tools `{}` and `{}` both stand for `{entry}`, and no two verbs stand \
                     over one tool of the host",
                    first.id, t.id
                )));
            }
        }
    }
    refused
}
