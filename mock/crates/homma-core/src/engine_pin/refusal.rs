//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The lines the verb says: what it refuses with, each one line and the manifest left as it was,
//! what it names and goes on, and the one line of a move.

use std::fmt;

use crate::config::pin::KEYS;

/// What the verb says begins with its own name.
const NAME: &str = "homma engine pin";

/// Why the verb moved nothing, in one line, with the manifest's bytes as they were.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// No release was given.
    NoRelease,
    /// No engine pin is in the manifest.
    NoPin,
    /// The manifest could not be read as the launcher reads it, so it is not known whether it
    /// holds a pin.
    Unread {
        /// What the launcher library's reader said.
        why: String,
    },
    /// The pin is a form the verb does not move.
    Form {
        /// What the form is called: a range, a branch or a revision.
        form:  &'static str,
        /// What the pin holds.
        value: String,
    },
    /// The pin is held by a layer the untracked words name.
    PinUntracked {
        /// That layer's file.
        file: String,
    },
    /// The pin is held by a layer above the manifest that the untracked words do not name.
    PinAbove {
        /// That layer's file.
        file: String,
    },
    /// A row of a target the release names is held by a layer above the manifest that the
    /// untracked words do not name.
    RowAbove {
        /// The target.
        target: String,
        /// That layer's file.
        file:   String,
    },
    /// A version pin was given a release that is no full version.
    NoVersion {
        /// What was given.
        release: String,
        /// The version kind's refusal.
        why:     String,
    },
    /// The engine was told no url its pin resolved against.
    NoUrl,
    /// The url could not be asked for the tag, or does not hold it.
    Unasked {
        /// The url.
        url:     String,
        /// The release.
        release: String,
        /// What git said.
        why:     String,
    },
    /// A row is malformed, in the words of the launcher library's crate of contracts.
    Malformed {
        /// Where the row was read: the release, or the manifest's file.
        whose: String,
        /// The refusal, led by the table's key.
        line:  String,
    },
    /// A row's `rev` is not the commit the tag names.
    Rev {
        /// The target.
        target:  String,
        /// The release.
        release: String,
        /// What the row holds.
        rev:     String,
        /// What the tag names.
        commit:  String,
    },
    /// A row names a `file:` address, which the committed manifest does not take.
    File {
        /// The target.
        target:  String,
        /// The release.
        release: String,
    },
    /// The manifest could not be read or written.
    Manifest(String),
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{NAME}: ")?;
        match self {
            Refusal::NoRelease => f.write_str("name the release to move the pin to"),
            Refusal::NoPin => {
                write!(
                    f,
                    "the manifest pins no engine; set `{}` or `{}` to a release",
                    KEYS.tag, KEYS.version
                )
            },
            Refusal::Unread {
                why,
            } => write!(f, "the manifest could not be read: {why}"),
            Refusal::Form {
                form,
                value,
            } => {
                write!(
                    f,
                    "the pin is {form} {value}, and this moves only a tag or a version pin"
                )
            },
            Refusal::PinUntracked {
                file,
            } => {
                write!(
                    f,
                    "the pin is from {file}, which the untracked words name, so the committed \
                     manifest's pin is not the one that runs"
                )
            },
            Refusal::PinAbove {
                file,
            } => {
                write!(
                    f,
                    "the pin is held by {file}, a layer above the manifest that the untracked \
                     words do not name, which the launcher reads over the manifest's; move the \
                     pin into the manifest or out of that layer"
                )
            },
            Refusal::RowAbove {
                target,
                file,
            } => {
                write!(
                    f,
                    "the row for {target} is held by {file}, a layer above the manifest that the \
                     untracked words do not name, which the launcher reads over the manifest's; \
                     move the row into the manifest or out of that layer"
                )
            },
            Refusal::NoVersion {
                release,
                why,
            } => write!(f, "{release} is no version: {why}"),
            Refusal::NoUrl => f.write_str("the engine was told no url its pin resolved against"),
            Refusal::Unasked {
                url,
                release,
                why,
            } => write!(f, "{url} could not be asked for the tag {release} ({why})"),
            Refusal::Malformed {
                whose,
                line,
            } => write!(f, "{whose}: {line}"),
            Refusal::Rev {
                target,
                release,
                rev,
                commit,
            } => {
                write!(
                    f,
                    "the row for {target} in {release} is of {rev}, and the tag names {commit}"
                )
            },
            Refusal::File {
                target,
                release,
            } => {
                write!(
                    f,
                    "the row for {target} in {release} names a file: address, which the committed \
                     manifest does not take"
                )
            },
            Refusal::Manifest(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for Refusal {}

/// What the verb names and goes on over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Note {
    /// A row of the tag has no `url`, so it is not written.
    NoUrl {
        /// The target.
        target:  String,
        /// The release.
        release: String,
    },
    /// A row of the manifest is of another commit than the release, and the release names no row
    /// for its target.
    Left {
        /// The target.
        target:  String,
        /// The commit the row is of.
        rev:     String,
        /// The release.
        release: String,
    },
}

impl fmt::Display for Note {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{NAME}: ")?;
        match self {
            Note::NoUrl {
                target,
                release,
            } => {
                write!(
                    f,
                    "the row for {target} in {release} has no url, so it is not written"
                )
            },
            Note::Left {
                target,
                rev,
                release,
            } => {
                write!(
                    f,
                    "the row for {target} is of {rev}, and {release} names no row for {target}; \
                     it is left as it is"
                )
            },
        }
    }
}

/// The line of a move: the key moved, the release, and the targets written where there are any.
pub(super) fn moved(key: &str, release: &str, targets: &[String]) -> String {
    if targets.is_empty() {
        format!("{NAME}: moved {key} to {release}")
    } else {
        format!(
            "{NAME}: moved {key} to {release}, with rows for {}",
            targets.join(", ")
        )
    }
}
