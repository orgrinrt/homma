//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The vendor's published list of settings keys and variables: a file of the
//! content repository holding one key a line in the vendor's spelling, its
//! levels joined by a dot. Its read is one of the reads that build a key's
//! levels, and it reads a file under a contained root and never a text.

use homma_api::ContainedPath;

use super::KeyLevels;

/// The keys of the vendor's list, each by its levels, in the order the file
/// holds them. It has no `Default`, no `Deserialize` and no `From` of a text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VendorList {
    keys: Vec<KeyLevels>,
}

impl VendorList {
    /// The list the file `file` holds, each line not blank a key, split at
    /// each dot into its levels; or its refusal by path, never by a line.
    pub fn read(file: &ContainedPath) -> Result<Self, String> {
        let text = std::fs::read_to_string(file.as_path())
            .map_err(|e| format!("{file} does not read: {}", e.kind()))?;
        let keys = text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(|l| KeyLevels::read(l.split('.').map(str::to_string).collect()))
            .collect();
        Ok(Self {
            keys,
        })
    }

    /// The keys, each by its levels.
    pub fn keys(&self) -> &[KeyLevels] {
        &self.keys
    }

    /// Whether the list holds `levels`, matched by their spelling joined by a
    /// dot, so a level holding a dot matches the two the list's line gives.
    pub fn holds(&self, levels: &KeyLevels) -> bool {
        let joined = levels.as_slice().join(".");
        self.keys.iter().any(|k| k.as_slice().join(".") == joined)
    }
}
