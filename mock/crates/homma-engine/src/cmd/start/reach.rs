//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The reach: before a clone, one ask of the remote for its references, run by the engine's law for
//! a child it may have to end under `[start] reach_seconds`. A remote that answers within the limit,
//! whatever it answers, is followed by the clone under no limit, since a large history takes long
//! and its credentials have answered; one that does not has the ask ended with its group, so a
//! credential helper or an ask program that never answers keeps nothing waiting past the limit.

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use crate::cmd::util::bounded;

/// How many seconds the reach waits where `[start] reach_seconds` is unset.
pub(super) const DEFAULT_SECONDS: u64 = 60;

/// How long the reach waits: the configured seconds, or [`DEFAULT_SECONDS`] where none is.
pub(super) const fn limit(configured: Option<u64>) -> Duration {
    Duration::from_secs(match configured {
        Some(seconds) => seconds,
        None => DEFAULT_SECONDS,
    })
}

/// Ask the remote for its references from `root`, with git's terminal turned off, giving it `limit`
/// to answer. Where it does not, the line saying so, the key that sets the wait named in it.
///
/// An answer is any exit within the limit: a remote that refuses is followed by a clone, which
/// says why in git's own line. A git that cannot be started is no answer of the remote's either, and
/// the clone says so.
pub(super) fn ask(root: &Path, remote: &str, limit: Duration) -> Result<(), String> {
    let mut command = Command::new("git");
    command
        .args(["ls-remote", "--quiet", "--", remote])
        .current_dir(root)
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let Ok(child) = bounded::spawn(&mut command) else {
        return Ok(());
    };
    match bounded::run(child, "", limit) {
        Err(bounded::Stopped::RanPast) => {
            Err(format!(
                "the remote did not answer within {} s; a credential helper or an ask program may \
                 be waiting, and `[start] reach_seconds` sets how long a start waits",
                limit.as_secs()
            ))
        },
        Err(bounded::Stopped::Wait(_)) | Ok(_) => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::limit;

    #[test]
    fn the_reach_waits_sixty_seconds_where_the_key_is_unset_and_what_it_says_otherwise() {
        // Mutation: a default of any other number, or a key read as milliseconds, fails one of
        // the three.
        assert_eq!(limit(None), Duration::from_secs(60));
        assert_eq!(limit(Some(7)), Duration::from_secs(7));
        assert_eq!(limit(Some(3600)), Duration::from_secs(3600));
    }
}
