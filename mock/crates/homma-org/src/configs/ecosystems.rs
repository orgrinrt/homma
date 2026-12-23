//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The ecosystems a workspace declares, and which of them a repository is in.
//!
//! Every one is a row of [`ECOSYSTEMS_FILE`], beside the directories that name
//! them, and this crate knows none of its own. A row makes up to three claims
//! about a repository, `within`, `has` and `holds`, and a repository is in the
//! ecosystem where all of them hold.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Deserialize;

use super::tags::Severity;

/// The file of the rows, in [`super::CONFIGS_DIR`].
pub const ECOSYSTEMS_FILE: &str = "ecosystems.toml";

/// One row: what is to hold of a repository in the ecosystem.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    /// The ecosystem this one is a narrower part of.
    within: Option<String>,
    /// One of these files is there.
    has:    Option<Vec<String>>,
    /// One of some toml files holds a value.
    holds:  Option<Holds>,
}

/// A value looked for in toml files.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Holds {
    #[serde(rename = "in")]
    files:  Vec<String>,
    /// Keys joined with dots. An array on the way is walked.
    at:     String,
    #[serde(default)]
    is:     Vec<String>,
    #[serde(default)]
    starts: Vec<String>,
}

/// Every ecosystem a workspace declares.
///
/// Made only by [`Ecosystems::parse`], so every `within` in it names a row and
/// none leads back to its own. A walk up them ends.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ecosystems(BTreeMap<String, Row>);

/// Why the rows were refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowsError {
    /// The file is not toml, or holds a value that no row takes and that the
    /// reader told by its line alone.
    Unread(String),
    /// A row has a key or a value rows do not have, or lacks one they need: the
    /// row, and what the reader said of it.
    Misread(String, String),
    /// A row's name is one no tag directory could spell.
    Unspellable(String),
    /// A row is `within` a name that has no row.
    WithinNothing(String, String),
    /// A row's `within` leads back to it: a row the circle passes.
    WithinItself(String),
    /// A row's claim has nothing to look for: the row, and the key that is
    /// empty or holds a blank.
    Empty(String, &'static str),
}

impl std::fmt::Display for RowsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unread(e) => write!(f, "{}", e.trim_end()),
            Self::Misread(row, e) => write!(f, "`{row}`: {}", e.trim_end()),
            Self::Unspellable(row) => {
                write!(
                    f,
                    "no directory could name `{row}`: a name is not empty, carries no `+` and \
                     does not end as a severity does"
                )
            },
            Self::WithinNothing(row, wider) => {
                write!(f, "`{row}` is within `{wider}`, which has no row")
            },
            Self::WithinItself(row) => write!(f, "`{row}` is within itself"),
            Self::Empty(row, key) => write!(f, "`{row}` has nothing to look for in `{key}`"),
        }
    }
}

impl std::error::Error for RowsError {}

impl RowsError {
    /// Why the text could not be read as rows, by the row at fault where one is:
    /// the reader of the whole says a line and not the row it is in.
    fn of(text: &str, whole: &toml::de::Error) -> Self {
        toml::from_str::<BTreeMap<String, toml::Value>>(text)
            .into_iter()
            .flatten()
            .find_map(|(name, row)| {
                let e = Row::deserialize(row).err()?;
                Some(Self::Misread(name, e.to_string()))
            })
            .unwrap_or_else(|| Self::Unread(whole.to_string()))
    }
}

impl Ecosystems {
    /// Read the rows, refusing any that could not mean what it says.
    pub fn parse(text: &str) -> Result<Self, RowsError> {
        let rows: BTreeMap<String, Row> =
            toml::from_str(text).map_err(|e| RowsError::of(text, &e))?;
        for (name, row) in &rows {
            if name.is_empty() || name.contains('+') || Severity::ends(name) {
                return Err(RowsError::Unspellable(name.clone()));
            }
            if let Some(key) = row.empty() {
                return Err(RowsError::Empty(name.clone(), key));
            }
            let mut passed = BTreeSet::from([name]);
            let (mut from, mut at) = (name, row.within.as_ref());
            while let Some(wider) = at {
                let Some(next) = rows.get(wider) else {
                    return Err(RowsError::WithinNothing(from.clone(), wider.clone()));
                };
                if !passed.insert(wider) {
                    return Err(RowsError::WithinItself(wider.clone()));
                }
                (from, at) = (wider, next.within.as_ref());
            }
        }
        Ok(Self(rows))
    }

    /// Whether a row carries the name.
    pub fn has_row(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }

    /// The ecosystems this one is a narrower part of, the nearest first.
    pub fn wider<'e>(&'e self, name: &str) -> impl Iterator<Item = &'e str> {
        std::iter::successors(self.within(name), |at| self.within(at))
    }

    fn within(&self, name: &str) -> Option<&str> {
        self.0.get(name)?.within.as_deref()
    }

    /// Whether the one is a narrower part of the other, at any depth.
    pub fn is_part_of(&self, narrow: &str, wide: &str) -> bool {
        self.wider(narrow).any(|w| w == wide)
    }

    /// Every ecosystem the repository at `dir` is in, read off the disk now.
    pub fn of(&self, dir: &Path) -> BTreeSet<&str> {
        let own: BTreeSet<&str> = self
            .0
            .iter()
            .filter(|(_, row)| row.claims(dir))
            .map(|(name, _)| name.as_str())
            .collect();
        own.iter()
            .copied()
            .filter(|name| self.wider(name).all(|w| own.contains(w)))
            .collect()
    }
}

impl Row {
    /// The key of the first claim with nothing to look for, an empty list or a
    /// blank in one: every value starts with an empty text, and no file is named
    /// by one or by spaces.
    fn empty(&self) -> Option<&'static str> {
        let blank = |texts: &[String]| texts.iter().any(|t| t.trim().is_empty());
        if self.has.as_ref().is_some_and(|h| h.is_empty() || blank(h)) {
            return Some("has");
        }
        let holds = self.holds.as_ref()?;
        if holds.files.is_empty() || blank(&holds.files) {
            return Some("holds.in");
        }
        if holds.at.split('.').any(|key| key.trim().is_empty()) {
            return Some("holds.at");
        }
        if blank(&holds.starts) {
            return Some("holds.starts");
        }
        (blank(&holds.is) || (holds.is.is_empty() && holds.starts.is_empty())).then_some("holds.is")
    }

    /// Whether the row's own claims hold at `dir`, its `within` aside.
    fn claims(&self, dir: &Path) -> bool {
        self.has
            .as_ref()
            .is_none_or(|files| files.iter().any(|f| dir.join(f).is_file()))
            && self.holds.as_ref().is_none_or(|h| h.found(dir))
    }
}

impl Holds {
    /// Whether one of the files holds a value looked for. A file that is not
    /// there or does not parse holds nothing.
    fn found(&self, dir: &Path) -> bool {
        let keys: Vec<&str> = self.at.split('.').collect();
        self.files
            .iter()
            .filter_map(|f| std::fs::read_to_string(dir.join(f)).ok())
            .filter_map(|text| toml::from_str::<toml::Value>(&text).ok())
            .any(|file| self.found_in(&file, &keys))
    }

    fn found_in(&self, value: &toml::Value, keys: &[&str]) -> bool {
        match (value, keys) {
            (toml::Value::Array(items), _) => items.iter().any(|v| self.found_in(v, keys)),
            (toml::Value::String(have), []) => {
                self.is.contains(have) || self.starts.iter().any(|want| have.starts_with(want))
            },
            (toml::Value::Table(table), [key, rest @ ..]) => {
                table.get(*key).is_some_and(|v| self.found_in(v, rest))
            },
            _ => false,
        }
    }
}

#[cfg(test)]
pub(super) mod tests;
