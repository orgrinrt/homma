//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The names a printed line may carry: a key's levels, a row's place and a
//! row's id. Only the read of a row makes a row's place and id; a key's levels
//! are made by every read of a key here, of a row's `key`, of a guarded entry,
//! of a key of the vendor's list and of the write record, and by nothing else.
//! Each read takes a file under a contained root, so no text reaches a line
//! through them. None has a `Default`, a `Deserialize` or a `From` of a text.

use std::fmt;

/// A key's levels, one item a level of the path the host spells, or a
/// variable's one name. Made only by the reads of a key.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
pub struct KeyLevels(Vec<String>);

impl KeyLevels {
    /// The levels of a key, as one of the reads of a key read them.
    pub(crate) const fn read(levels: Vec<String>) -> Self {
        Self(levels)
    }

    /// The levels, outermost first.
    pub fn as_slice(&self) -> &[String] {
        &self.0
    }

    /// Whether the first levels of these equal every level of `prefix`.
    pub fn starts_with(&self, prefix: &Self) -> bool {
        self.0.starts_with(&prefix.0)
    }
}

impl fmt::Display for KeyLevels {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0.join("."))
    }
}

/// Where the registry read a row: its file under the content repository and
/// its line. Made only by the read of a row.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
pub struct RowPlace {
    file: String,
    line: u32,
}

impl RowPlace {
    /// The place the registry gave a row.
    pub(crate) const fn read(file: String, line: u32) -> Self {
        Self {
            file,
            line,
        }
    }

    /// The file, under the content repository.
    pub fn file(&self) -> &str {
        &self.file
    }

    /// The line.
    pub const fn line(&self) -> u32 {
        self.line
    }
}

impl fmt::Display for RowPlace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.file, self.line)
    }
}

/// A row's id: a seat's, a class's, a role's, a list's. Made only by the read
/// of a row.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
pub struct RowId(String);

impl RowId {
    /// The id a row was read with.
    pub(crate) const fn read(id: String) -> Self {
        Self(id)
    }

    /// The id.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RowId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
