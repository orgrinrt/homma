//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A TOML text read and written by the launcher library's manifest store: the shelves it reads
//! into are the ones the store's own two sizing functions say, and a key is set by the store's
//! writer, which keeps every other byte of the text where it was. The rows a tag's message holds
//! are read through it, and the verb that copies them into a manifest writes through it.

use renki_config::{Literal, Rendered, Store};
use renki_manifest::{Toml, TomlDocument, Unread, write_key};
use tomlfuse_parse::Node;

/// What the store said of a text it did not read, in one line.
fn unread(why: Unread) -> String {
    match why {
        Unread::Refused(_, line) => format!("it is no document, at line {line}"),
        Unread::Short(_) => "it needs more room than it was given".to_owned(),
    }
}

/// `f` handed the document `text` is, read into shelves sized for it.
pub(crate) fn with_doc<R>(text: &str, f: impl FnOnce(&TomlDocument<'_>) -> R) -> Result<R, String> {
    let mut nodes = vec![Node::EMPTY; Toml::nodes_for(text.len())];
    let spelling = Result::from(Toml::spelling_for(text, &mut nodes)).map_err(unread)?;
    let mut room = vec![0u8; spelling];
    let mut shelves = (&mut nodes[..], &mut room[..]);
    let doc = Result::from(Toml::read(text, &mut shelves)).map_err(unread)?;
    Ok(f(&doc))
}

/// The dotted key of the row of `target` under the table `table`, the target one segment, quoted
/// where its name holds anything a bare key does not, a dot among them. It is the key a row's
/// header holds, and the key of every field of the row begins with it.
pub(crate) fn row_key(table: &str, target: &str) -> String {
    let mut key = format!("{table}.");
    // writing into a string cannot fail
    let _ = write_key(target, &mut key);
    key
}

/// The dotted key of the field `field` of the row of `target` under the table `table`.
pub(crate) fn field_key(table: &str, target: &str, field: &str) -> String {
    let mut key = row_key(table, target);
    key.push('.');
    key.push_str(field);
    key
}

/// `text` with `key` set to the text `value`, every other byte kept; `text` as it is where the key
/// already holds that text.
pub(crate) fn set(text: &str, key: &str, value: &str) -> Result<String, String> {
    with_doc(text, |doc| {
        if matches!(Option::from(Toml::get(doc, key)), Some(Literal::Str(s)) if s == value) {
            return Ok(text.to_owned());
        }
        let mut out = String::with_capacity(text.len() + key.len() + value.len() + 8);
        Toml::set(doc, key, Rendered::Text(value), &mut out)
            .map_err(|_| format!("`{key}` could not be written"))?;
        Ok(out)
    })?
}
