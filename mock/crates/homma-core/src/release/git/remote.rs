//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What git is asked of a remote: the tags it holds, and the bound every such ask has on how long
//! the remote may stay silent.

use std::path::Path;

use super::{GitError, named};
use crate::release::sh;

/// The tags on `remote` with the commit each points at, peeled through the
/// tag object, so an annotated tag reports its commit the way `tag_target`
/// does locally.
pub fn remote_tags(cwd: &Path, remote: &str) -> Result<Vec<(String, String)>, GitError> {
    let out = bounded(cwd, &["ls-remote", "--tags", remote])?;
    let out = out.stdout.trim().to_string();
    let mut peeled: Vec<(String, String)> = Vec::new();
    let mut plain: Vec<(String, String)> = Vec::new();
    for line in out.lines() {
        let Some((sha, r)) = line.split_once('\t') else { continue };
        let Some(name) = r.strip_prefix("refs/tags/") else { continue };
        match name.strip_suffix("^{}") {
            Some(n) => peeled.push((n.to_string(), sha.to_string())),
            None => plain.push((name.to_string(), sha.to_string())),
        }
    }
    for (name, sha) in plain {
        if !peeled.iter().any(|(n, _)| *n == name) {
            peeled.push((name, sha));
        }
    }
    peeled.sort();
    Ok(peeled)
}

/// The object `remote` holds the tag `tag` as, the tag object for an annotated one.
pub(super) fn tag_object(cwd: &Path, remote: &str, tag: &str) -> Result<String, GitError> {
    let wanted = format!("refs/tags/{tag}");
    let out = bounded(cwd, &["ls-remote", remote, &wanted])?;
    // the name asked for is matched at its end, so another ref may answer to it too
    out.stdout
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .find(|(_, name)| *name == wanted)
        .map(|(sha, _)| sha.to_string())
        .ok_or_else(|| GitError::Missing(format!("the tag `{tag}` on `{remote}`")))
}

/// git in `cwd` asking a remote, with the bound on how long the remote may stay silent that every
/// ask of one here has, and the refusal of an exit other than zero.
pub(crate) fn bounded(cwd: &Path, args: &[&str]) -> Result<sh::Output, GitError> {
    // a remote that stops answers is given up on in the same order of time
    // the registry client allows, rather than for as long as the network
    // takes. git has no wall bound of its own, so each transport gets the
    // bound it does have: the low-speed pair covers http, and the ssh command
    // covers ssh, which is what every remote in this workspace speaks. a
    // caller that already names an ssh command keeps it
    let ssh = std::env::var("GIT_SSH_COMMAND").unwrap_or_else(|_| {
        "ssh -o ConnectTimeout=15 -o ServerAliveInterval=5 -o ServerAliveCountMax=3".into()
    });
    let out = named(
        cwd,
        args,
        &[
            ("GIT_HTTP_LOW_SPEED_LIMIT", "1000"),
            ("GIT_HTTP_LOW_SPEED_TIME", "15"),
            ("GIT_SSH_COMMAND", ssh.as_str()),
        ],
        None,
    )?;
    if !out.ok() {
        return Err(GitError::Failed {
            command: out.command_line(),
            stderr:  out.stderr,
        });
    }
    Ok(out)
}
