//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What a release does with the files it built and kept: the address of the
//! forge release's downloads and the attach of step 7.

use std::path::Path;

use super::built_build::BuiltFile;
use super::plan::Plan;
use super::run::{ReleaseError, Setup};

/// The address of the downloads of the forge release of `tag`, where the
/// repository's address on its forge is `web`.
pub fn release_url(web: &str, tag: &str) -> String {
    format!("{}/releases/download/{tag}", web.trim_end_matches('/'))
}

/// Step 7's attach: every kept file put on the forge release of the repo's
/// tag, where the run attaches, and nothing otherwise. Each kept copy is taken
/// away once its file is attached. Returns whether any file was attached; a
/// refusal stops the run, before the publish, leaving the copies not attached.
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
        // the copy is kept until its file is attached; one that stays is a file
        // not attached, which a later attach may still use
        let _ = std::fs::remove_file(&f.kept);
    }
    Ok(true)
}
