//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The rows a tag's message holds, read back as [`message`](super::message) wrote them: the
//! message after its first line read by the manifest store, each row by the walk of one table and
//! the kinds of the launcher library's crate of contracts. This is the one place the rule that the
//! rows are everything after the message's first line is held, for the verb that copies a tag's
//! rows into a manifest and for the run that finishes a release its tag began.

use renki_config::{BadBuilt, Built, BuiltTable, Target};
use renki_manifest::Toml;

use super::store::{field_key, set, with_doc};
use super::{Row, after_name};
use crate::config::built::{first_refused, worded};

/// What a row with no `url` is given to be read on, so the rows after it are read: an address the
/// kind reads, never written anywhere.
const STAND_IN: &str = "https://no-url.invalid/";

/// The fields of one row as the walk read them, each as its kind prints it.
struct Fields {
    target: String,
    rev:    String,
    url:    String,
    sha256: String,
}

/// What one walk of the table came to.
enum Walked {
    /// Every row, whole.
    Whole(Vec<Fields>),
    /// A row with no `url`: its target.
    NoUrl(String),
}

/// One walk of the table `key` of `text`: the whole rows, or the first row with no `url`, or the
/// line of the first row that is malformed.
fn walk(text: &str, key: &str) -> Result<Result<Walked, String>, String> {
    with_doc(text, |doc| {
        let mut table = BuiltTable::<Toml>::new(*doc, key);
        let mut rows = Vec::new();
        let refused = first_refused(&mut table, |(target, row): (Target<'_>, Built<'_>)| {
            rows.push(Fields {
                target: target.to_string(),
                rev:    row.rev().to_string(),
                url:    row.url().to_string(),
                sha256: row.sha256().to_string(),
            });
        });
        match refused {
            None => Ok(Walked::Whole(rows)),
            Some(BadBuilt::Missing(target, "url")) => Ok(Walked::NoUrl(target.to_owned())),
            Some(bad) => Err(worded(key, &bad)),
        }
    })
}

/// Every row of the table `key` that the message of a tag holds after its first line, in the
/// order of the message, a row with no `url` among them with its other fields read as the kinds
/// read them. A row malformed in any other way is refused by the line of the kind that refuses
/// it.
///
/// # Errors
/// The line of the first refusal.
pub(crate) fn of_message(message: &str, key: &str) -> Result<Vec<Row>, String> {
    let mut text = after_name(message).to_owned();
    let mut no_url: Vec<String> = Vec::new();
    let whole = loop {
        match walk(&text, key).map_err(|why| format!("{key}: {why}"))?? {
            Walked::Whole(whole) => break whole,
            Walked::NoUrl(target) => {
                // the store's own writer gives the row an address, so the walk goes on past it
                text = set(&text, &field_key(key, &target, "url"), STAND_IN)?;
                no_url.push(target);
            },
        }
    };
    whole
        .into_iter()
        .map(|r| {
            let url = (!no_url.contains(&r.target)).then_some(r.url);
            Row::new(key, &r.target, &r.rev, url.as_deref(), &r.sha256)
        })
        .collect()
}
