//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The directory renki's git backend fetches a tool into.
//!
//! It is the cache root the launcher keeps its own builds in, so one cleanup takes both and a tool
//! fetched once is shared by every workspace: `HOMMA_CACHE` when it is set, else the XDG cache directory
//! with `homma` under it, else the platform's default, as [`crate::cmd::dirs`] resolves it.

use std::path::PathBuf;

use renki_dirs::Cache;

/// The cache root on this machine.
///
/// # Errors
///
/// When a variable holds something that is not text, or neither the XDG variable nor `HOME` is set.
pub fn root() -> Result<PathBuf, String> {
    crate::cmd::dirs::root::<Cache>()
}
