//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What git is asked of a remote: the tags it holds, and the bound every such ask has on how long
//! the remote may stay silent.

use std::path::Path;

use super::{GitError, named, sha, trimmed};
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

/// Where a branch is pushed: the remote by the name git knows it by, and the address a push to it
/// goes to, which may be another than it is fetched from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushedTo {
    pub remote: String,
    pub url:    String,
}

/// Where git pushes `branch`: the remote it names for that, and `origin` where it names none or
/// names the clone itself.
///
/// # Errors
/// The clone has no such remote.
pub fn pushed_to(cwd: &Path, branch: &str) -> Result<PushedTo, GitError> {
    let named_for = trimmed(cwd, &[
        "for-each-ref",
        "--format=%(push:remotename)",
        &format!("refs/heads/{branch}"),
    ])?;
    let remote = match named_for.as_str() {
        "" | "." => "origin".to_string(),
        _ => named_for,
    };
    match trimmed(cwd, &["remote", "get-url", "--push", &remote]) {
        Ok(url) => {
            Ok(PushedTo {
                remote,
                url,
            })
        },
        // a branch may name an address in the place of a remote
        Err(_) if remote.contains([':', '/']) => {
            Ok(PushedTo {
                url: remote.clone(),
                remote,
            })
        },
        Err(e) => Err(e),
    }
}

/// The commit `branch` is at in the repository at `url`, asked of that repository; none where it
/// has no such branch.
pub fn branch_tip(cwd: &Path, url: &str, branch: &str) -> Result<Option<String>, GitError> {
    let wanted = format!("refs/heads/{branch}");
    let out = bounded(cwd, &["ls-remote", url, &wanted])?;
    // the name asked for is matched at its end, so another ref may answer to it too
    Ok(out.stdout.lines().find_map(|line| {
        let (sha, name) = line.split_once('\t')?;
        (name == wanted).then(|| sha.to_string())
    }))
}

/// The commit `branch` is at in the repository at `url`, with its history brought into the clone and
/// no ref of the clone written.
pub fn fetched(cwd: &Path, url: &str, branch: &str) -> Result<String, GitError> {
    let wanted = format!("refs/heads/{branch}");
    trimmed(cwd, &["fetch", "--quiet", "--no-tags", url, &wanted])?;
    sha(cwd, "FETCH_HEAD")
}
