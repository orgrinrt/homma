//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital

//! What to do about an unread entry, by the engine pin of the manifest.
//!
//! The launcher reads the manifest with every layer beside it and takes each pin key from the
//! highest layer that holds it, so a pin of `homma.local.toml` stands over the manifest's own. The
//! words name the pin the launcher runs, and it is read here by the launcher library's own reader
//! and by no reading of this crate's. The manifest type of this crate accepts the pin keys and
//! reads none of them.
//!
//! The launcher library builds on unix only, so on any other target nothing here reads the pin or
//! the table of built files, and the words name no pin form.

#[cfg(unix)]
use std::path::Path;

/// The words where no pin form can be named: a config built from a string, a manifest the
/// launcher library refuses to read, a form it has not told this crate of, and every target it does
/// not build for.
const NO_FORM: &str = "Move the manifest's engine pin to an engine that lists them.";

/// The names of the pin keys and of the table of built files under this tool's prefix, which the
/// launcher library gives and nothing here spells.
#[cfg(unix)]
pub(super) const KEYS: renki::PinKeys = renki::pin_keys!("homma");

/// What to do, by the pin of the manifest whose base is `manifest`.
#[cfg(unix)]
pub(super) fn words(manifest: &Path) -> String {
    if manifest.as_os_str().is_empty() {
        return NO_FORM.to_owned();
    }
    renki::with_manifest(manifest, |stack| Ok(of_stack(&stack)))
        .unwrap_or_else(|_| NO_FORM.to_owned())
}

/// What to do on a target the launcher library does not build for: the pin is not read.
#[cfg(not(unix))]
pub(super) fn words(_manifest: &std::path::Path) -> String {
    NO_FORM.to_owned()
}

/// The words for the pin of an already read stack of layers, by the key names of this tool alone.
#[cfg(unix)]
fn of_stack(stack: &renki_config::Stack<'_, renki_manifest::Toml>) -> String {
    use renki::Reference;

    let exact = |key: &str, value: &str| format!("`{key} = \"{value}\"`");
    match renki::Header::of_keys(&KEYS, stack).pin {
        None => {
            format!(
                "The manifest pins no engine: set `{}` or `{}` to one that lists them.",
                KEYS.branch, KEYS.rev
            )
        },
        Some(Reference::Rev(rev)) => {
            format!(
                "The manifest pins {}: move it to an engine that lists them.",
                exact(KEYS.rev, &rev)
            )
        },
        Some(Reference::Tag(tag)) => {
            format!(
                "The manifest pins {}: `homma engine pin` moves it to a release that lists them.",
                exact(KEYS.tag, &tag)
            )
        },
        Some(Reference::Version(version)) => {
            format!(
                "The manifest pins {}: `homma engine pin` moves it to a release that lists them.",
                exact(KEYS.version, &version)
            )
        },
        Some(Reference::Range(range)) => follows("the range", &range),
        Some(Reference::Branch(branch)) => follows("the branch", &branch),
        Some(_) => NO_FORM.to_owned(),
    }
}

/// The words for a pin the lock follows, a branch or a range: `homma pin update` moves the lock.
#[cfg(unix)]
fn follows(what: &str, pinned: &str) -> String {
    format!(
        "The manifest pins {what} `{pinned}`: `homma pin update` moves the lock to the newest \
         engine of it, and an entry that engine does not list either is one no engine of \
         `{pinned}` reads yet, or is misspelt."
    )
}
