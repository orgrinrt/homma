//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What the messages of the commits a release carries are held to, the
//! `[release.commit_texts]` table. No I/O; `homma-core` reads the commits.

use std::fmt;

use regex::Regex;
use serde::{Deserialize, Serialize};

/// The rows a message is held to and the commits ruled to stay as they are.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CommitTexts {
    /// What each message must hold or must not, in the order written.
    pub rows: Vec<CommitRow>,
    /// Commits somebody has read and ruled may stay, whatever is found in them.
    pub kept: Vec<CommitId>,
}

/// A commit by its whole object id: 40 lowercase hexadecimal digits, or 64.
///
/// A prefix is no id, since one that names a single commit today may fit another later.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct CommitId(String);

impl CommitId {
    /// The id as git writes it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for CommitId {
    type Error = InvalidCommitTexts;

    fn try_from(id: String) -> Result<Self, Self::Error> {
        let digits = id
            .bytes()
            .all(|b| matches!(b, b'0' ..= b'9' | b'a' ..= b'f'));
        if digits && matches!(id.len(), 40 | 64) {
            Ok(Self(id))
        } else {
            Err(InvalidCommitTexts::Id(id))
        }
    }
}

impl From<CommitId> for String {
    fn from(id: CommitId) -> Self {
        id.0
    }
}

/// A row as written, before it is checked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenRow {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    subject: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    refuses: Option<String>,
    why:     String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    repos:   Option<Vec<String>>,
}

/// What a row holds a message to.
#[derive(Debug, Clone)]
pub enum CommitHolds {
    /// Every subject matches it, a merge commit's aside.
    Subject(Regex),
    /// No line of any message matches it.
    Refuses(Regex),
}

/// One checked row. Read through its written form and nowhere else, so a row
/// with two patterns or none, or one that says nothing, does not exist.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "WrittenRow", into = "WrittenRow")]
pub struct CommitRow {
    written: WrittenRow,
    holds:   CommitHolds,
}

impl CommitRow {
    /// What a finding of this row says.
    #[must_use]
    pub fn why(&self) -> &str {
        &self.written.why
    }

    /// Whether the row is for the repository `repo`: named by it, or naming none.
    #[must_use]
    pub fn is_for(&self, repo: &str) -> bool {
        self.written
            .repos
            .as_ref()
            .is_none_or(|repos| repos.iter().any(|r| r == repo))
    }

    /// Whether a commit of `subject`, whose whole message is `message`, breaks the row; `merge`
    /// says it has more than one parent.
    #[must_use]
    pub fn is_broken_by(&self, subject: &str, message: &str, merge: bool) -> bool {
        match &self.holds {
            CommitHolds::Subject(shape) => !merge && !shape.is_match(subject),
            CommitHolds::Refuses(refused) => message.lines().any(|l| refused.is_match(l)),
        }
    }
}

impl PartialEq for CommitRow {
    fn eq(&self, other: &Self) -> bool {
        self.written == other.written
    }
}

impl Eq for CommitRow {}

impl From<CommitRow> for WrittenRow {
    fn from(row: CommitRow) -> Self {
        row.written
    }
}

impl TryFrom<WrittenRow> for CommitRow {
    type Error = InvalidCommitTexts;

    fn try_from(written: WrittenRow) -> Result<Self, Self::Error> {
        if written.why.trim().is_empty() {
            return Err(InvalidCommitTexts::Silent);
        }
        let why = || written.why.clone();
        if written.repos.as_ref().is_some_and(Vec::is_empty) {
            return Err(InvalidCommitTexts::NoRepository(why()));
        }
        let compiled = |pattern: &str| {
            let read = Regex::new(pattern)
                .map_err(|e| InvalidCommitTexts::Pattern(why(), e.to_string()))?;
            if read.is_match("") {
                Err(InvalidCommitTexts::TakesNothing(why()))
            } else {
                Ok(read)
            }
        };
        let holds = match (&written.subject, &written.refuses) {
            (Some(shape), None) => CommitHolds::Subject(compiled(shape)?),
            (None, Some(refused)) => CommitHolds::Refuses(compiled(refused)?),
            _ => return Err(InvalidCommitTexts::OnePattern(why())),
        };
        Ok(Self {
            written,
            holds,
        })
    }
}

/// Why `[release.commit_texts]`, or one row of it, is refused; a row is named by its `why`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvalidCommitTexts {
    /// A kept commit that is no whole object id.
    Id(String),
    /// A row whose `why` is blank.
    Silent,
    /// A row with both patterns or neither.
    OnePattern(String),
    /// A pattern that is no regular expression, and what is wrong with it.
    Pattern(String, String),
    /// A pattern the empty text matches, which holds a message to nothing or refuses them all.
    TakesNothing(String),
    /// An empty `repos`, a row for no repository.
    NoRepository(String),
}

impl fmt::Display for InvalidCommitTexts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Id(id) => {
                write!(
                    f,
                    "`{id}` is no whole commit id; `kept` takes 40 or 64 lowercase hexadecimal digits"
                )
            },
            Self::Silent => {
                write!(
                    f,
                    "a commit row's `why` is blank; it is what a finding says"
                )
            },
            Self::OnePattern(why) => {
                write!(
                    f,
                    "the commit row \"{why}\" takes one of `subject` and `refuses`"
                )
            },
            Self::Pattern(why, e) => {
                write!(
                    f,
                    "the commit row \"{why}\" has a pattern that does not read: {e}"
                )
            },
            Self::TakesNothing(why) => {
                write!(
                    f,
                    "the commit row \"{why}\" has a pattern the empty text matches"
                )
            },
            Self::NoRepository(why) => {
                write!(
                    f,
                    "the commit row \"{why}\" has an empty `repos`; leave it out for every repository"
                )
            },
        }
    }
}

impl std::error::Error for InvalidCommitTexts {}

#[cfg(test)]
#[path = "commit_texts_tests.rs"]
mod tests;
