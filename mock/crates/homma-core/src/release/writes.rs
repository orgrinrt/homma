//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The writes a release makes on its forge, the annotated tag on the release
//! commit, the release on that tag, and the release pull request that lands a
//! push of the release line the forge refused, as one contract with an
//! implementation for each way they reach the forge.

use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use homma_api::Version;

use super::gate::Runner;
use super::git;
use super::run::ReleaseError;
use crate::forge::{Forge, ReleaseBody};

/// The forge writes of steps 5 to 7. The run holds one of these and never
/// asks which way the writes go.
pub trait ReleaseForge {
    /// The annotated tag `tag` on `sha`, with `message`, made on the remote.
    fn tag(&self, root: &Path, tag: &str, sha: &str, message: &str) -> Result<(), ReleaseError>;

    /// The forge release of `version` on `tag`, with `body` as its notes. It is a pre-release
    /// where the version has a pre-release part.
    fn release(
        &self,
        root: &Path,
        tag: &str,
        version: &Version,
        body: &str,
    ) -> Result<(), ReleaseError>;

    /// A pull request: `head` landed into `base` by a merge commit at `sha`,
    /// `title` its subject and no body, never a squash. The open one from
    /// `head` into `base` is taken where there is one. It is the release's,
    /// the trunk into the release line, and the bump's into the trunk where the
    /// trunk refuses the push; it returns once the forge has merged it.
    fn land(
        &self,
        root: &Path,
        head: &str,
        base: &str,
        title: &str,
        sha: &str,
    ) -> Result<(), ReleaseError>;

    /// The branch `branch` deleted on the remote, which holds it at `head`:
    /// what a landed pull request leaves behind.
    fn drop_branch(&self, root: &Path, branch: &str, head: &str) -> Result<(), ReleaseError>;

    /// The file at `file` put on the forge release of `tag` under its own
    /// name. A release already holding a file of that name has it made
    /// already, as a release that exists is.
    fn attach(&self, root: &Path, tag: &str, file: &Path) -> Result<(), ReleaseError>;

    /// What the forge holds on `tag`, for a run that finishes a release. A way to the forge that
    /// cannot ask, the workspace's route among them, says it does not know, and the run then makes
    /// the release and attaches each file, each of which that way takes as made already.
    fn on_forge(&self, _root: &Path, _tag: &str) -> Result<OnForge, ReleaseError> {
        Ok(OnForge::Unknown)
    }
}

/// What a forge holds on a tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OnForge {
    /// The way to the forge cannot ask.
    Unknown,
    /// No release is on the tag.
    NoRelease,
    /// A release is on the tag, holding files of these names.
    Files(Vec<String>),
}

/// Git tags in the clone and pushes the tag to `remote`; the forge client
/// makes the release on `owner`/`name`.
pub struct ByClient<'a> {
    pub forge:  &'a dyn Forge,
    pub owner:  &'a str,
    pub name:   &'a str,
    pub remote: &'a str,
}

impl ReleaseForge for ByClient<'_> {
    fn tag(&self, root: &Path, tag: &str, sha: &str, message: &str) -> Result<(), ReleaseError> {
        git::tag_annotated(root, tag, sha, message)?;
        git::push(root, self.remote, &format!("refs/tags/{tag}"), false)?;
        Ok(())
    }

    fn release(
        &self,
        _root: &Path,
        tag: &str,
        version: &Version,
        body: &str,
    ) -> Result<(), ReleaseError> {
        let release = ReleaseBody::new(tag, version, body);
        self.forge.create_release(self.owner, self.name, &release)?;
        Ok(())
    }

    /// The client opens no pull request: that is the route's, so a push the
    /// forge refused stays refused, named.
    fn land(
        &self,
        _root: &Path,
        _head: &str,
        base: &str,
        _title: &str,
        _sha: &str,
    ) -> Result<(), ReleaseError> {
        Err(ReleaseError::NoPullRequest(base.to_string()))
    }

    /// The deletion pushed, leased on `head`, for the branch a refused landing
    /// left; one the remote will not delete, or holds at another commit, is the
    /// error it was.
    fn drop_branch(&self, root: &Path, branch: &str, head: &str) -> Result<(), ReleaseError> {
        git::delete_branch(root, self.remote, branch, head)?;
        Ok(())
    }

    /// The file's bytes read and uploaded through the forge client under the
    /// file's own name.
    fn attach(&self, _root: &Path, tag: &str, file: &Path) -> Result<(), ReleaseError> {
        let bytes = std::fs::read(file)?;
        let name = file
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.forge
            .attach_asset(self.owner, self.name, tag, &name, &bytes)?;
        Ok(())
    }

    /// The release of the tag asked of the forge client.
    fn on_forge(&self, _root: &Path, tag: &str) -> Result<OnForge, ReleaseError> {
        Ok(
            match self.forge.release_files(self.owner, self.name, tag)? {
                Some(files) => OnForge::Files(files),
                None => OnForge::NoRelease,
            },
        )
    }
}

/// The workspace's `forge_route`, absolute, asked for both writes through
/// the release's runner. It reaches GitHub alone, and reads the repo from the
/// clone's origin.
pub struct ByRoute<'a> {
    pub route:  &'a Path,
    pub runner: &'a dyn Runner,
}

/// The body of a forge release as a file, taken away when this is dropped: an argument or a variable
/// is bounded by the kernel and not by what a forge takes. It lies in the clone's git directory, so
/// no status lists it.
struct BodyFile(PathBuf);

impl BodyFile {
    /// `body` in a new file of the clone at `root`. One already there is refused, a link among them,
    /// and never written through.
    fn write(root: &Path, body: &str) -> Result<Self, ReleaseError> {
        let name = format!("homma-release-body-{}", std::process::id());
        let at = git::git_dir(root)?.join(name);
        let named =
            |e: std::io::Error| std::io::Error::new(e.kind(), format!("{}: {e}", at.display()));
        let mut file = File::create_new(&at).map_err(named)?;
        let held = Self(at.clone());
        file.write_all(body.as_bytes()).map_err(named)?;
        Ok(held)
    }
}

impl Drop for BodyFile {
    fn drop(&mut self) {
        // one left behind is a stale file in the git directory and no failure of the release
        let _ = std::fs::remove_file(&self.0);
    }
}

impl ByRoute<'_> {
    /// One write asked of the route, in the repo's root. The route tries each
    /// way the machine has and is silent when one worked; where every one
    /// failed its one line is the error.
    fn ask(&self, root: &Path, args: &[&str]) -> Result<(), ReleaseError> {
        let out = self
            .runner
            .run(root, &self.route.to_string_lossy(), args, &[])
            .map_err(|e| ReleaseError::Route(e.to_string()))?;
        if out.ok() {
            return Ok(());
        }
        let said = out.log();
        Err(ReleaseError::Route(if said.trim().is_empty() {
            out.command_line()
        } else {
            said.trim().to_string()
        }))
    }
}

impl ReleaseForge for ByRoute<'_> {
    fn tag(&self, root: &Path, tag: &str, sha: &str, message: &str) -> Result<(), ReleaseError> {
        let at = root.to_string_lossy();
        self.ask(root, &["tag", &at, tag, sha, message])
    }

    /// The route reads off the tag whether the release is a pre-release, so it is handed no version.
    fn release(
        &self,
        root: &Path,
        tag: &str,
        _version: &Version,
        body: &str,
    ) -> Result<(), ReleaseError> {
        let at = root.to_string_lossy();
        let file = BodyFile::write(root, body)?;
        self.ask(root, &["release", &at, tag, &file.0.to_string_lossy()])
    }

    fn land(
        &self,
        root: &Path,
        head: &str,
        base: &str,
        title: &str,
        sha: &str,
    ) -> Result<(), ReleaseError> {
        let at = root.to_string_lossy();
        self.ask(root, &["pr", &at, head, base, title, "merge", sha])
    }

    /// The route queues a deletion the forge refuses for the workspace's sweep,
    /// and says so on a line of its own, which is no failure.
    fn drop_branch(&self, root: &Path, branch: &str, head: &str) -> Result<(), ReleaseError> {
        let at = root.to_string_lossy();
        self.ask(root, &["delete-branch", &at, branch, head])
    }

    fn attach(&self, root: &Path, tag: &str, file: &Path) -> Result<(), ReleaseError> {
        let at = root.to_string_lossy();
        self.ask(root, &["attach", &at, tag, &file.to_string_lossy()])
    }
}
