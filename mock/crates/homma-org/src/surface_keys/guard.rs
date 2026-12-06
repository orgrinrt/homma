//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The guard: a row whose key lies under a guarded entry is refused, and a
//! row it passes becomes the only key the place writer takes.

use super::{KeyRow, Writable};

/// One guarded entry: the levels a guarded key starts with, compared exactly,
/// as the host's keys are.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GuardEntry(Vec<String>);

impl GuardEntry {
    /// The entry of these levels.
    pub const fn new(levels: Vec<String>) -> Self {
        Self(levels)
    }

    /// The levels, outermost first.
    pub fn as_slice(&self) -> &[String] {
        &self.0
    }
}

/// The guarded entries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guarded {
    entries: Vec<GuardEntry>,
}

impl Guarded {
    /// The guard over `entries`.
    pub const fn of(entries: Vec<GuardEntry>) -> Self {
        Self {
            entries,
        }
    }

    /// The entries, in the order given.
    pub fn entries(&self) -> &[GuardEntry] {
        &self.entries
    }

    /// The row's key as a key the writer takes, or the entry it lies under.
    pub fn pass(&self, row: &KeyRow) -> Result<Writable, &GuardEntry> {
        let levels = row.key().as_slice();
        match self
            .entries
            .iter()
            .find(|e| levels.starts_with(e.as_slice()))
        {
            Some(entry) => Err(entry),
            None => {
                Ok(Writable {
                    levels: row.key().clone(),
                })
            },
        }
    }
}
