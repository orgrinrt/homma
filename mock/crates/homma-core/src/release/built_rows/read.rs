//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The rows a tag's message holds, read back as [`message`](super::message) wrote them: the
//! message after its first line read by the manifest store, each row by the walk of one table and
//! the kinds of the launcher library's crate of contracts. The verb that copies a tag's rows into
//! a manifest and the run that finishes a release its tag began both read them here, and the rule
//! that the rows are everything after the message's first line is [`after_name`], which this
//! reader takes.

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
    let rows = read_with(
        after_name(message).to_owned(),
        key,
        |text| {
            walk(text, key)
                .map_err(|why| format!("{key}: {why}"))
                .and_then(|walked| walked)
        },
        |text, target| set(text, &field_key(key, target, "url"), STAND_IN),
    )?;
    rows.into_iter()
        .map(|(r, has_url)| {
            Row::new(
                key,
                &r.target,
                &r.rev,
                has_url.then_some(r.url.as_str()),
                &r.sha256,
            )
        })
        .collect()
}

/// The rows `walk` reads of `text`, each with whether it has a `url`. A row with no `url` is given
/// one by `give`, a text and a target in, the text out, so the rows after it are read, since a walk
/// ends at the first row it refuses. Each target is given one once: a target that comes back with
/// none after that was not mended by it, and the text is refused, so a message that comes from a
/// remote cannot make the walk go on for ever.
fn read_with(
    mut text: String,
    key: &str,
    walk: impl Fn(&str) -> Result<Walked, String>,
    give: impl Fn(&str, &str) -> Result<String, String>,
) -> Result<Vec<(Fields, bool)>, String> {
    let mut no_url: Vec<String> = Vec::new();
    let whole = loop {
        match walk(&text)? {
            Walked::Whole(whole) => break whole,
            Walked::NoUrl(target) => {
                if no_url.contains(&target) {
                    return Err(format!(
                        "{key}.{target} has no url, and the address given it did not mend that"
                    ));
                }
                text = give(&text, &target)?;
                no_url.push(target);
            },
        }
    };
    Ok(whole
        .into_iter()
        .map(|r| {
            let has_url = !no_url.contains(&r.target);
            (r, has_url)
        })
        .collect())
}

#[cfg(test)]
#[path = "read_tests.rs"]
mod tests;
