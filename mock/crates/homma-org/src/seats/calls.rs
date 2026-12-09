//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The refusals over the rows of the calls a seat is given, `tool` and
//! `denial`, that need no engine: the shape of a denial and the pairs of tool
//! rows. A reference of a class to no row is the load's, which reads every
//! reference field of homma's kinds.

use std::collections::{BTreeMap, BTreeSet};

use super::check::Refusal;
use super::rows::{ClassRow, DenialRow, Rows, ToolRow};

/// Every refusal of the tool and denial rows alone, each naming the row by its
/// id and the file it lies in.
pub(crate) fn rows_refusals(rows: &Rows) -> Vec<Refusal> {
    let mut refused: Vec<Refusal> = rows.denials.values().flat_map(shape).collect();
    refused.extend(rows.tools.values().filter_map(reach));
    refused.extend(pairs(rows));
    refused.extend(unset_shell_tool(rows));
    refused
}

/// The lines of a tool row: `homma <verb>` alone and with arguments after it,
/// each as a rule on the host's shell tool `shell`.
pub fn tool_lines(shell: &str, t: &ToolRow) -> Vec<String> {
    let command = format!("homma {}", t.verb.join(" "));
    vec![format!("{shell}({command})"), format!("{shell}({command} *)")]
}

/// The lines of a denial, one of three forms. A host tool is its name; deny
/// lines are as written; leading words are `<shell>(<words> *)`, which also
/// matches the bare command, and each option beside them is three lines, the
/// option right after the words, later with more after it, and last. Nothing
/// where the form is a shell rule and `shell` is unset.
fn denial_lines(shell: Option<&str>, d: &DenialRow) -> Vec<String> {
    if let Some(tool) = &d.tool {
        return vec![tool.clone()];
    }
    if let Some(lines) = &d.lines {
        return lines.clone();
    }
    let (Some(shell), Some(words)) = (shell, &d.words) else {
        return Vec::new();
    };
    let words = words.join(" ");
    if d.options.is_empty() {
        return vec![format!("{shell}({words} *)")];
    }
    d.options
        .iter()
        .flat_map(|o| {
            [
                format!("{shell}({words} {o} *)"),
                format!("{shell}({words} * {o} *)"),
                format!("{shell}({words} * {o})"),
            ]
        })
        .collect()
}

/// What each class `held` gives of the calls: the class, the lines of its tool
/// rows to allow and the lines of its denials to deny. A reference to no row is
/// refused by the load, so none is missing here.
pub(crate) fn gifts(rows: &Rows, held: &[&ClassRow]) -> Vec<(String, Vec<String>, Vec<String>)> {
    let shell = rows.shell_tool();
    held.iter()
        .map(|c| {
            let allow = match shell {
                Some(shell) => {
                    c.tools
                        .iter()
                        .filter_map(|t| rows.tools.get(t))
                        .flat_map(|t| tool_lines(shell, t))
                        .collect()
                },
                None => Vec::new(),
            };
            let deny = c
                .denies
                .iter()
                .filter_map(|d| rows.denials.get(d))
                .flat_map(|d| denial_lines(shell, d))
                .collect();
            (c.id.clone(), allow, deny)
        })
        .collect()
}

/// Each tool row and each denial of leading words that a class gives, while
/// `[start] shell_tool` is unset: their lines are a rule on the shell tool,
/// whose name only that key gives. A row no class gives has no lines written.
fn unset_shell_tool(rows: &Rows) -> Vec<Refusal> {
    if rows.shell_tool().is_some() {
        return Vec::new();
    }
    let given = |pick: fn(&ClassRow) -> &Vec<String>| -> BTreeSet<&str> {
        rows.classes
            .values()
            .flat_map(|c| pick(c).iter().map(String::as_str))
            .collect()
    };
    let mut refused = Vec::new();
    for id in given(|c| &c.tools) {
        if let Some(t) = rows.tools.get(id) {
            refused.push(Refusal::new(format!(
                "the tool `{}` in {} gives lines that are a rule on the host's shell tool, and \
                 `[start] shell_tool` is unset",
                t.id, t.file
            )));
        }
    }
    for id in given(|c| &c.denies) {
        if let Some(d) = rows.denials.get(id).filter(|d| d.words.is_some()) {
            refused.push(Refusal::new(format!(
                "the denial `{}` in {} gives lines that are a rule on the host's shell tool, and \
                 `[start] shell_tool` is unset",
                d.id, d.file
            )));
        }
    }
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
