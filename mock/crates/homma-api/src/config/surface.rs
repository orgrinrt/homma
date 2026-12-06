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
    #[serde(default, deserialize_with = "entries")]
    pub guarded:  Vec<Vec<String>>,
    /// The guarded lists by name, each a file of the content repository
    /// holding a JSON object of guarded keys and their items.
    #[serde(default)]
    pub lists:    BTreeMap<String, String>,
    /// The words a commit message changing what a seat is allowed ends on.
    #[serde(default)]
    pub blessing: Option<String>,
}

fn entries<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Vec<String>>, D::Error> {
    let entries = Vec::<Vec<String>>::deserialize(d)?;
    if entries.iter().any(Vec::is_empty) {
        return Err(serde::de::Error::custom(
            "a `[surface] guarded` entry has no level, and would guard every key",
        ));
    }
    Ok(entries)
}
