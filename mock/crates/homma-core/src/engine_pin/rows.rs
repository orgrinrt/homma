//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The rows a release's tag holds, read as a repository that pins the tool reads them: the
//! tag's message after its name read by the manifest store, each row by the walk of one table and
//! the kinds of the launcher library's crate of contracts.

use renki_config::{BadBuilt, BuiltTable, Walk};
use renki_manifest::Toml;

use super::store::{field_key, set, with_doc};

/// What a row with no `url` is given to be read on, so the rows after it are read: an address the
/// kind reads, never written anywhere.
const STAND_IN: &str = "https://no-url.invalid/";

/// One whole row of a tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct TagRow {
    /// The target the row is keyed by.
    pub target: String,
    /// The commit the file was built from.
    pub rev:    String,
    /// Where the file is.
    pub url:    String,
    /// The digest of the file's bytes.
    pub sha256: String,
    /// Whether the address is a `file:` one.
    pub local:  bool,
}

/// The rows a tag holds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Held {
    /// The whole rows, in the order of the message.
    pub rows:   Vec<TagRow>,
    /// The targets whose rows have no `url`, in the order of the message.
    pub no_url: Vec<String>,
}

/// What one walk of the table came to.
enum Walked {
    /// Every row, whole.
    Whole(Vec<TagRow>),
    /// A row with no `url`: its target.
    NoUrl(String),
}

/// One walk of the table `key` of `text`: the whole rows, or the first row with no `url`, or the
/// line of the first row that is malformed.
fn walk(text: &str, key: &str) -> Result<Result<Walked, String>, String> {
    with_doc(text, |doc| {
        let mut table = BuiltTable::<Toml>::new(*doc, key);
        let mut rows = Vec::new();
        while let Some(step) = table.step().map_or(None, Some) {
            match Result::from(step) {
                Ok((target, row)) => {
                    rows.push(TagRow {
                        target: target.to_string(),
                        rev:    row.rev().to_string(),
                        url:    row.url().to_string(),
                        sha256: row.sha256().to_string(),
                        local:  row.url().is_local(),
                    });
                },
                Err(BadBuilt::Missing(target, "url")) => {
                    return Ok(Walked::NoUrl(target.to_owned()));
                },
                Err(bad @ BadBuilt::Table(_)) => return Err(format!("{key} {bad}")),
                Err(bad) => return Err(format!("{key}.{bad}")),
            }
        }
        Ok(Walked::Whole(rows))
    })
}

/// The rows of `rows`, the text of a tag's message after its name, under the table `key`: the
/// whole ones, and the targets of the ones with no `url`. A row malformed in any other way is
/// refused by the line of the kind that refuses it.
pub(super) fn of_text(rows: &str, key: &str) -> Result<Held, String> {
    let (mut whole, no_url) = read(rows, key)?;
    whole.retain(|r| !no_url.contains(&r.target));
    Ok(Held {
        rows: whole,
        no_url,
    })
}

/// One row of a tag as a run that finishes its release reads it: every field, the address where
/// the row has one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AnyRow {
    /// The target the row is keyed by.
    pub target: String,
    /// The commit the file was built from.
    pub rev:    String,
    /// Where the file is, where the row says.
    pub url:    Option<String>,
    /// The digest of the file's bytes.
    pub sha256: String,
}

/// Every row of `rows`, the text of a tag's message after its name, under the table `key`, in the
/// order of the message, a row with no `url` among them with its other fields read as the kinds
/// read them. A row malformed in any other way is refused by the line of the kind that refuses it.
pub(crate) fn every_row(rows: &str, key: &str) -> Result<Vec<AnyRow>, String> {
    let (all, no_url) = read(rows, key)?;
    Ok(all
        .into_iter()
        .map(|r| {
            let url = (!no_url.contains(&r.target)).then_some(r.url);
            AnyRow {
                target: r.target,
                rev: r.rev,
                url,
                sha256: r.sha256,
            }
        })
        .collect())
}

/// Every row of the table `key`, a row with no `url` read on an address the store's own writer gave
/// it, and the targets of those.
fn read(rows: &str, key: &str) -> Result<(Vec<TagRow>, Vec<String>), String> {
    let mut text = rows.to_owned();
    let mut no_url: Vec<String> = Vec::new();
    loop {
        let walked = walk(&text, key).map_err(|why| format!("{key}: {why}"))??;
        match walked {
            Walked::Whole(whole) => return Ok((whole, no_url)),
            Walked::NoUrl(target) => {
                // the store's own writer gives the row an address, so the walk goes on past it
                text = set(&text, &field_key(key, &target, "url"), STAND_IN)?;
                no_url.push(target);
            },
        }
    }
}
