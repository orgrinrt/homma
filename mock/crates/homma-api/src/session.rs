//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Who a session is, as far as the rules it loads are concerned.
//!
//! A rule card binds a session by its **role** and by its **place**. The role is
//! the session's own, the id of a role row of the content repository, and is
//! not the standing a person has in the organisation, which [`crate::Role`]
//! names. Whether a row answers a [`RoleName`] is asked where the rows are
//! read, which is not here.
//!
//! This module reads nothing from the machine: it takes the value of the cloud
//! variable as an argument, so the rule for what it means is testable without
//! an environment, and the caller owns the read.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::frontmatter::{Block, FrontmatterError};

/// The id of a role row: a name of the reference standard, a lowercase letter
/// and then lowercase letters, digits and `_`.
///
/// Refused when it is read: an empty one, one carrying a path separator, one
/// opening on a digit, and any other character the standard does not take.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct RoleName(String);

impl RoleName {
    /// The name `text` is, or why it is none.
    pub fn new(text: &str) -> Result<Self, NotARoleName> {
        let refuse = |why: &'static str| {
            Err(NotARoleName {
                got: text.to_string(),
                why,
            })
        };
        let Some(first) = text.chars().next() else {
            return refuse("is empty");
        };
        if text.contains(['/', '\\']) {
            return refuse("carries a path separator");
        }
        if first.is_ascii_digit() {
            return refuse("opens on a digit");
        }
        if !first.is_ascii_lowercase()
            || !text
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        {
            return refuse("is not a lowercase letter and then lowercase letters, digits and `_`");
        }
        Ok(Self(text.to_string()))
    }

    /// The name as written.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RoleName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for RoleName {
    type Err = NotARoleName;

    fn from_str(s: &str) -> Result<Self, NotARoleName> {
        Self::new(s)
    }
}

impl TryFrom<String> for RoleName {
    type Error = NotARoleName;

    fn try_from(s: String) -> Result<Self, NotARoleName> {
        Self::new(&s)
    }
}

impl From<RoleName> for String {
    fn from(r: RoleName) -> String {
        r.0
    }
}

/// A text that is no role name, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotARoleName {
    got: String,
    why: &'static str,
}

impl fmt::Display for NotARoleName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.got.is_empty() {
            return write!(f, "a role name {}", self.why);
        }
        write!(f, "`{}` is no role name: it {}", self.got, self.why)
    }
}

impl std::error::Error for NotARoleName {}

/// The session a set of cards is chosen for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    /// The role its start bound, absent for a session no start bound, which
    /// takes every role.
    pub role:  Option<RoleName>,
    /// Where it runs.
    pub place: Place,
}

/// What an item of any corpus declares of whom it is for: the roles it binds
/// and the one place it binds.
///
/// A rule's meta, a skill's and a mode's each carry the two keys `roles` and
/// `where`, read by [`read_audience`], and the one function that admits an item
/// for a session asks this and nothing else of the item.
pub trait Audience {
    /// The roles the item is for, empty for an item that is for every role.
    fn roles(&self) -> &[RoleName];

    /// The one place the item is for, `None` for an item that is for both.
    fn place(&self) -> Option<Place>;
}

/// The audience a frontmatter block declares: its `roles` and its `where`.
///
/// One reader for every corpus, so a role word or a place word is refused the
/// same way wherever it is written.
pub(crate) fn read_audience(
    block: &Block,
) -> Result<(Vec<RoleName>, Option<Place>), FrontmatterError> {
    let roles = block
        .list("roles")?
        .iter()
        .map(|word| {
            RoleName::new(word).map_err(|e| {
                FrontmatterError::BadValue {
                    key:    "roles".into(),
                    reason: e.to_string(),
                }
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let place = block
        .optional("where")
        .map(|word| {
            word.parse::<Place>().map_err(|e| {
                FrontmatterError::BadValue {
                    key:    "where".into(),
                    reason: e.to_string(),
                }
            })
        })
        .transpose()?;
    Ok((roles, place))
}

impl Session {
    /// A session of no role: every card whose place fits it.
    pub const fn every(place: Place) -> Self {
        Self {
            role: None,
            place,
        }
    }
}

/// Where a session runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    /// A cloud container, with the cloud variable set to `1`.
    Cloud,
    /// Anywhere else.
    Local,
}

impl Place {
    /// Every place, in the order reports list them.
    pub const ALL: [Self; 2] = [Self::Cloud, Self::Local];

    /// The word a rule's `where` key spells it with.
    pub const fn word(self) -> &'static str {
        match self {
            Self::Cloud => "cloud",
            Self::Local => "local",
        }
    }

    /// The place a value of the cloud variable says.
    ///
    /// **Exactly `1` is a cloud container.** The workspace's bootstrap reads it
    /// the same way, and `0` is written on purpose to say it is not one, so
    /// "set" would call that session a cloud one.
    pub const fn from_cloud_var(value: Option<&str>) -> Self {
        // Bytes rather than a string pattern: `str` equality is not yet const.
        match value {
            Some(v) if v.len() == 1 && v.as_bytes()[0] == b'1' => Self::Cloud,
            _ => Self::Local,
        }
    }
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

impl FromStr for Place {
    type Err = UnknownWord;

    fn from_str(s: &str) -> Result<Self, UnknownWord> {
        Self::ALL
            .into_iter()
            .find(|p| p.word() == s)
            .ok_or_else(|| UnknownWord::new("a place", s, &Self::ALL.map(Self::word)))
    }
}

/// A word that is not one of the closed set it was read as.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownWord {
    what:  &'static str,
    got:   String,
    known: String,
}

impl UnknownWord {
    fn new(what: &'static str, got: &str, known: &[&str]) -> Self {
        Self {
            what,
            got: got.to_string(),
            known: known.join("`, `"),
        }
    }

    /// The word that was refused.
    pub const fn got(&self) -> &str {
        self.got.as_str()
    }
}

impl fmt::Display for UnknownWord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "`{}` is not {}: expected `{}`",
            self.got, self.what, self.known
        )
    }
}

impl std::error::Error for UnknownWord {}
