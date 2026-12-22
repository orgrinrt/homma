//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a start does with the surface's output: the host's version it hands the check of the
//! vendor's keys. The failures it hands on are `filing`'s.

use homma_core::Config;

use super::program;

/// The first line of what the program `[start] host_version` names prints, none where the key is
/// unset, the program does not run, fails, or prints nothing.
pub(crate) fn host_version(cfg: &Config) -> Option<String> {
    let argv = cfg.start.host_version.as_ref()?;
    let out = program::command(&cfg.workspace.path, argv)?.output().ok()?;
    if !out.status.success() {
        return None;
    }
    let first = String::from_utf8_lossy(&out.stdout)
        .lines()
        .next()?
        .trim()
        .to_string();
    (!first.is_empty()).then_some(first)
}
