//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital

//! The table of built files, checked as the launcher checks it.
//!
//! The launcher reads the manifest with every layer beside it and walks each layer's
//! `homma_built` rows, refusing the first malformed one and a `file:` row of a layer the untracked
//! words do not name. The same readers answer here, so a row this crate accepts is one the
//! launcher accepts and the other way round: the manifest is read by the launcher library's
//! `with_manifest`, the rows walked by its `StackedBuilt`, and this crate holds no reading of a
//! row, of a layer or of the untracked words.
//!
//! The manifest type of this crate accepts the table and reads none of it; this is the one place
//! the table is looked at, and only to refuse it. A manifest the launcher library cannot read at
//! all, a layer that does not parse among them, says nothing of its rows here, as it says nothing
//! of the pin in the words of an unread entry. The launcher library builds on unix only, so on any other target
//! nothing here reads the table.

#[cfg(unix)]
use std::path::Path;

/// Why the table of built files of the manifest whose base is `manifest` is refused, in one line
/// that names the file and the key, or none where it holds every row as the launcher does.
#[cfg(unix)]
pub(super) fn refusal(manifest: &Path) -> Option<String> {
    renki::with_manifest(manifest, |stack| Ok(refused_in(manifest, stack))).unwrap_or(None)
}

/// Where the launcher library is not built: no row is looked at.
#[cfg(not(unix))]
pub(super) fn refusal(_manifest: &std::path::Path) -> Option<String> {
    None
}

/// The first refusal of the rows of every layer of an already read stack, worded as the launcher
/// words it.
#[cfg(unix)]
fn refused_in(
    manifest: &Path,
    stack: renki_config::Stack<'_, renki_manifest::Toml>,
) -> Option<String> {
    use renki_config::{BadBuilt, StackedBuilt, Walk};

    let key = super::pin::KEYS.built;
    let mut rows = StackedBuilt::new(stack, key);
    // the walk's own types are the launcher library's and named nowhere here, so each step is
    // taken out of them by their methods
    while let Some(step) = rows.step().map_or(None, Some) {
        if let Some(bad) = step.err().map_or(None, Some) {
            let file = manifest.display();
            return Some(match bad {
                BadBuilt::Table(_) => format!("{file}: {key} {bad}"),
                _ => format!("{file}: {key}.{bad}"),
            });
        }
    }
    None
}
