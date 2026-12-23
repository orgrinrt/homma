//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! Where a branch is pushed, and what is asked of that repository.
//!
//! An address may hold a credential, so nothing said of a push or a read names one: the remote's
//! name stands for it.

use std::path::Path;

use super::remote::bounded;
use super::{GitError, named, trimmed};

/// The repository a branch is pushed to.
#[derive(Clone, PartialEq, Eq)]
pub struct PushedTo {
    /// What it is called in what is said.
    name:   String,
    /// What a push names.
    remote: String,
    /// What a read names: the remote, or the address a push to it goes to where that is another
    /// than it is fetched from.
    asked:  String,
}

/// The value git's settings at `cwd` give `key`, none where they give none.
pub(super) fn setting(cwd: &Path, key: &str) -> Result<Option<String>, GitError> {
    let out = named(cwd, &["config", "--get", key], &[], None)?;
    match out.status {
        Some(0) => Ok(Some(out.stdout.trim().to_string())),
        Some(1) => Ok(None),
        _ => {
            Err(GitError::Failed {
                command: out.command_line(),
                stderr:  out.stderr,
            })
        },
    }
}

/// `address` without what its host is led by, which may be a credential.
fn without_credential(address: &str) -> String {
    let (scheme, rest) = match address.split_once("://") {
        Some((scheme, rest)) => (format!("{scheme}://"), rest),
        None => (String::new(), address),
    };
    let host_ends = rest.find('/').unwrap_or(rest.len());
    let from = rest[.. host_ends].rfind('@').map_or(0, |at| at + 1);
    format!("{scheme}{}", &rest[from ..])
}

impl PushedTo {
    /// Where git pushes `branch`, by the settings it reads for that, in its order; where they name
    /// none or the clone itself, `origin`, and where there is no `origin` the only remote there is.
    ///
    /// # Errors
    /// The clone has no such remote.
    pub fn of(cwd: &Path, branch: &str) -> Result<Self, GitError> {
        let mut named_by_settings = None;
        for key in [
            format!("branch.{branch}.pushRemote"),
            "remote.pushDefault".to_string(),
            format!("branch.{branch}.remote"),
        ] {
            named_by_settings = setting(cwd, &key)?;
            if named_by_settings.is_some() {
                break;
            }
        }
        let remotes = trimmed(cwd, &["remote"])?;
        let remotes: Vec<&str> = remotes.lines().collect();
        let remote = match named_by_settings.filter(|name| !name.is_empty() && name != ".") {
            Some(name) => name,
            None => {
                match remotes.as_slice() {
                    [only] => (*only).to_string(),
                    _ => "origin".to_string(),
                }
            },
        };
        if remotes.contains(&remote.as_str()) {
            let fetched_from = trimmed(cwd, &["remote", "get-url", &remote])?;
            let address = trimmed(cwd, &["remote", "get-url", "--push", &remote])?;
            return Ok(Self {
                name: remote.clone(),
                asked: if address == fetched_from { remote.clone() } else { address },
                remote,
            });
        }
        // a branch may name an address in the place of a remote
        if remote.contains([':', '/']) {
            return Ok(Self {
                name: without_credential(&remote),
                asked: remote.clone(),
                remote,
            });
        }
        Err(GitError::Missing(format!("a remote named `{remote}`")))
    }

    /// What it is called.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// `e` with the name in the place of every address.
    fn told(&self, e: GitError) -> GitError {
        match e {
            GitError::Failed {
                command,
                stderr,
            } => {
                let told = |said: String| {
                    said.replace(&self.asked, &self.name)
                        .replace(&self.remote, &self.name)
                };
                GitError::Failed {
                    command: told(command),
                    stderr:  told(stderr),
                }
            },
            other => other,
        }
    }

    /// The commit `branch` is at there, none where it has no such branch. Given up on where the
    /// other side stays silent.
    pub fn tip(&self, cwd: &Path, branch: &str) -> Result<Option<String>, GitError> {
        let wanted = format!("refs/heads/{branch}");
        let out = bounded(cwd, &["ls-remote", &self.asked, &wanted]).map_err(|e| self.told(e))?;
        // the name asked for is matched at its end, so another ref may answer to it too
        Ok(out.stdout.lines().find_map(|line| {
            let (sha, name) = line.split_once('\t')?;
            (name == wanted).then(|| sha.to_string())
        }))
    }

    /// Bring the commits of `branch` there into the clone. Which commit that is is not asked here:
    /// what git writes of its last fetch is written over by any other session's.
    pub fn bring(&self, cwd: &Path, branch: &str) -> Result<(), GitError> {
        let args = [
            "fetch",
            "--quiet",
            "--no-tags",
            "--no-write-fetch-head",
            &self.asked,
            &format!("refs/heads/{branch}"),
        ];
        trimmed(cwd, &args).map(|_| ()).map_err(|e| self.told(e))
    }

    /// Push `commit` to `branch` there, without force. A failure carries both of git's streams,
    /// since a hook of the clone says why on either.
    pub fn push(&self, cwd: &Path, commit: &str, branch: &str) -> Result<(), GitError> {
        let refspec = format!("{commit}:refs/heads/{branch}");
        let out = named(cwd, &["push", "--quiet", &self.remote, &refspec], &[], None)?;
        if out.ok() {
            return Ok(());
        }
        Err(self.told(GitError::Failed {
            command: out.command_line(),
            stderr:  out.log(),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Mutation that fails it: what is before the first `@` alone taken off, or an `@` of the path
    // read as the host's.
    #[test]
    fn an_address_is_shown_without_what_its_host_is_led_by() {
        for (address, shown) in [
            ("https://me:s3cret@host/a/b.git", "https://host/a/b.git"),
            ("https://me:s3@cret@host/a", "https://host/a"),
            ("https://host/a@b", "https://host/a@b"),
            ("git@host:a/b.git", "host:a/b.git"),
            ("/srv/a@b.git", "/srv/a@b.git"),
            ("https://token@host", "https://host"),
        ] {
            assert_eq!(without_credential(address), shown);
        }
    }
}
