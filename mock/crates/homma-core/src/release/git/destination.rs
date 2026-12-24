//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! Where a branch is pushed, and what is asked of that repository.
//!
//! An address may hold a credential, so nothing said of a push or a read names one: the remote's
//! name stands for it.

use std::path::Path;

use super::paths::fields;
use super::remote::bounded;
use super::{GitError, named, trimmed};

/// What a push does about the submodules of what it pushes, none of which it ever pushes itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Submodules {
    /// Where the person's settings have git look at them, in whatever way, it checks that the clone
    /// of each knows a branch of a remote that holds the commit named.
    Checked,
    /// Nothing, whatever those settings say.
    PassedOver,
}

impl Submodules {
    /// The argument that has a push from `cwd` do so.
    pub(super) fn argument(self, cwd: &Path) -> Result<&'static str, GitError> {
        const NONE: &str = "--recurse-submodules=no";
        if self == Submodules::PassedOver {
            return Ok(NONE);
        }
        let looks = last_of(cwd, LOOKS)?.is_some_and(|how| {
            // the words git reads as off for either
            let how = how.map(|how| how.to_ascii_lowercase());
            !matches!(how.as_deref(), Some("no" | "false" | "off" | "0" | ""))
        });
        Ok(if looks { "--recurse-submodules=check" } else { NONE })
    }
}

/// The two settings by which a push looks at submodules, of which git goes by the one it reads last.
const LOOKS: &str = r"^(push\.recursesubmodules|submodule\.recurse)$";

/// The repository a branch is pushed to.
#[derive(Clone, PartialEq, Eq)]
pub struct PushedTo {
    /// What it is called in what is said.
    name:      String,
    /// What a push names.
    remote:    String,
    /// What a read names: the remote, or the address a push to it goes to where that is another
    /// than it is fetched from.
    asked:     String,
    /// Every address it has, the longest first, none of which is ever said.
    addresses: Vec<String>,
}

/// The value git's settings at `cwd` give `key`, none where they give none.
fn setting(cwd: &Path, key: &str) -> Result<Option<String>, GitError> {
    asked(cwd, &["config", "--get", key])
}

/// The setting `key` read as one that is on or off, none where git's settings at `cwd` give none.
fn flag(cwd: &Path, key: &str) -> Result<Option<bool>, GitError> {
    Ok(asked(cwd, &["config", "--type=bool", "--get", key])?.map(|is| is == "true"))
}

/// The value of the last of git's settings at `cwd` whose name `names`, a pattern, matches, whichever
/// it is, and none where there is none. One written with no value, which git reads as on, has none
/// inside.
fn last_of(cwd: &Path, names: &str) -> Result<Option<Option<String>>, GitError> {
    let all = asked(cwd, &["config", "-z", "--get-regexp", names])?.unwrap_or_default();
    // a name, a line break and the value, which may hold more of them
    Ok(fields(&all)
        .last()
        .map(|one| one.split_once('\n').map(|(_, value)| value.to_string())))
}

fn asked(cwd: &Path, args: &[&str]) -> Result<Option<String>, GitError> {
    let out = named(cwd, args, &[], None)?;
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

/// `words` with each address in them that has a scheme said without its credential.
fn without_credentials(words: &str) -> String {
    let mut said = String::new();
    let mut rest = words;
    while let Some(at) = rest.find("://") {
        let host = at + "://".len();
        let ends = rest[host ..]
            .find(|c: char| c == '/' || c.is_whitespace())
            .map_or(rest.len(), |n| host + n);
        let from = rest[host .. ends].rfind('@').map_or(host, |n| host + n + 1);
        said.push_str(&rest[.. host]);
        said.push_str(&rest[from .. ends]);
        rest = &rest[ends ..];
    }
    said.push_str(rest);
    said
}

impl PushedTo {
    /// Where git pushes `branch`, by the settings it reads for that, in its order; where they name
    /// none or the clone itself, `origin`, and where there is no `origin` the only remote there is.
    ///
    /// # Errors
    /// The clone has no such remote; a push to it goes to more than one address, of which one says
    /// nothing of the others; or it is set as a mirror, which git pushes whole or not at all.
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
        Self::named(cwd, &remote)
    }

    /// The remote `remote`, or the address it is, whatever branch is pushed there.
    ///
    /// # Errors
    /// As for [`PushedTo::of`].
    pub fn named(cwd: &Path, remote: &str) -> Result<Self, GitError> {
        let remote = remote.to_string();
        let remotes = trimmed(cwd, &["remote"])?;
        // a branch may name an address in the place of a remote, and a remote may be named by one
        let by_address = remote.contains([':', '/']);
        let name = if by_address { without_credential(&remote) } else { remote.clone() };
        if !remotes.lines().any(|name| name == remote) {
            return if by_address {
                Ok(Self {
                    name,
                    asked: remote.clone(),
                    addresses: vec![remote.clone()],
                    remote,
                })
            } else {
                Err(GitError::Missing(format!("a remote named `{remote}`")))
            };
        }
        let of = |how: &[&str]| -> Result<Vec<String>, GitError> {
            let args: Vec<&str> = ["remote", "get-url"]
                .iter()
                .chain(how)
                .copied()
                .chain([remote.as_str()])
                .collect();
            Ok(trimmed(cwd, &args)?.lines().map(str::to_string).collect())
        };
        let fetched_from = of(&["--all"])?;
        let pushed_to = of(&["--push", "--all"])?;
        let [address] = pushed_to.as_slice() else {
            return Err(GitError::Unpushable(format!(
                "`{name}` has {} push addresses, and what one of them takes says nothing of the others; leave it one, and give each of the others a remote of its own",
                pushed_to.len()
            )));
        };
        if flag(cwd, &format!("remote.{remote}.mirror"))? == Some(true) {
            return Err(GitError::Unpushable(format!(
                "`{name}` is set as a mirror, which git pushes whole or not at all, so no single ref goes there; push to a remote that is none"
            )));
        }
        let asked = if fetched_from.first() == Some(address) {
            remote.clone()
        } else {
            address.clone()
        };
        let mut addresses = [fetched_from, pushed_to.clone()].concat();
        if by_address {
            addresses.push(remote.clone());
        }
        addresses.sort_by_key(|address| std::cmp::Reverse(address.len()));
        Ok(Self {
            name,
            remote,
            asked,
            addresses,
        })
    }

    /// What it is called.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// `e` with the name in the place of every address, and no credential in any other.
    fn told(&self, e: GitError) -> GitError {
        let told = |mut said: String| {
            for address in &self.addresses {
                said = said.replace(address, &self.name);
            }
            without_credentials(&said)
        };
        match e {
            GitError::Failed {
                command,
                stderr,
            } => {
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

    /// Push `commit` to `branch` there, without force and no tag with it, `submodules` looked at as
    /// said. A failure carries both of git's streams, since a hook of the clone says why on either.
    pub fn push(
        &self,
        cwd: &Path,
        commit: &str,
        branch: &str,
        submodules: Submodules,
    ) -> Result<(), GitError> {
        let refspec = format!("{commit}:refs/heads/{branch}");
        let args = [
            "push",
            "--quiet",
            "--no-follow-tags",
            submodules.argument(cwd)?,
            &self.remote,
            &refspec,
        ];
        let out = named(cwd, &args, &[], None)?;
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

    // Mutation that fails it: the first address of the words alone looked at, or one with none cut.
    #[test]
    fn no_address_in_a_line_keeps_what_its_host_is_led_by() {
        assert_eq!(
            without_credentials("to https://a:b@h/x and ssh://c@k, not http://h/d@e or f@g\n"),
            "to https://h/x and ssh://k, not http://h/d@e or f@g\n"
        );
    }
}
