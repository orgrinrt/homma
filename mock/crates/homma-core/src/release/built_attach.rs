//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What a release does with the files it built and kept: the rows it writes
//! into the tag's message and prints, and the attach of step 7.

use std::path::Path;

use super::built_build::BuiltFile;
use super::plan::Plan;
use super::run::{ReleaseError, Setup};

/// The rows of `files`, one table each under `[<pin_key>.<target>]` with the
/// commit the tag names, the file's address where the release attaches it, and
/// its digest. `release_url` is the address of the forge release's downloads
/// where the files are attached, and none where they are not, so a row of a file
/// the run does not attach leaves `url` out.
pub fn rows(files: &[BuiltFile], rev: &str, release_url: Option<&str>) -> String {
    let tables: Vec<String> = files
        .iter()
        .map(|f| {
            let mut row = format!("[{}.{}]\nrev = \"{rev}\"\n", f.pin_key, f.target);
            if let Some(base) = release_url {
                row.push_str(&format!("url = \"{base}/{}\"\n", f.name));
            }
            row.push_str(&format!("sha256 = \"{}\"\n", f.sha256));
            row
        })
        .collect();
    tables.join("\n")
}

/// The rows of the files the run built, for the commit `rev` the tag names:
/// with an address for each where the run attaches, and none where it does not.
pub fn rows_of(setup: &Setup<'_>, plan: &Plan, files: &[BuiltFile], rev: &str) -> String {
    let url = setup.attach.then(|| release_url(setup.web, &plan.tag));
    rows(files, rev, url.as_deref())
}

/// The tag's message: the tag alone where there are no rows, else the tag, a
/// blank line and the rows.
pub fn tag_message(tag: &str, rows: &str) -> String {
    if rows.is_empty() { tag.to_string() } else { format!("{tag}\n\n{rows}") }
}

/// The address of the downloads of the forge release of `tag`, where the
/// repository's address on its forge is `web`.
pub fn release_url(web: &str, tag: &str) -> String {
    format!("{}/releases/download/{tag}", web.trim_end_matches('/'))
}

/// Step 7's attach: every kept file put on the forge release of the repo's
/// tag, where the run attaches, and nothing otherwise. Returns whether any
/// file was attached; a refusal stops the run, before the publish.
pub fn step_attach(
    setup: &Setup<'_>,
    root: &Path,
    plan: &Plan,
    files: &[BuiltFile],
) -> Result<bool, ReleaseError> {
    if files.is_empty() || !setup.attach {
        return Ok(false);
    }
    for f in files {
        setup.forge.attach(root, &plan.tag, &f.kept)?;
    }
    Ok(true)
}
