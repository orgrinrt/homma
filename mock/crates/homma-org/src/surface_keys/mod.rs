//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The surface of a seat: the rows of `surface_key`, the names a printed line
//! is built from, the printer's line type, and a key the guard passed.

mod guard;
mod names;
mod shown;

pub use guard::{GuardEntry, Guarded};
pub use names::{KeyLevels, RowId, RowPlace};
pub use shown::{Shown, Word};

/// A `surface_key` row as the read gives it: its id, its key's levels and
/// where the registry read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyRow {
    id:    RowId,
    key:   KeyLevels,
    place: RowPlace,
}

impl KeyRow {
    /// The row read from the registry's fields.
    pub(crate) const fn read(id: RowId, key: KeyLevels, place: RowPlace) -> Self {
        Self {
            id,
            key,
            place,
        }
    }

    /// The row's id.
    pub const fn id(&self) -> &RowId {
        &self.id
    }

    /// The key's levels.
    pub const fn key(&self) -> &KeyLevels {
        &self.key
    }

    /// Where the registry read the row.
    pub const fn place(&self) -> &RowPlace {
        &self.place
    }
}

/// A key the guard passed, which is the only key the place writer takes. Its
/// field is private and only the guard makes one; it has no `Default`, no
/// `Deserialize` and no `From` of a text.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Writable {
    levels: KeyLevels,
}

impl Writable {
    /// The key's levels.
    pub const fn levels(&self) -> &KeyLevels {
        &self.levels
    }
}
