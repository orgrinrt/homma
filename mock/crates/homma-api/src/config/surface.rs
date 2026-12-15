//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `[surface]`: what a workspace adds to the guard, its guarded lists and the
//! words of the blessing.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};

/// `[surface]`. A key it does not know is refused; no key says where rows lie,
/// since they lie in the registry's place.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurfaceConfig {
    /// Entries added to homma's guarded list, each the levels a guarded key
    /// starts with, or a variable's one name. An entry is never taken away.
    #[serde(default)]
    pub guarded:  Vec<AddedEntry>,
    /// The guarded lists by name, each a file of the content repository
    /// holding a JSON object of guarded keys and their items.
    #[serde(default)]
    pub lists:    BTreeMap<String, String>,
    /// The words a commit message changing what a seat is allowed ends on.
    #[serde(default)]
    pub blessing: Option<String>,
}

/// One entry `[surface] guarded` adds: the levels a guarded key starts with,
/// or a variable's one name. Made only by the read of `[surface]`, which
/// refuses an entry with no level; it has no `Default` and no `From`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct AddedEntry(Vec<String>);

impl AddedEntry {
    /// The levels, outermost first.
    pub fn levels(&self) -> &[String] {
        &self.0
    }
}

impl<'de> Deserialize<'de> for AddedEntry {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let levels = Vec::<String>::deserialize(d)?;
        if levels.is_empty() {
            return Err(serde::de::Error::custom(
                "a `[surface] guarded` entry has no level, and would guard every key",
            ));
        }
        Ok(Self(levels))
    }
}
