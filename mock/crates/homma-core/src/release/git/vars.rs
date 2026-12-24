//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The variables homma's reader of git clears before each git it starts, as
//! git lists them.

use crate::release::sh;

/// What the environment has git read every path of a call as: a pattern or never one, in one case or both.
/// A path homma hands to git says that itself.
const PATHSPECS: [&str; 4] = [
    "GIT_LITERAL_PATHSPECS",
    "GIT_GLOB_PATHSPECS",
    "GIT_NOGLOB_PATHSPECS",
    "GIT_ICASE_PATHSPECS",
];

/// Every variable git names as local to a repository, `GIT_DIR`,
/// `GIT_WORK_TREE` and `GIT_INDEX_FILE` among them, as `git rev-parse
/// --local-env-vars` prints them, read once. A list git cannot give, because
/// it was not started or exited other than zero, is no empty list: it is an
/// error of the read that wanted it, and it is not kept, so the next read asks
/// again. The four of [`PATHSPECS`] are of it too.
pub(crate) fn local_vars() -> Result<&'static [String], sh::Spawn> {
    static VARS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    if let Some(kept) = VARS.get() {
        return Ok(kept);
    }
    let out = sh::run(&std::env::temp_dir(), "git", &[
        "rev-parse",
        "--local-env-vars",
    ])?;
    if !out.ok() {
        return Err(sh::Spawn {
            program: out.command_line(),
            source:  std::io::Error::other(format!(
                "it exited with {:?}: {}",
                out.status,
                out.stderr.trim()
            )),
        });
    }
    Ok(VARS.get_or_init(|| {
        let local = out.stdout.lines().chain(PATHSPECS);
        local.map(str::to_string).collect()
    }))
}
