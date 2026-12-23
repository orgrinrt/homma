//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The entrypoints: one per event the table names, a few lines each that hand
//! git's arguments to `homma hook run <event>`, so the logic stays in the
//! binary and the file never drifts from it.
//!
//! They are written into git's own hooks directory, the common git
//! directory's `hooks/`, whatever `core.hooksPath` says, because that is the
//! one place every chain reaches: git reads it directly where the path is
//! unset, and mockspace's durable gate runs the repository's own hook there
//! after its own checks where the hook git will run for that event is
//! mockspace's. Which of those holds is decided per event, off the file under
//! the hooks path rather than off the path's spelling, and reported with the
//! install; an event nothing reaches is reported as one git will not run.

use std::fmt;
use std::path::{Path, PathBuf};

use homma_api::Hooks;

pub use super::reach_kind::Reach;
use crate::release::git::{self, GitError};
use crate::release::sh;

/// The entrypoint for one event.
pub fn script(event: &str) -> String {
    format!(
        "#!/bin/sh\n# homma writes this file; what it runs is [hooks] in homma.toml\nexec homma hook run {event} \"$@\"\n"
    )
}

/// What mockspace writes into the first lines of every hook it manages, and
/// what decides that a hook under `core.hooksPath` chains to the repository's
/// own. Spelled here rather than read from mockspace, since homma knows
/// mockspace's files and not its crates.
pub const MOCKSPACE_MARKER: &str = "# mockspace-managed";

/// One entrypoint the install wrote, and how git gets to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Written {
    pub event: String,
    pub path:  PathBuf,
    pub reach: Reach,
}

/// What an install wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    pub written: Vec<Written>,
}

impl Installed {
    /// Whether git reaches every entrypoint written.
    pub fn reached(&self) -> bool {
        self.written.iter().all(|w| w.reach.reached())
    }
}

/// Why nothing was written.
#[derive(Debug)]
pub enum HookError {
    /// A hook for that event is already there and is not this tool's.
    HookExists(PathBuf),
    /// Registering through git-shook did not go: it is not installed, it
    /// refused, or it registered less than the manifest declares. The text
    /// says which.
    Shook(String),
    Git(GitError),
    Io(std::io::Error),
}

impl fmt::Display for HookError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HookError::HookExists(p) => {
                write!(
                    f,
                    "{} is already there and is not homma's; move what it does into the hooks table \
                     by hand, or remove it, before installing",
                    p.display()
                )
            },
            HookError::Shook(why) => write!(f, "{why}"),
            HookError::Git(e) => write!(f, "{e}"),
            HookError::Io(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for HookError {}

impl From<GitError> for HookError {
    fn from(e: GitError) -> Self {
        HookError::Git(e)
    }
}

impl From<std::io::Error> for HookError {
    fn from(e: std::io::Error) -> Self {
        HookError::Io(e)
    }
}

fn git(root: &Path, args: &[&str]) -> Result<sh::Output, HookError> {
    let out = git::named(root, args, &[], None).map_err(GitError::from)?;
    if !out.ok() {
        return Err(GitError::Failed {
            command: out.command_line(),
            stderr:  out.stderr,
        }
        .into());
    }
    Ok(out)
}

/// Git's own hooks directory for `root`: the common git directory's `hooks/`,
/// which a linked worktree shares with the clone it hangs off. Never the
/// `core.hooksPath`, which is somebody else's directory.
pub fn hooks_dir(root: &Path) -> Result<PathBuf, HookError> {
    let out = git(root, &[
        "rev-parse",
        "--path-format=absolute",
        "--git-common-dir",
    ])?;
    Ok(PathBuf::from(out.stdout.trim()).join("hooks"))
}

/// The `core.hooksPath` in effect at `root`, read as the directory it names, or
/// `None` where git reads its own directory. Git reads the value as a path, so a
/// leading `~/` or `~name/` is a home by its own rule, and a name it cannot
/// resolve is its error. A relative value is taken against `root`; the longest ancestor that exists is resolved through links and the
/// rest kept after it, so a directory not made yet reads inside the directory
/// it will be made in, and a path through a link to the clone is the path
/// git's common directory spells.
///
/// A `..` after a directory that is not there and a link that points nowhere
/// resolve to nothing, so the path from there on is kept as written.
pub fn hooks_path(root: &Path) -> Result<Option<PathBuf>, HookError> {
    let args = ["config", "--type=path", "--get", "core.hooksPath"];
    let out = git::named(root, &args, &[], None).map_err(GitError::from)?;
    // 1 is git's answer for a key that is not set; any other failure is an error
    if out.status == Some(1) {
        return Ok(None);
    }
    if !out.ok() {
        return Err(GitError::Failed {
            command: out.command_line(),
            stderr:  out.stderr,
        }
        .into());
    }
    let configured = out.stdout.trim_end_matches('\n');
    if configured.is_empty() {
        return Ok(None);
    }
    let p = PathBuf::from(configured);
    Ok(Some(resolved(&if p.is_absolute() {
        p
    } else {
        root.join(p)
    })))
}

/// `path` with its longest existing ancestor resolved through links and what
/// follows that ancestor kept as written. A path with no ancestor that can be
/// resolved is returned as it is.
fn resolved(path: &Path) -> PathBuf {
    let mut rest = Vec::new();
    let mut at = path;
    loop {
        if let Ok(real) = at.canonicalize() {
            return rest.iter().rev().fold(real, |p, part| p.join(part));
        }
        match (at.parent(), at.file_name()) {
            (Some(parent), Some(name)) => {
                rest.push(name);
                at = parent;
            },
            _ => return path.to_path_buf(),
        }
    }
}

/// The common git directory, absolute, which a linked worktree shares with the
/// clone it hangs off.
pub(super) fn common_dir(root: &Path) -> Result<PathBuf, HookError> {
    let out = git(root, &[
        "rev-parse",
        "--path-format=absolute",
        "--git-common-dir",
    ])?;
    Ok(PathBuf::from(out.stdout.trim()))
}

/// What git's own hooks directory holds for `event`: `Direct` where the file is
/// exactly the text homma writes, which is what git runs with no hooks path and
/// what mockspace's gate chains to, `NotInstalled` where there is none, and
/// `Other` where it is somebody else's.
fn own_entrypoint(root: &Path, event: &str) -> Result<Reach, HookError> {
    let file = hooks_dir(root)?.join(event);
    Ok(match std::fs::read(&file) {
        Ok(bytes) if bytes == script(event).as_bytes() => Reach::Direct,
        Ok(_) => Reach::Other(file),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Reach::NotInstalled(file),
        Err(_) => Reach::Other(file),
    })
}

/// How git reaches `root`'s own entrypoint for `event`: directly with no
/// hooks path, through git-shook's dispatcher, where homma is reached as a
/// registered entry or not at all, else through whatever sits at
/// `<hooksPath>/<event>`, which is mockspace's and chains where its first
/// lines say so.
pub fn reach(root: &Path, event: &str) -> Result<Reach, HookError> {
    let Some(dir) = hooks_path(root)? else {
        // git reads its own directory, and reaches the entrypoint only if one is
        // there: counting it reached from the absence of a hooks path alone made
        // `hook doctor` pass in a repository where nothing was ever installed
        return own_entrypoint(root, event);
    };
    if dir == super::shook::hooks_dir(root)? {
        return super::shook::reach(root, event);
    }
    let file = dir.join(event);
    match std::fs::read(&file) {
        Ok(bytes) => {
            let head: String =
                String::from_utf8_lossy(&bytes[.. bytes.len().min(512)]).into_owned();
            if head.lines().take(4).any(|l| l.contains(MOCKSPACE_MARKER)) {
                // the gate chains to git's own directory and to nothing else,
                // so it reaches the entrypoint only where that holds it
                match own_entrypoint(root, event)? {
                    Reach::Direct => Ok(Reach::Chained(file)),
                    unreached => Ok(unreached),
                }
            } else {
                Ok(Reach::Foreign(file))
            }
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Reach::Missing(file)),
        // a file this user cannot read is somebody's and not mockspace's
        Err(_) => Ok(Reach::Foreign(file)),
    }
}

/// Install the table: registered with git-shook where `core.hooksPath` is its
/// dispatcher directory, else one entrypoint per event. Nothing forces the
/// first: moving `core.hooksPath` onto git-shook's directory from a repository
/// where another tool holds it is that tool's key to give up and not this one's.
pub fn install(root: &Path, hooks: &Hooks) -> Result<Installed, HookError> {
    install_on(root, hooks, None)
}

/// [`install`], with `on_path` at the front of the `PATH` git-shook is looked
/// up on where it is not on the caller's. The routing is here so a test can
/// reach it with a stand-in for git-shook.
pub(crate) fn install_on(
    root: &Path,
    hooks: &Hooks,
    on_path: Option<&Path>,
) -> Result<Installed, HookError> {
    let shook_path = hooks_path(root)?.is_some_and(|p| {
        super::shook::hooks_dir(root)
            .map(|d| d == p)
            .unwrap_or(false)
    });
    if shook_path {
        return super::shook::install_with(root, hooks, on_path);
    }
    install_entrypoints(root, hooks)
}

/// Write one entrypoint per event the table names, or refuse and say why.
/// Every event is checked before any is written, so no refusal leaves a
/// partial install.
fn install_entrypoints(root: &Path, hooks: &Hooks) -> Result<Installed, HookError> {
    let dir = hooks_dir(root)?;
    let events: Vec<&str> = hooks.events().collect();
    // anything at a path that is not this tool's text is somebody's hook, a
    // compiled one or one this user cannot read included; only an absent file
    // or this tool's own falls through to the write
    for event in &events {
        let path = dir.join(event);
        match std::fs::read(&path) {
            Ok(bytes) if bytes == script(event).as_bytes() => {},
            Ok(_) => return Err(HookError::HookExists(path)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {},
            Err(_) => return Err(HookError::HookExists(path)),
        }
    }
    std::fs::create_dir_all(&dir)?;
    let mut written = Vec::new();
    for event in &events {
        let path = dir.join(event);
        std::fs::write(&path, script(event))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))?;
        }
        written.push(Written {
            event: (*event).to_string(),
            path,
            reach: reach(root, event)?,
        });
    }
    Ok(Installed {
        written,
    })
}

/// Whether the entrypoint for `event` at `root` is the one this module writes.
pub fn is_installed(root: &Path, event: &str) -> Result<bool, HookError> {
    let dir = hooks_dir(root)?;
    Ok(std::fs::read_to_string(dir.join(event))
        .map(|s| s == script(event))
        .unwrap_or(false))
}

#[cfg(test)]
mod path_tests;
#[cfg(test)]
mod tests;
