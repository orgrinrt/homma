//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A release's tag, fetched alone into a scratch repository that is removed when it is done with,
//! whichever way the call ended.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::release::git::{self, GitError};

/// What a tag holds of what the verb reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Fetched {
    /// The commit the tag names, peeled through the tag object where it is annotated.
    pub commit:  String,
    /// The tag's whole message where it is annotated, and none where it is not.
    pub message: Option<String>,
}

/// A directory made under a parent for one fetch, removed when it goes out of scope.
struct Scratch {
    dir: PathBuf,
}

impl Scratch {
    fn under(parent: &Path) -> std::io::Result<Scratch> {
        static MADE: AtomicUsize = AtomicUsize::new(0);
        let dir = parent.join(format!(
            "engine-pin-{}-{}",
            std::process::id(),
            MADE.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&dir)?;
        Ok(Scratch {
            dir,
        })
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // a directory that cannot be removed is left to the system's own clearing of its
        // temporary directory, and there is nobody to tell
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// `text` as the one line a refusal carries: the last line git said, or the whole of it.
fn one_line(text: &str) -> String {
    let text = text.trim();
    text.lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or(text)
        .trim()
        .to_owned()
}

/// What a git call that did not go says, as one line.
fn why(e: &GitError) -> String {
    match e {
        GitError::Failed {
            stderr,
            ..
        } => one_line(stderr),
        other => one_line(&other.to_string()),
    }
}

/// The tag `tag` of the repository at `url`, fetched alone into a scratch repository under
/// `parent`, read, and the scratch repository removed. The refusal is what git said, in one line.
pub(super) fn fetch(parent: &Path, url: &str, tag: &str) -> Result<Fetched, String> {
    let scratch = Scratch::under(parent).map_err(|e| format!("no scratch repository: {e}"))?;
    let dir = scratch.dir.as_path();
    git::bounded(dir, &["init", "--quiet"]).map_err(|e| why(&e))?;
    let refspec = format!("+refs/tags/{tag}:refs/tags/{tag}");
    git::bounded(dir, &[
        "fetch",
        "--quiet",
        "--no-tags",
        "--depth=1",
        "--",
        url,
        &refspec,
    ])
    .map_err(|e| why(&e))?;
    let name = format!("refs/tags/{tag}");
    let commit = git::sha(dir, &name).map_err(|e| why(&e))?;
    let annotated = git::tag_is_annotated(dir, &name).map_err(|e| why(&e))?;
    let message = if annotated {
        let contents = git::trimmed(dir, &["for-each-ref", "--format=%(contents)", &name])
            .map_err(|e| why(&e))?;
        Some(contents)
    } else {
        None
    };
    Ok(Fetched {
        commit,
        message,
    })
}
