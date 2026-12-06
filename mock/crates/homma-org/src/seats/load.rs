//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Reading the rows of homma's kinds through the registry.

use mockspace_registry::{Closed, Registry, RowRef, Scalar, Unresolved, Value, load_registry_for};

use super::check::Refusal;
use super::content::Content;
use super::fields::HOMMA_KINDS;
use super::rows::{ClassRow, RoleRow, Rows, SeatRow};

/// Every row of homma's kinds in the content repository.
///
/// Refuses with each refusal of the registry, one a line, and with a store the
/// registry could not read.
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
            .map(|r| Refusal::new(r.to_string())),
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
                rows.seats.insert(id.clone(), SeatRow {
                    id,
                    classes: list(&row, "classes").unwrap_or_default(),
                    identity: text(&row, "identity"),
                    agent: text(&row, "agent"),
                    description: text(&row, "description").unwrap_or_default(),
                    file,
                });
            },
            "seat_class" => {
                rows.classes.insert(id.clone(), ClassRow {
                    id,
                    agent: text(&row, "agent"),
                    dispatches: list(&row, "dispatches").unwrap_or_default(),
                    description: text(&row, "description").unwrap_or_default(),
                    file,
                });
            },
            "role" => {
                rows.roles.insert(id.clone(), RoleRow {
                    id,
                    seat: text(&row, "seat"),
                    classes: list(&row, "classes"),
                    description: text(&row, "description").unwrap_or_default(),
                    file,
                });
            },
            _ => {},
        }
    }
    Ok(rows)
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
        if !HOMMA_KINDS.contains(&kind) {
            continue;
        }
        let Some(declared) = row.kind() else {
            continue;
        };
        for field in &declared.fields {
            let Scalar::Row(target) = &field.ty.scalar else {
                continue;
            };
            if !HOMMA_KINDS.contains(&target.as_str()) {
                continue;
            }
            let named = match row.field(&field.name) {
                Some(Value::List(items)) => items.iter().filter_map(Value::as_str).collect(),
                Some(v) => v.as_str().into_iter().collect(),
                None => Vec::new(),
            };
            for id in named {
                if registry.row(target, id).is_none() {
                    refused.push(Refusal::new(format!(
                        "the {kind} `{}` in {} names `{id}` in `{}`, and no {target} row is `{id}`",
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
fn text(row: &RowRef<'_>, field: &str) -> Option<String> {
    row.field(field)
        .and_then(Value::<Unresolved>::as_str)
        .map(str::to_string)
}

/// A field holding a list of texts or row keys, `None` where the row has none.
fn list(row: &RowRef<'_>, field: &str) -> Option<Vec<String>> {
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
