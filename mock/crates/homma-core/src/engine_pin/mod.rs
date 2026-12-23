//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma engine pin`: the move of a repository's exact engine pin to a release, with that
//! release's rows copied from its tag into the manifest beside the pin, in one write.
//!
//! The manifest is read as the launcher reads it, by the launcher library's own readers: the pin
//! by its key names alone, the layer that holds it by the one walk of the merge rule, and every
//! row of every layer with the layer that holds it. The tag is fetched alone from the url the
//! launcher told the engine into a scratch repository removed after, and its message is read by
//! the reader the release's writer of that message has beside it. The write goes through the
//! manifest crate's store, a key at a time over the manifest's own text, so every other byte stays
//! where it was and no layer is written. The lock
//! is the launcher's: it follows the changed pin at its next run, and nothing is committed or
//! built here.
//!
//! The launcher library builds on unix only, so this module is built there alone.

mod manifest;
mod refusal;
mod tag;

use std::path::Path;

use manifest::{Kind, Pin};
pub use refusal::{Note, Refusal};
use renki_config::Version;

use crate::config::pin::KEYS;
use crate::release::built_rows::Row;
use crate::release::built_rows::read::of_message;
use crate::release::built_rows::store::{field_key, set};

/// The variable the launcher tells an engine the url its pin resolved against in: the tool's
/// short name in capitals and `_ENGINE_URL`, as the launcher library spells it.
pub const ENGINE_URL: &str = "HOMMA_ENGINE_URL";
/// The variable the launcher tells an engine the commit it runs in, beside the url.
pub const ENGINE_COMMIT: &str = "HOMMA_ENGINE_COMMIT";

/// What the verb is asked.
#[derive(Debug, Clone, Copy)]
pub struct Asked<'a> {
    /// The manifest whose base is the file to move the pin in.
    pub manifest: &'a Path,
    /// The release to move to, where one was given.
    pub release:  Option<&'a str>,
    /// The url the pin resolved against, where the engine was told one.
    pub url:      Option<&'a str>,
    /// The directory the scratch repository is made under.
    pub scratch:  &'a Path,
}

/// What the verb did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moved {
    /// What it named and went on over.
    pub notes: Vec<Note>,
    /// The one line of a move, where anything was written.
    pub said:  Option<String>,
}

/// The manifest's text as it is on disk.
fn text_of(manifest: &Path) -> Result<String, Refusal> {
    std::fs::read_to_string(manifest)
        .map_err(|e| Refusal::Manifest(format!("{} could not be read: {e}", manifest.display())))
}

/// Move the pin of `asked.manifest` to the release and write the release's rows beside it.
///
/// # Errors
/// The refusal, one line, with the manifest as it was.
pub fn run(asked: &Asked<'_>) -> Result<Moved, Refusal> {
    let release = asked
        .release
        .filter(|r| !r.is_empty())
        .ok_or(Refusal::NoRelease)?;
    let (kind, at) = match manifest::pin(asked.manifest).map_err(|why| {
        Refusal::Unread {
            why,
        }
    })? {
        Pin::None => return Err(Refusal::NoPin),
        Pin::Other {
            form,
            value,
        } => {
            return Err(Refusal::Form {
                form,
                value,
            });
        },
        Pin::Exact {
            kind,
            at,
            ..
        } => (kind, at),
    };
    if at.untracked {
        return Err(Refusal::PinUntracked {
            file: at.file,
        });
    }
    if at.above {
        return Err(Refusal::PinAbove {
            file: at.file,
        });
    }
    if kind == Kind::Version {
        if let Err(why) = Result::from(Version::parse(release)) {
            return Err(Refusal::NoVersion {
                release: release.to_owned(),
                why:     why.to_string(),
            });
        }
    }
    let url = asked.url.filter(|u| !u.is_empty()).ok_or(Refusal::NoUrl)?;
    let fetched = tag::fetch(asked.scratch, url, release).map_err(|why| {
        Refusal::Unasked {
            url: url.to_owned(),
            release: release.to_owned(),
            why,
        }
    })?;
    let held = match &fetched.message {
        Some(message) => {
            of_message(message, KEYS.built).map_err(|line| {
                Refusal::Malformed {
                    whose: release.to_owned(),
                    line,
                }
            })?
        },
        None => Vec::new(),
    };
    let (whole, no_url): (Vec<&Row>, Vec<&Row>) = held.iter().partition(|r| r.url().is_some());
    for row in &whole {
        if row.rev() != fetched.commit {
            return Err(Refusal::Rev {
                target:  row.target().to_owned(),
                release: release.to_owned(),
                rev:     row.rev().to_owned(),
                commit:  fetched.commit.clone(),
            });
        }
        if row.is_local() {
            return Err(Refusal::File {
                target:  row.target().to_owned(),
                release: release.to_owned(),
            });
        }
    }
    let in_manifest = manifest::rows(asked.manifest)
        .map_err(Refusal::Manifest)?
        .map_err(|refused| {
            Refusal::Malformed {
                whose: refused
                    .file
                    .unwrap_or_else(|| asked.manifest.display().to_string()),
                line:  refused.line,
            }
        })?;
    for row in &whole {
        let highest = in_manifest.iter().rev().find(|h| h.target == row.target());
        if let Some(h) = highest.filter(|h| h.at.above && !h.at.untracked) {
            return Err(Refusal::RowAbove {
                target: row.target().to_owned(),
                file:   h.at.file.clone(),
            });
        }
    }
    let mut notes: Vec<Note> = no_url
        .iter()
        .map(|row| {
            Note::NoUrl {
                target:  row.target().to_owned(),
                release: release.to_owned(),
            }
        })
        .collect();
    for h in in_manifest.iter().filter(|h| h.base) {
        let named = whole.iter().any(|r| r.target() == h.target);
        let again = notes
            .iter()
            .any(|n| matches!(n, Note::Left { target, .. } if *target == h.target));
        if !named && !again && h.rev != fetched.commit {
            notes.push(Note::Left {
                target:  h.target.clone(),
                rev:     h.rev.clone(),
                release: release.to_owned(),
            });
        }
    }
    let before = text_of(asked.manifest)?;
    let (after, written) = write(&before, kind, release, &whole).map_err(Refusal::Manifest)?;
    let said = if after != before {
        std::fs::write(asked.manifest, &after).map_err(|e| {
            Refusal::Manifest(format!(
                "{} could not be written: {e}",
                asked.manifest.display()
            ))
        })?;
        Some(refusal::moved(kind.key(), release, &written))
    } else {
        None
    };
    Ok(Moved {
        notes,
        said,
    })
}

/// `text` with the pin set to `release` in its own key and every field of each row set, a key at
/// a time, and the targets whose rows were changed by it.
fn write(
    text: &str,
    kind: Kind,
    release: &str,
    rows: &[&Row],
) -> Result<(String, Vec<String>), String> {
    let mut text = set(text, kind.key(), release)?;
    let mut written = Vec::new();
    for row in rows {
        let before = text.clone();
        let fields = [("rev", Some(row.rev())), ("url", row.url()), ("sha256", Some(row.sha256()))];
        for (field, value) in fields {
            let Some(value) = value else {
                continue;
            };
            text = set(&text, &field_key(KEYS.built, row.target(), field), value)?;
        }
        if text != before {
            written.push(row.target().to_owned());
        }
    }
    Ok((text, written))
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
#[cfg(test)]
#[path = "tests_refused.rs"]
mod tests_refused;
