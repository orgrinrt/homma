//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The guarded lists `[surface] lists` names, each a JSON object of guarded
//! keys and their items, read into the items of the set family of the
//! guarded lists.
//!
//! A guarded key's items are spelled one of three ways, as the host's own
//! files spell them: an array of text, every item given; an object of `allow`
//! and `deny`, each an array of text; or an object of each item and a flag,
//! `true` given and `false` denied. Any other object is the levels above a
//! key. A refusal names the file and the key's levels, never an item.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Guarded, ListItem};

/// How a guarded key's items are spelled in a settings file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ListShape {
    /// An array of text: every item given, none denied.
    Items,
    /// An object of `allow` and `deny`, each an array of text.
    Sides,
    /// An object of each item and a flag, `true` given and `false` denied.
    Switches,
}

/// One guarded list, read: each guarded key with how it is spelled, and the
/// items the list allows and denies.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GuardedList {
    shapes: BTreeMap<Vec<String>, ListShape>,
    allow:  Vec<ListItem>,
    deny:   Vec<ListItem>,
}

impl GuardedList {
    /// The list in `text`, the file `file`, read under `guarded`, or its
    /// refusal: by the file's line and column where it does not parse, and by
    /// the key's levels where a key's items are spelled no way a list spells
    /// them or a key lies under no guarded entry.
    pub fn read(file: &str, text: &str, guarded: &Guarded) -> Result<Self, String> {
        let value: Value = serde_json::from_str(text).map_err(|e| {
            format!(
                "{file}:{}:{} does not parse as JSON, so the guarded list is not read",
                e.line(),
                e.column()
            )
        })?;
        let Value::Object(top) = value else {
            return Err(format!(
                "{file} holds no JSON object, and a guarded list is one"
            ));
        };
        let mut list = Self::default();
        for (k, v) in &top {
            list.walk(&mut vec![k.clone()], v).map_err(|levels| {
                format!(
                    "{file} spells the items of `{}` no way a guarded list spells them: an \
                         array of text, an object of `allow` and `deny`, or an object of flags",
                    levels.join(".")
                )
            })?;
        }
        if let Some(key) = list.shapes.keys().find(|k| !guarded.covers_setting(k)) {
            return Err(format!(
                "{file} names `{}`, which lies under no guarded entry, and a guarded list holds \
                 guarded keys only",
                key.join(".")
            ));
        }
        Ok(list)
    }

    /// Read `v` at the levels `at`, or the levels where it fails.
    fn walk(&mut self, at: &mut Vec<String>, v: &Value) -> Result<(), Vec<String>> {
        let texts = |v: &Value| -> Option<Vec<String>> {
            v.as_array()?
                .iter()
                .map(|i| i.as_str().map(str::to_string))
                .collect()
        };
        match v {
            Value::Array(_) => {
                let items = texts(v).ok_or_else(|| at.clone())?;
                self.add(at, ListShape::Items, items, Vec::new());
                Ok(())
            },
            Value::Object(m) if m.is_empty() => Err(at.clone()),
            Value::Object(m) if m.values().all(Value::is_boolean) => {
                let (on, off): (Vec<String>, Vec<String>) = m
                    .iter()
                    .map(|(i, f)| (i.clone(), f.as_bool() == Some(true)))
                    .fold((Vec::new(), Vec::new()), |(mut on, mut off), (i, f)| {
                        if f {
                            on.push(i)
                        } else {
                            off.push(i)
                        }
                        (on, off)
                    });
                self.add(at, ListShape::Switches, on, off);
                Ok(())
            },
            Value::Object(m) if m.keys().all(|k| k == "allow" || k == "deny") => {
                let side = |s: &str| {
                    m.get(s)
                        .map_or(Some(Vec::new()), texts)
                        .ok_or_else(|| at.clone())
                };
                let (allow, deny) = (side("allow")?, side("deny")?);
                self.add(at, ListShape::Sides, allow, deny);
                Ok(())
            },
            Value::Object(m) => {
                for (k, v) in m {
                    at.push(k.clone());
                    self.walk(at, v)?;
                    at.pop();
                }
                Ok(())
            },
            _ => Err(at.clone()),
        }
    }

    fn add(&mut self, key: &[String], shape: ListShape, allow: Vec<String>, deny: Vec<String>) {
        self.shapes.insert(key.to_vec(), shape);
        let item = |item| {
            ListItem {
                key: key.to_vec(),
                item,
            }
        };
        self.allow.extend(allow.into_iter().map(&item));
        self.deny.extend(deny.into_iter().map(&item));
    }

    /// Each guarded key the list gives, with how it is spelled.
    pub const fn shapes(&self) -> &BTreeMap<Vec<String>, ListShape> {
        &self.shapes
    }

    /// The items the list allows.
    pub fn allow(&self) -> &[ListItem] {
        &self.allow
    }

    /// The items the list denies.
    pub fn deny(&self) -> &[ListItem] {
        &self.deny
    }
}
