//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Reading the rows of homma's kinds through the registry.

use std::collections::BTreeMap;

use mockspace_registry::{Closed, Registry, Scalar, Unresolved, Value, load_registry_for};

use super::check::Refusal;
use super::content::Content;
use super::fields::is_homma_kind;
use super::rows::{
    ClassList,
    ClassRow,
    DenialRow,
    Reach,
    RemovalRow,
    RepositoryRow,
    RoleRow,
    RoleTarget,
    Rows,
    SeatRow,
    StepMiss,
    StepRow,
    ToolRow,
};
use crate::surface_keys::read::{self, Fields};
use crate::surface_keys::{GuardedList, ListShape, PERMISSIONS, RowId, RowPlace};

/// Every row of homma's kinds in the content repository.
///
/// Refuses with each refusal of the registry, one a line printed by what it
/// names and never by a value written, and with a store the registry could not
/// read.
pub fn load(content: &Content) -> Result<Rows, Vec<Refusal>> {
    let mut refused = super::fields::retyped(content);
    let registry = load_registry_for(content).map_err(|e| {
        let mut all = refused.clone();
        all.push(Refusal::new(format!("the registry could not be read: {e}")));
        all
    })?;
    refused.extend(
        registry
            .refusals()
            .iter()
            .map(|r| Refusal::new(super::refused::line(r, content))),
    );
    refused.extend(unanswered(content, &registry));
    if !refused.is_empty() {
        return Err(refused);
    }
    let mut rows = Rows::default();
    for row in registry.rows() {
        let id = row.id().key().to_string();
        let file = relative(content, row.place().file());
        match row.id().kind() {
            "seat" => {
                let Some(classes) = ClassList::new(list(&row, "classes").unwrap_or_default())
                else {
                    refused.push(Refusal::new(format!(
                        "the seat `{id}` holds no class, and a seat is given everything by its \
                         classes"
                    )));
                    continue;
                };
                rows.seats.insert(id.clone(), SeatRow {
                    id,
                    classes,
                    identity: text(&row, "identity"),
                    agent: text(&row, "agent"),
                    answers: list(&row, "answers").unwrap_or_default(),
                    description: text(&row, "description").unwrap_or_default(),
                    file,
                });
            },
            "seat_class" => {
                rows.classes.insert(id.clone(), ClassRow {
                    id,
                    agent: text(&row, "agent"),
                    dispatches: list(&row, "dispatches").unwrap_or_default(),
                    values: list(&row, "values").unwrap_or_default(),
                    lists: list(&row, "lists").unwrap_or_default(),
                    steps: list(&row, "steps").unwrap_or_default(),
                    reads: list(&row, "reads").unwrap_or_default(),
                    pushes: list(&row, "pushes").unwrap_or_default(),
                    prompt_fields: list(&row, "prompt_fields").unwrap_or_default(),
                    tools: list(&row, "tools").unwrap_or_default(),
                    denies: list(&row, "denies").unwrap_or_default(),
                    removes: list(&row, "removes").unwrap_or_default(),
                    keeps: list(&row, "keeps").unwrap_or_default(),
                    description: text(&row, "description").unwrap_or_default(),
                    file,
                });
            },
            "removal" => {
                match removal_row(&row, id.clone(), file) {
                    Ok(r) => {
                        rows.removals.insert(id, r);
                    },
                    Err(r) => refused.push(r),
                }
            },
            "start_step" => {
                let run = list(&row, "run").unwrap_or_default();
                if row.field("run").is_some() && run.is_empty() {
                    refused.push(Refusal::new(format!(
                        "the start_step `{id}` in {file} has an empty `run`, and a step is a \
                         program"
                    )));
                    continue;
                }
                let check = list(&row, "check").unwrap_or_default();
                if row.field("check").is_some() && check.is_empty() {
                    refused.push(Refusal::new(format!(
                        "the start_step `{id}` in {file} has an empty `check`, and a check is a \
                         program"
                    )));
                    continue;
                }
                let inputs = list(&row, "inputs").unwrap_or_default();
                if row.field("inputs").is_some() && inputs.is_empty() {
                    refused.push(Refusal::new(format!(
                        "the start_step `{id}` in {file} has an empty `inputs`, and the paths a \
                         check reads are at least one"
                    )));
                    continue;
                }
                let miss = match row.field("miss") {
                    None => Some(StepMiss::Stop),
                    Some(_) => text(&row, "miss").as_deref().and_then(StepMiss::read),
                };
                let Some(miss) = miss else {
                    refused.push(Refusal::new(format!(
                        "the start_step `{id}` in {file} has a `miss` that is neither `stop` nor \
                         `report`"
                    )));
                    continue;
                };
                rows.steps.insert(id.clone(), StepRow {
                    id,
                    run,
                    after: list(&row, "after").unwrap_or_default(),
                    when: list(&row, "when").unwrap_or_default(),
                    repositories: list(&row, "repositories").unwrap_or_default(),
                    prompt: flag(&row, "prompt"),
                    check,
                    within: text(&row, "within"),
                    limit: row.field("limit").and_then(Value::<Unresolved>::as_integer),
                    every_seat: flag(&row, "every_seat"),
                    miss,
                    inputs,
                    description: text(&row, "description").unwrap_or_default(),
                    file,
                });
            },
            "repository" => {
                let remote = text(&row, "remote").unwrap_or_default();
                let directory =
                    text(&row, "directory").unwrap_or_else(|| default_directory(&remote));
                rows.repositories.insert(id.clone(), RepositoryRow {
                    id,
                    remote,
                    directory,
                    description: text(&row, "description").unwrap_or_default(),
                    file,
                });
            },
            "tool" => {
                match tool_row(&row, id.clone(), file) {
                    Ok(t) => {
                        rows.tools.insert(id, t);
                    },
                    Err(r) => refused.push(r),
                }
            },
            "denial" => {
                let line = row.place().line();
                rows.denials
                    .insert(id.clone(), denial_row(&row, id, file, line));
            },
            "role" => {
                let target = match target(&id, text(&row, "seat"), list(&row, "classes")) {
                    Ok(t) => t,
                    Err(r) => {
                        refused.push(r);
                        continue;
                    },
                };
                rows.roles.insert(id.clone(), RoleRow {
                    id,
                    target,
                    description: text(&row, "description").unwrap_or_default(),
                    file,
                });
            },
            "surface_key" => {
                let place = RowPlace::read(file, row.place().line());
                match read::key_row(&row, RowId::read(id.clone()), place) {
                    Ok(key) => {
                        rows.keys.insert(id, key);
                    },
                    Err(r) => refused.extend(r),
                }
            },
            "surface_value" => {
                let place = RowPlace::read(file, row.place().line());
                match read::value_row(&row, RowId::read(id.clone()), place) {
                    Ok(value) => {
                        rows.values.insert(id, value);
                    },
                    Err(r) => refused.push(r),
                }
            },
            _ => {},
        }
    }
    for value in rows.values.values() {
        if let Some(key) = rows.keys.get(value.key().as_str()) {
            refused.extend(read::value_at(value, key));
        }
    }
    match lists(content, &rows) {
        Ok(read) => rows.lists = read,
        Err(r) => refused.extend(r),
    }
    rows.facts = content.removal_facts();
    rows.sources = content.source_words().map(<[String]>::to_vec);
    rows.shell_tool = content.shell_tool_name().map(str::to_string);
    if refused.is_empty() { Ok(rows) } else { Err(refused) }
}

/// The guarded lists `[surface] lists` names, each read from its file, or
/// the refusals: a file that does not read, a class naming a list that is
/// not named there, and a key two lists spell two ways.
fn lists(content: &Content, rows: &Rows) -> Result<BTreeMap<String, GuardedList>, Vec<Refusal>> {
    let mut refused = Vec::new();
    let mut read = BTreeMap::new();
    for (name, file) in content.list_files() {
        let text = match std::fs::read_to_string(content.root().join(file)) {
            Ok(t) => t,
            Err(_) => {
                refused.push(Refusal::new(format!(
                    "the guarded list `{name}` is named at {file}, and no file there reads"
                )));
                continue;
            },
        };
        match GuardedList::read(file, &text, content.guard()) {
            Ok(l)
                if l.deny()
                    .iter()
                    .any(|i| i.key.first().map(String::as_str) == Some(PERMISSIONS)) =>
            {
                refused.push(Refusal::new(format!(
                    "the guarded list `{name}` at {file} has a deny side under `{PERMISSIONS}`, and \
                     a deny line is a denial row, so the list holds the allow side alone"
                )));
            },
            Ok(l) => {
                read.insert(name.clone(), l);
            },
            Err(line) => refused.push(Refusal::new(line)),
        }
    }
    for class in rows.classes.values() {
        for name in class
            .lists
            .iter()
            .filter(|n| !content.list_files().contains_key(*n))
        {
            refused.push(Refusal::new(format!(
                "the seat_class `{}` in {} names `{name}` in `lists`, and `[surface] lists` names \
                 no such list",
                class.id, class.file
            )));
        }
    }
    let mut spelled: BTreeMap<&Vec<String>, (&str, ListShape)> = BTreeMap::new();
    for (name, list) in &read {
        for (key, shape) in list.shapes() {
            match spelled.get(key) {
                Some((other, was)) if was != shape => {
                    refused.push(Refusal::new(format!(
                        "the guarded lists `{other}` and `{name}` spell the items of `{}` two \
                         ways",
                        key.join(".")
                    )));
                },
                Some(_) => {},
                None => {
                    spelled.insert(key, (name.as_str(), *shape));
                },
            }
        }
    }
    if refused.is_empty() { Ok(read) } else { Err(refused) }
}

/// What the role `id` names, from its `seat` and its `classes` as written:
/// exactly one of a seat and a non-empty list of classes, or its line.
fn target(
    id: &str,
    seat: Option<String>,
    classes: Option<Vec<String>>,
) -> Result<RoleTarget, Refusal> {
    match (seat, classes) {
        (Some(s), None) => Ok(RoleTarget::Seat(s)),
        (None, Some(c)) => {
            ClassList::new(c).map(RoleTarget::Classes).ok_or_else(|| {
                Refusal::new(format!("the role `{id}` names an empty list of classes"))
            })
        },
        (Some(_), Some(_)) => {
            Err(Refusal::new(format!(
                "the role `{id}` names both a seat and classes, and names exactly one"
            )))
        },
        (None, None) => {
            Err(Refusal::new(format!(
                "the role `{id}` names neither a seat nor classes, and names exactly one"
            )))
        },
    }
}

/// Every reference of a row of homma's kinds to a row of homma's kinds that no
/// row answers, one refusal each, naming the row, the field and the id.
///
/// Which fields are references is read off the kinds as folded, so a field
/// homma's layer adds is resolved with no change here.
fn unanswered(content: &Content, registry: &Registry<Closed>) -> Vec<Refusal> {
    let mut refused = Vec::new();
    for row in registry.rows() {
        let kind = row.id().kind();
        if !is_homma_kind(kind) {
            continue;
        }
        let Some(declared) = row.kind() else {
            continue;
        };
        for field in &declared.fields {
            let Scalar::Row(target) = &field.ty.scalar else {
                continue;
            };
            if !is_homma_kind(target) {
                continue;
            }
            let named = match row.field(&field.name) {
                Some(Value::List(items)) => items.iter().filter_map(Value::as_str).collect(),
                Some(v) => v.as_str().into_iter().collect(),
                None => Vec::new(),
            };
            for id in named {
                if registry.row(target, id).is_none() {
                    // The name no row answers is not printed: the row's kind,
                    // key, file and field say where it lies.
                    refused.push(Refusal::new(format!(
                        "the {kind} `{}` in {} names in `{}` a {target} no row answers",
                        row.id().key(),
                        relative(content, row.place().file()),
                        field.name,
                    )));
                }
            }
        }
    }
    refused
}

/// A row's file as the repository names it, under its root.
fn relative(content: &Content, file: &str) -> String {
    let path = std::path::Path::new(file);
    path.strip_prefix(content.root())
        .unwrap_or(path)
        .to_string_lossy()
        .into_owned()
}

/// A field holding one text or row key.
pub(crate) fn text<R: Fields + ?Sized>(row: &R, field: &str) -> Option<String> {
    row.field(field)
        .and_then(Value::<Unresolved>::as_str)
        .map(str::to_string)
}

/// A field holding a flag; false where the row has none.
fn flag<R: Fields + ?Sized>(row: &R, field: &str) -> bool {
    row.field(field)
        .and_then(Value::<Unresolved>::as_bool)
        .unwrap_or(false)
}

/// The directory a repository lies in where its row writes none: the last
/// segment of the remote, a trailing separator and a `.git` taken off.
fn default_directory(remote: &str) -> String {
    let trimmed = remote.trim_end_matches('/');
    let trimmed = trimmed.strip_suffix(".git").unwrap_or(trimmed);
    let trimmed = trimmed.trim_end_matches('/');
    trimmed
        .rsplit(['/', ':'])
        .next()
        .unwrap_or_default()
        .to_string()
}

/// The `tool` row `id` of `file` from its fields, as a row of the registry is read and as one in its
/// row form is read back; refused where its `reach` is neither `host` nor `workspace`.
pub(crate) fn tool_row<R: Fields + ?Sized>(
    row: &R,
    id: String,
    file: String,
) -> Result<ToolRow, Refusal> {
    let Some(reach) = text(row, "reach").as_deref().and_then(Reach::read) else {
        return Err(Refusal::new(format!(
            "the tool `{id}` in {file} has a `reach` that is neither `host` nor `workspace`"
        )));
    };
    Ok(ToolRow {
        id,
        verb: list(row, "verb").unwrap_or_default(),
        reach,
        stands_for: list(row, "stands_for").unwrap_or_default(),
        description: text(row, "description").unwrap_or_default(),
        file,
    })
}

/// The `removal` row `id` of `file` from its fields, as a row of the registry is read and as one in
/// its row form is read back; refused where it names no path.
pub(crate) fn removal_row<R: Fields + ?Sized>(
    row: &R,
    id: String,
    file: String,
) -> Result<RemovalRow, Refusal> {
    let paths = list(row, "paths").unwrap_or_default();
    if paths.is_empty() {
        return Err(Refusal::new(format!(
            "the removal `{id}` in {file} has no `paths`, and a removal takes away at least one"
        )));
    }
    Ok(RemovalRow {
        id,
        paths,
        limit: row
            .field("limit")
            .and_then(Value::<Unresolved>::as_integer)
            .unwrap_or(0),
        description: text(row, "description").unwrap_or_default(),
        file,
    })
}

/// The `denial` row `id` of `file` at `line` from its fields, as a row of the registry is read and
/// as one in its row form is read back.
pub(crate) fn denial_row<R: Fields + ?Sized>(
    row: &R,
    id: String,
    file: String,
    line: u32,
) -> DenialRow {
    DenialRow {
        id,
        tool: text(row, "tool"),
        words: list(row, "words"),
        options: list(row, "options").unwrap_or_default(),
        lines: list(row, "lines"),
        reason: text(row, "reason").unwrap_or_default(),
        instead: text(row, "instead").unwrap_or_default(),
        file,
        line,
    }
}

/// A field holding a list of texts or row keys, `None` where the row has none.
pub(crate) fn list<R: Fields + ?Sized>(row: &R, field: &str) -> Option<Vec<String>> {
    row.field(field)
        .and_then(Value::<Unresolved>::as_list)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::<Unresolved>::as_str)
                .map(str::to_string)
                .collect()
        })
}
