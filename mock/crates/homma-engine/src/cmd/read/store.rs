//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Where what a model made of a file is kept: in the content repository where the file's bytes are
//! committed, in the clone for any other.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result};
use homma_api::{AbsPath, AskConfig, Denied, Root, Workspace};
use homma_core::Config;
use homma_core::release::git::{self, work_tree};

use crate::cmd::summary::version_of;
use crate::cmd::util::{homma_dir, kept, resolve_local_path};

/// What names an entry, less the digest of its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    pub kind: &'static str,
    /// The digest of the file's bytes and of everything that shapes what is made of them.
    pub key:  String,
}

impl Kept {
    /// The name of the entry that holds `text`.
    fn name(&self, text: &str) -> String {
        format!("{}{}.md", self.stem(), version_of(&[text]))
    }

    fn stem(&self) -> String {
        format!("{}-{}-", self.kind, self.key)
    }
}

/// An entry found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub text:     String,
    /// Why it could not be kept with the content, where it belongs there and was found in the clone.
    pub not_kept: Option<String>,
}

/// The two places, for one file.
pub struct Stores {
    /// The directory of the content repository, relative to its root.
    content:   Content,
    /// The directory of the clone, or why there is none.
    clone:     Result<PathBuf, String>,
    /// The file, and the repositories whose committed bytes are kept with the content.
    file:      PathBuf,
    held_in:   Vec<PathBuf>,
    committed: Option<bool>,
}

struct Content {
    root:   PathBuf,
    dir:    PathBuf,
    /// The places homma never writes, or why they are not known, which leaves nothing to write by.
    denied: Result<Denied, String>,
}

impl Stores {
    /// The places for the file at `path` in the workspace at `root`, the clone's swept by the
    /// numbers of `[ask]`.
    ///
    /// # Errors
    /// `[ask]` does not read.
    pub fn of(
        root: &Path,
        cfg: &Config,
        ws: &Workspace,
        members: bool,
        path: &Path,
    ) -> Result<Self> {
        let ask: AskConfig = match &cfg.ask {
            Some(table) => table.clone().try_into().context("reading `[ask]`")?,
            None => AskConfig::default(),
        };
        let root = std::path::absolute(root).context("finding the workspace root")?;
        let denied = AbsPath::new(root.clone())
            .map_err(|e| e.to_string())
            .and_then(|at| Denied::for_the_workspace(ws, &at).map_err(|e| e.to_string()));
        let clone = homma_dir(&root, "read");
        if let Ok(dir) = &clone {
            kept::sweep(
                [dir.clone()],
                SystemTime::now(),
                Duration::from_secs(ask.cache_expire_hours.saturating_mul(3600)),
                ask.cache_max_bytes,
            );
        }
        let named = cfg
            .repos
            .values()
            .filter(|_| members)
            .map(|entry| resolve_local_path(&cfg.workspace.path, &entry.local_path));
        Ok(Self {
            content: Content {
                denied,
                dir: ws.paths.summaries.as_path().to_path_buf(),
                root: root.clone(),
            },
            clone,
            file: path.to_path_buf(),
            held_in: std::iter::once(root).chain(named).collect(),
            committed: None,
        })
    }

    /// What is kept as `entry` of `text`, the content repository's first. One the clone alone has is
    /// kept with the content too, where the bytes are committed by now.
    pub fn get(&mut self, entry: &Kept, text: &str) -> Option<Found> {
        if let Some((_, text)) = first_of(&self.content.root.join(&self.content.dir), entry) {
            return Some(Found {
                text,
                not_kept: None,
            });
        }
        let (path, found) = first_of(self.clone.as_ref().ok()?, entry)?;
        // Read again for its stamp, by which the clone is swept; the content is not.
        let found = kept::read(&path).unwrap_or(found);
        let not_kept = if self.is_committed(text) {
            self.keep_with_content(entry, &found).err()
        } else {
            None
        };
        Some(Found {
            text: found,
            not_kept,
        })
    }

    /// Keep `made` of `text` as `entry`, in the place its bytes give.
    ///
    /// # Errors
    /// Why it could not be written, in a line.
    pub fn keep(&mut self, entry: &Kept, text: &str, made: &str) -> Result<(), String> {
        if self.is_committed(text) {
            return self.keep_with_content(entry, made);
        }
        let dir = self.clone.as_ref().map_err(|why| first_line(why))?;
        kept::write(dir, &entry.name(made), made).map_err(|why| first_line(&why))
    }

    /// [`Content::keep`] one run at a time: the way homma writes a file gives the unfinished one a single
    /// name, which two runs at once would take from each other. The lock is the system's on an open
    /// file of the clone, so it ends with the run that holds it.
    fn keep_with_content(&self, entry: &Kept, text: &str) -> Result<(), String> {
        let dir = self.clone.as_ref().map_err(|why| first_line(why))?;
        let path = dir.with_extension("lock");
        let said = |e: std::io::Error| format!("{}: {e}", path.display());
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(said)?;
        }
        let lock = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .map_err(said)?;
        lock.lock().map_err(said)?;
        self.content.keep(entry, text)
    }

    /// Whether `text`, the bytes that were read, is what `HEAD` holds where the file resolves to, in
    /// one of the repositories. Asked of the bytes and not of the path: git tracks a link whatever it
    /// leads to, and a file with an edit nobody has committed.
    fn is_committed(&mut self, text: &str) -> bool {
        if let Some(known) = self.committed {
            return known;
        }
        let known = self.holds(text).unwrap_or(false);
        self.committed = Some(known);
        known
    }

    fn holds(&self, text: &str) -> Option<bool> {
        // Where the root is in no repository there is no content for a clone to carry.
        if self.clone.is_err() {
            return Some(false);
        }
        let file = self.file.canonicalize().ok()?;
        let (dir, name) = (file.parent()?, file.file_name()?.to_str()?);
        // The repository that answers for the file, and not only the directory it says is its top.
        let tree = work_tree::locate(dir).ok()??;
        let held = self.held_in.iter().any(|held| {
            held.canonicalize().is_ok_and(|held| file.starts_with(held))
                && work_tree::locate(held).is_ok_and(|held| held.as_ref() == Some(&tree))
        });
        if !held {
            return Some(false);
        }
        let asked = |args: &[&str], stdin: Option<&str>| {
            let out = git::named(dir, args, &[], stdin).ok()?;
            out.ok().then(|| out.stdout.trim().to_string())
        };
        let committed = asked(
            &["rev-parse", "--verify", "--quiet", &format!("HEAD:./{name}")],
            None,
        )?;
        Some(asked(&["hash-object", "--no-filters", "--stdin"], Some(text))? == committed)
    }
}

impl Content {
    /// Write `text` as `entry`, by the one way homma writes a file. One that is there stands.
    fn keep(&self, entry: &Kept, text: &str) -> Result<(), String> {
        let said = |e: &dyn std::fmt::Display| first_line(&e.to_string());
        let dir = self.root.join(&self.dir);
        let name = entry.name(text);
        if std::fs::read_to_string(dir.join(&name)).is_ok_and(|held| held == text) {
            return Ok(());
        }
        let denied = self.denied.clone().map_err(|why| first_line(&why))?;
        let at = |path: PathBuf| AbsPath::new(path).map_err(|e| said(&e));
        let root = Root::new(&at(self.root.clone())?, denied).map_err(|e| said(&e))?;
        let contained = root.contain(&at(dir.clone())?).map_err(|e| said(&e))?;
        root.create_dir_all(&contained).map_err(|e| said(&e))?;
        let file = root.contain(&at(dir.join(&name))?).map_err(|e| said(&e))?;
        root.write(&file, text).map_err(|e| said(&e))
    }
}

/// The first by name of the entries of `dir` that are `entry` and hold the text their name says, so
/// one half written or merged by hand is passed over.
pub fn first_of(dir: &Path, entry: &Kept) -> Option<(PathBuf, String)> {
    let stem = entry.stem();
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter_map(|found| found.file_name().into_string().ok())
        .filter(|name| name.starts_with(&stem))
        .collect();
    names.sort_unstable();
    names.into_iter().find_map(|name| {
        let path = dir.join(&name);
        let text = std::fs::read_to_string(&path).ok()?;
        (entry.name(&text) == name).then_some((path, text))
    })
}

fn first_line(why: &str) -> String {
    why.lines().next().unwrap_or_default().to_string()
}
