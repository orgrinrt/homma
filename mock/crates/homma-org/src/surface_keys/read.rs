//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The read of a `surface_key` row and of a `surface_value` row into their
//! types, with the checks that span a row's fields. Each refusal names the
//! kind, the row, its file and line and the fields, and never a value.

use std::collections::BTreeMap;

use homma_api::ContainedPath;
use homma_api::surface_keys::{ByHand, Form, KeyPlace, Miss};
use mockspace_registry::{RowRef, Unresolved, Value};
use serde::{Deserialize, Serialize};

use super::{KeyLevels, KeyRow, RowId, RowPlace, SurfaceValue, ValueRow};
use crate::seats::Refusal;
use crate::seats::load::{list, text};

/// The fields of a row as written, by name: a row the registry read, or a
/// row in its row form read back from the binding record.
pub(crate) trait Fields {
    /// The field `name`, where the row holds it.
    fn field(&self, name: &str) -> Option<&Value<Unresolved>>;
}

impl Fields for RowRef<'_> {
    fn field(&self, name: &str) -> Option<&Value<Unresolved>> {
        RowRef::field(self, name)
    }
}

impl Fields for BTreeMap<String, Value<Unresolved>> {
    fn field(&self, name: &str) -> Option<&Value<Unresolved>> {
        self.get(name)
    }
}

/// A `surface_key` row in its row form, as the binding record holds it: its
/// id, its file and line, and its fields as a row writes them. It is made from
/// a row the read gave and read back through the same read, so whatever it
/// holds reaches a place only as a row read passes it. It is written by
/// `Serialize`, and only [`KeyRowForm::recorded_in`], a read of the binding
/// record's file under a contained root, reads one: it has no `Deserialize`
/// of its own, no `Default` and no `From` of anything.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct KeyRowForm(RowForm);

/// The fields of a row form, read only by this module.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RowForm {
    pub(super) id:     String,
    pub(super) file:   String,
    pub(super) line:   u32,
    pub(super) fields: toml::Table,
}

/// What the binding record holds that the read of its key rows takes: the key
/// rows the start read, a field the record always carries; every other field
/// is the engine's.
#[derive(Deserialize)]
struct Held {
    keys: Vec<RowForm>,
}

impl KeyRowForm {
    /// The key rows the binding record at `file` holds, in their row form;
    /// none where there is no record; or its refusal by path, line and
    /// column, never by the reader's message, a record that holds no field of
    /// key rows among them.
    pub fn recorded_in(file: &ContainedPath) -> Result<Vec<Self>, String> {
        let held: Option<Held> = super::committed::toml_at(file, "the binding record")?;
        Ok(held
            .map(|h| h.keys.into_iter().map(Self).collect())
            .unwrap_or_default())
    }

    /// The row form of `row`.
    pub fn of(row: &KeyRow) -> Self {
        let words =
            |w: Vec<&str>| toml::Value::Array(w.into_iter().map(toml::Value::from).collect());
        let mut fields = toml::Table::new();
        fields.insert(
            "key".into(),
            words(row.key().as_slice().iter().map(String::as_str).collect()),
        );
        fields.insert("form".into(), row.form().as_str().into());
        match row.value() {
            Some(SurfaceValue::Text(t)) => {
                fields.insert("text".into(), t.as_str().into());
            },
            Some(SurfaceValue::Number(n)) => {
                fields.insert("number".into(), (*n).into());
            },
            Some(SurfaceValue::Flag(b)) => {
                fields.insert("flag".into(), (*b).into());
            },
            Some(SurfaceValue::Items {
                items,
                item_field,
            }) => {
                fields.insert(
                    "items".into(),
                    words(items.iter().map(String::as_str).collect()),
                );
                if let Some(f) = item_field {
                    fields.insert("item_field".into(), f.as_str().into());
                }
            },
            Some(SurfaceValue::Absent) => {
                fields.insert("absent".into(), true.into());
            },
            Some(SurfaceValue::Produced) => {
                fields.insert("produced".into(), true.into());
            },
            Some(SurfaceValue::Secret) => {
                fields.insert("secret".into(), true.into());
            },
            None => {},
        }
        if !row.by_hand().is_empty() {
            fields.insert(
                "by_hand".into(),
                words(row.by_hand().iter().map(|b| b.as_str()).collect()),
            );
        }
        if !row.seen_read().is_empty() {
            fields.insert(
                "seen_read".into(),
                words(row.seen_read().iter().map(|p| p.as_str()).collect()),
            );
        }
        match row.miss() {
            Some(Miss::Stop(_)) => {
                fields.insert("miss".into(), "stop".into());
            },
            Some(Miss::Report) => {
                fields.insert("miss".into(), "report".into());
            },
            None => {},
        }
        if row.own() {
            fields.insert("own".into(), true.into());
        }
        Self(RowForm {
            id: row.id().as_str().to_string(),
            file: row.place().file().to_string(),
            line: row.place().line(),
            fields,
        })
    }

    /// The row this form holds, read as the registry's row is read, or each
    /// refusal of it.
    pub fn read(&self) -> Result<KeyRow, Vec<Refusal>> {
        let Self(form) = self;
        let fields: BTreeMap<String, Value<Unresolved>> = form
            .fields
            .iter()
            .filter_map(|(name, v)| Some((name.clone(), value_of(v)?)))
            .collect();
        key_row(
            &fields,
            RowId::read(form.id.clone()),
            RowPlace::read(form.file.clone(), form.line),
        )
    }
}

/// A TOML value as a row's field holds it: a text, an integer, a boolean or
/// a list of them; nothing for any other.
pub(super) fn value_of(v: &toml::Value) -> Option<Value<Unresolved>> {
    match v {
        toml::Value::String(s) => Some(Value::String(s.clone())),
        toml::Value::Integer(n) => Some(Value::Integer(*n)),
        toml::Value::Boolean(b) => Some(Value::Boolean(*b)),
        toml::Value::Array(items) => Some(Value::List(items.iter().filter_map(value_of).collect())),
        _ => None,
    }
}

/// The value fields a `surface_key` row may hold one of.
const KEY_FIELDS: [&str; 7] = ["text", "number", "flag", "items", "absent", "produced", "secret"];

/// The value fields a `surface_value` row holds exactly one of.
const VALUE_FIELDS: [&str; 5] = ["text", "number", "flag", "items", "absent"];

/// A row as a refusal names it: its kind, its id and its place.
struct Named<'a> {
    kind:  &'a str,
    id:    &'a RowId,
    place: &'a RowPlace,
}

impl Named<'_> {
    fn refuse(&self, what: &str) -> Refusal {
        Refusal::new(format!(
            "the {} `{}` at {} {what}",
            self.kind, self.id, self.place
        ))
    }
}

/// The `surface_key` row `row`, read with `id` at `place`, or each refusal of
/// it.
pub(crate) fn key_row<R: Fields + ?Sized>(
    row: &R,
    id: RowId,
    place: RowPlace,
) -> Result<KeyRow, Vec<Refusal>> {
    let named = Named {
        kind:  "surface_key",
        id:    &id,
        place: &place,
    };
    let mut refused = Vec::new();
    let value = one_value(row, &KEY_FIELDS, &named).map_err(|r| refused.push(r));
    let form = text(row, "form").and_then(|w| Form::named(&w));
    let Some(form) = form else {
        refused.push(named.refuse("names no `form` of `setting`, `variable` and `account`"));
        return Err(refused);
    };
    let key = list(row, "key").unwrap_or_default();
    if key.is_empty() {
        refused.push(named.refuse("names no level in `key`, and a key names one at least"));
    } else if form == Form::Variable && key.len() > 1 {
        refused.push(named.refuse(
            "is a variable and names more than one level in `key`, and a variable is named by \
             its one name",
        ));
    }
    let by_hand = words(row, "by_hand", ByHand::named, &named, &mut refused);
    let seen_read = words(row, "seen_read", KeyPlace::named, &named, &mut refused);
    let places = places_of(form, &by_hand);
    let miss = match text(row, "miss").as_deref() {
        None => None,
        Some("report") => Some(Miss::Report),
        Some("stop") => {
            if let Some(first) = by_hand.first() {
                Some(Miss::Stop(*first))
            } else {
                refused.push(named.refuse(
                    "has the `miss` `stop` and nothing in `by_hand`, and a stop names the \
                     place a person sets the key in",
                ));
                None
            }
        },
        Some(_) => {
            refused.push(named.refuse("names no `miss` of `stop` and `report`"));
            None
        },
    };
    for seen in &seen_read {
        if !places.contains(seen) {
            refused.push(named.refuse(&format!(
                "names `{}` in `seen_read`, a place the key does not lie in",
                seen.as_str()
            )));
        }
    }
    if let Ok(Some(v)) = &value {
        if form == Form::Variable && matches!(v, SurfaceValue::Flag(_)) {
            refused.push(
                named.refuse(
                    "is a variable and holds `flag`, and a variable takes `text` or `number`",
                ),
            );
        }
        if matches!(v, SurfaceValue::Secret) {
            if let Some(KeyPlace::Reachable(r)) = places.first() {
                refused.push(named.refuse(&format!(
                    "is a `secret` and lies in `{}`, a place the generator reaches, and every \
                     place of a secret is in `by_hand`",
                    r.as_str()
                )));
            }
        }
    }
    let Ok(value) = value else {
        return Err(refused);
    };
    if !refused.is_empty() {
        return Err(refused);
    }
    Ok(KeyRow {
        key: KeyLevels::read(key),
        id,
        place,
        form,
        value,
        by_hand,
        seen_read,
        miss,
        own: flag(row, "own"),
    })
}

/// The `surface_value` row `row`, read with `id` at `place`, or its refusal.
pub(crate) fn value_row(row: &RowRef<'_>, id: RowId, place: RowPlace) -> Result<ValueRow, Refusal> {
    let named = Named {
        kind:  "surface_value",
        id:    &id,
        place: &place,
    };
    let value = one_value(row, &VALUE_FIELDS, &named)?.ok_or_else(|| {
        named.refuse("holds no value field, and a surface value holds exactly one")
    })?;
    Ok(ValueRow {
        key: RowId::read(text(row, "key").unwrap_or_default()),
        id,
        place,
        value,
    })
}

/// The refusal of the value row `value`, read at the key row `key`, where the
/// checks of the key row refuse its value there.
pub(crate) fn value_at(value: &ValueRow, key: &KeyRow) -> Option<Refusal> {
    let at_variable = key.form() == Form::Variable;
    (at_variable && matches!(value.value(), SurfaceValue::Flag(_))).then(|| {
        Named {
            kind:  "surface_value",
            id:    value.id(),
            place: value.place(),
        }
        .refuse(&format!(
            "holds `flag` at the variable `{}`, and a variable takes `text` or `number`",
            key.id()
        ))
    })
}

/// The places a key lies in: its places in `by_hand` where it names any, else
/// those the generator reaches for its form, and for an account setting,
/// which the generator reaches nowhere, the account, a person's place.
pub(crate) fn places_of(form: Form, by_hand: &[ByHand]) -> Vec<KeyPlace> {
    if by_hand.is_empty() && form == Form::Account {
        vec![KeyPlace::ByHand(ByHand::Account)]
    } else if by_hand.is_empty() {
        form.reached()
            .iter()
            .copied()
            .map(KeyPlace::Reachable)
            .collect()
    } else {
        by_hand.iter().copied().map(KeyPlace::ByHand).collect()
    }
}

/// The value of the one value field of `fields` the row holds, none where it
/// holds none, or the refusal of two, of a secret with another, or of
/// `item_field` with no `items`. A boolean marker counts where it is true.
fn one_value<R: Fields + ?Sized>(
    row: &R,
    fields: &[&'static str],
    named: &Named<'_>,
) -> Result<Option<SurfaceValue>, Refusal> {
    let mut held: Vec<(&'static str, SurfaceValue)> = Vec::new();
    for &field in fields {
        let Some(v) = row.field(field) else {
            continue;
        };
        let value = match field {
            "text" => v.as_str().map(|s| SurfaceValue::Text(s.to_string())),
            "number" => v.as_integer().map(SurfaceValue::Number),
            "flag" => v.as_bool().map(SurfaceValue::Flag),
            "items" => {
                Some(SurfaceValue::Items {
                    items:      strings(v),
                    item_field: text(row, "item_field"),
                })
            },
            "absent" => v.as_bool().filter(|b| *b).map(|_| SurfaceValue::Absent),
            "produced" => v.as_bool().filter(|b| *b).map(|_| SurfaceValue::Produced),
            _ => v.as_bool().filter(|b| *b).map(|_| SurfaceValue::Secret),
        };
        if let Some(value) = value {
            held.push((field, value));
        }
    }
    let names = |held: &[(&str, SurfaceValue)]| -> String {
        held.iter()
            .map(|(f, _)| format!("`{f}`"))
            .collect::<Vec<_>>()
            .join(" and ")
    };
    if held.iter().any(|(f, _)| *f == "secret") && held.len() > 1 {
        let others: Vec<_> = held
            .iter()
            .filter(|(f, _)| *f != "secret")
            .cloned()
            .collect();
        return Err(named.refuse(&format!(
            "is a `secret` and holds {}, and a secret holds no other value field",
            names(&others)
        )));
    }
    if held.len() > 1 {
        return Err(named.refuse(&format!(
            "holds the value fields {}, and holds one at most",
            names(&held)
        )));
    }
    let items = held.iter().any(|(f, _)| *f == "items");
    if !items && row.field("item_field").is_some() {
        return Err(named.refuse("holds `item_field` with no `items`, which it wraps"));
    }
    Ok(held.pop().map(|(_, v)| v))
}

/// The words of the list field `field`, each read by `read`, a word naming
/// nothing refused naming the field.
fn words<T, R: Fields + ?Sized>(
    row: &R,
    field: &str,
    read: impl Fn(&str) -> Option<T>,
    named: &Named<'_>,
    refused: &mut Vec<Refusal>,
) -> Vec<T> {
    let mut out = Vec::new();
    for word in list(row, field).unwrap_or_default() {
        match read(&word) {
            Some(t) => out.push(t),
            None => {
                refused
                    .push(named.refuse(&format!("names a place in `{field}` of none of the five")))
            },
        }
    }
    out
}

/// A boolean field, false where the row has none.
fn flag<R: Fields + ?Sized>(row: &R, field: &str) -> bool {
    row.field(field)
        .and_then(Value::<Unresolved>::as_bool)
        .unwrap_or(false)
}

/// The texts of a list value.
fn strings(v: &Value<Unresolved>) -> Vec<String> {
    v.as_list()
        .unwrap_or_default()
        .iter()
        .filter_map(Value::<Unresolved>::as_str)
        .map(str::to_string)
        .collect()
}
