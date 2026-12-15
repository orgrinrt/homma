//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The vendor's published list of settings keys and variables: a file of the
//! content repository holding one key a line in the vendor's spelling, its
//! levels joined by a dot. Its read is one of the reads that build a key's
//! levels, and it reads a file under a contained root and never a text.
//!
//! The file's first line names the host version the list was taken at, `#`
//! and the version; every later line is a key.

use homma_api::ContainedPath;

use super::KeyLevels;

/// Why the vendor's list was not read: the file does not read, or its first
/// line names no host version. Each says its file by path and never by a
/// line of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VendorUnread {
    /// The file does not read.
    File(String),
    /// The file's first line is no `#` and a version.
    NoVersion(String),
}

impl VendorUnread {
    /// The refusal's line.
    pub fn line(&self) -> &str {
        match self {
            Self::File(line) | Self::NoVersion(line) => line,
        }
    }

    /// Whether the file read and its first line names no version.
    pub const fn lacks_version(&self) -> bool {
        matches!(self, Self::NoVersion(_))
    }
}

/// The keys of the vendor's list, each by its levels, in the order the file
/// holds them, and the host version it was taken at. It has no `Default`, no
/// `Deserialize` and no `From` of a text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VendorList {
    host_version: String,
    keys:         Vec<KeyLevels>,
}

impl VendorList {
    /// The list the file `file` holds: its first line `#` and the host
    /// version it was taken at, each later line not blank a key, split at each
    /// dot into its levels; or its refusal by path, never by a line.
    pub fn read(file: &ContainedPath) -> Result<Self, VendorUnread> {
        let text = std::fs::read_to_string(file.as_path())
            .map_err(|e| VendorUnread::File(format!("{file} does not read: {}", e.kind())))?;
        let mut lines = text.lines();
        let host_version = lines
            .next()
            .and_then(|first| first.strip_prefix('#'))
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .ok_or_else(|| {
                VendorUnread::NoVersion(format!(
                    "{file} names no host version on its first line, `#` and the version"
                ))
            })?
            .to_string();
        let keys = lines
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(|l| KeyLevels::read(l.split('.').map(str::to_string).collect()))
            .collect();
        Ok(Self {
            host_version,
            keys,
        })
    }

    /// The host version the list names it was taken at, as its first line
    /// spells it.
    pub fn host_version(&self) -> &str {
        &self.host_version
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
