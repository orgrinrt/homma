//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital

//! The table of built files, walked and refused as the launcher walks and refuses it.
//!
//! The launcher reads the manifest with every layer beside it and walks each layer's
//! `homma_built` rows, refusing the first malformed one and a `file:` row of a layer the untracked
//! words do not name. The same readers answer here, so a row this crate accepts is one the
//! launcher accepts and the other way round: the manifest is read by the launcher library's
//! `with_manifest`, the rows walked by its `StackedBuilt`, and this crate holds no reading of a
//! row, of a layer or of the untracked words.
//!
//! This module holds the loop over a walk of rows and the wording of a row's refusal that every
//! reader of a table in this crate takes: the load of a manifest, the verb that moves a pin and
//! the reading of a tag's message each take their rows through [`first_refused`], and each words
//! a refusal by [`worded`]. A walk of a stack names the file of the layer that holds the row it
//! refuses.
//!
//! The manifest type of this crate accepts the table and reads none of it. A manifest the
//! launcher library cannot read at all, a layer that does not parse among them, says nothing of
//! its rows here, as it says nothing of the pin in the words of an unread entry. The launcher
//! library builds on unix only, so on any other target nothing here reads the table.

#[cfg(unix)]
use std::path::Path;

#[cfg(unix)]
use renki_config::{BadBuilt, Built, BuiltTable, Layer, Part, Stack, StackedBuilt, Target, Walk};
#[cfg(unix)]
use renki_manifest::Toml;

/// Why the table of built files of the manifest whose base is `manifest` is refused, in one line
/// that names the file and the key, or none where it holds every row as the launcher does.
#[cfg(unix)]
pub(super) fn refusal(manifest: &Path) -> Option<String> {
    renki::with_manifest(manifest, |stack| {
        let refused = walk(stack, super::pin::KEYS.built, |_, _, _| {}).err();
        Ok(refused.map(|r| {
            let file = r.file.unwrap_or_else(|| manifest.display().to_string());
            format!("{file}: {}", r.line)
        }))
    })
    .unwrap_or(None)
}

/// Where the launcher library is not built: no row is looked at.
#[cfg(not(unix))]
pub(super) fn refusal(_manifest: &std::path::Path) -> Option<String> {
    None
}

/// A row of a stack the walk refused: the label of the layer that holds it, and the line of the
/// refusal, key first.
#[cfg(unix)]
pub(crate) struct Refused {
    /// The label of the layer's file, where the layer is found.
    pub file: Option<String>,
    /// The refusal as the launcher words it, the table's key first.
    pub line: String,
}

/// The refusal `bad` of a row of the table `key`, in the words the launcher gives it: the key and
/// the library's own words, a dot between them where the refusal is of a row.
#[cfg(unix)]
pub(crate) fn worded(key: &str, bad: &BadBuilt<'_>) -> String {
    match bad {
        BadBuilt::Table(_) => format!("{key} {bad}"),
        _ => format!("{key}.{bad}"),
    }
}

/// Every step of `rows`, a walk of the launcher library's, handed to `each` while it is a row,
/// and the first refusal where one ends the walk. The walk's own types are the launcher library's
/// and named nowhere here, so a step is taken out of its `Maybe` and its `Outcome` by their
/// methods.
#[cfg(unix)]
pub(crate) fn first_refused<'a, W, T>(rows: &mut W, mut each: impl FnMut(T)) -> Option<BadBuilt<'a>>
where
    W: Walk,
    Result<T, BadBuilt<'a>>: From<W::Item>,
{
    while let Some(step) = rows.step().map_or(None, Some) {
        match Result::<T, BadBuilt<'a>>::from(step) {
            Ok(row) => each(row),
            Err(bad) => return Some(bad),
        }
    }
    None
}

/// The rows of every layer of `stack` under the table `key`, lowest layer first as the launcher
/// walks them, each handed to `each` with the part of the layer that holds it; or the first
/// refusal, worded, with the file of the layer that holds the row it is of.
#[cfg(unix)]
pub(crate) fn walk<'a>(
    stack: Stack<'a, Toml>,
    key: &'a str,
    mut each: impl FnMut(Part<'a>, Target<'a>, Built<'a>),
) -> Result<(), Refused> {
    let mut rows = StackedBuilt::new(stack, key);
    match first_refused(&mut rows, |(part, target, row)| each(part, target, row)) {
        None => Ok(()),
        Some(bad) => {
            Err(Refused {
                file: holder(stack, key),
                line: worded(key, &bad),
            })
        },
    }
}

/// The label of the first layer of `stack`, lowest first, whose own table the walk refuses: the
/// layer the walk of the whole stack ended in, since that walk is each layer's in turn.
#[cfg(unix)]
fn holder<'a>(stack: Stack<'a, Toml>, key: &'a str) -> Option<String> {
    let untracked = stack.untracked();
    stack.layers().iter().find_map(|slot| {
        let layer = Option::<Layer<'_, Toml>>::from(*slot)?;
        let mut tracked = false;
        let mut table = BuiltTable::<Toml>::new(*layer.doc(), key);
        let bad = first_refused(&mut table, |(_, row): (Target<'_>, Built<'_>)| {
            tracked |= !row.may_sit_in::<Toml>(layer.part(), untracked);
        });
        (bad.is_some() || tracked).then(|| layer.label().to_owned())
    })
}
