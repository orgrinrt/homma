//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The one value type a surface key row's value and a surface value row's are
//! read into. The field the value was written in is its type, so nothing past
//! the read meets two fields or `item_field` alone. It implements no `Display`,
//! and its `Debug` prints the word of the field in place of a text.

use std::fmt;

use serde::{Deserialize, Serialize};

/// A surface value, as read from the one value field of a row. It serialises
/// under the word of its field, for the binding record that carries the
/// composed seat whole.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SurfaceValue {
    /// `text`.
    Text(String),
    /// `number`, an integer.
    Number(i64),
    /// `flag`, a boolean.
    Flag(bool),
    /// `items`, each wrapped in an object of the one field `item_field`
    /// names where it names one.
    Items {
        /// The items.
        items:      Vec<String>,
        /// The field each item is wrapped in.
        item_field: Option<String>,
    },
    /// `absent`: the key is taken out of every place the generator writes.
    Absent,
    /// `produced`: handed in by the program that works it out.
    Produced,
    /// `secret`: a credential or a key, whose value is never held.
    Secret,
}

impl SurfaceValue {
    /// The word of the field the value is in.
    pub const fn field(&self) -> &'static str {
        match self {
            Self::Text(_) => "text",
            Self::Number(_) => "number",
            Self::Flag(_) => "flag",
            Self::Items {
                ..
            } => "items",
            Self::Absent => "absent",
            Self::Produced => "produced",
            Self::Secret => "secret",
        }
    }
}

/// One item of a guarded list: the guarded key it is given at, by its
/// levels, and the item, a permission line among them.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ListItem {
    /// The guarded key's levels.
    pub key:  Vec<String>,
    /// The item.
    pub item: String,
}

impl fmt::Debug for SurfaceValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(n) => f.debug_tuple("Number").field(n).finish(),
            Self::Flag(b) => f.debug_tuple("Flag").field(b).finish(),
            Self::Items {
                items,
                ..
            } => write!(f, "items({})", items.len()),
            other => f.write_str(other.field()),
        }
    }
}
