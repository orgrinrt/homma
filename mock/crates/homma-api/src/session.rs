//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Where a session runs, as far as the rules it loads are concerned.
//!
//! A rule card binds a session by its **place**, and a session is in one. This
//! module reads nothing from the machine: it takes the value of the cloud
//! variable as an argument, so the rule for what it means is testable without
//! an environment, and the caller owns the read.

use std::fmt;
use std::str::FromStr;

use serde::Serialize;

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
