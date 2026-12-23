//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Where what a model made of a file is kept: in the content repository where the file's bytes are
//! committed, in the clone for any other.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result, anyhow};
use homma_api::{AbsPath, AskConfig, Denied, Root, Workspace};
use homma_core::Config;
use homma_core::release::git;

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
    denied: Denied,
}

impl Stores {
    /// The places for the file at `path` in the workspace at `root`, the clone's swept by the
    /// numbers of `[ask]`.
    ///
    /// # Errors
    /// `[ask]` does not read, or the places homma never writes are not known.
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
        let at = AbsPath::new(root.clone()).map_err(|e| anyhow!("{e}"))?;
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
                denied: Denied::for_the_workspace(ws, &at)?,
                dir:    ws.paths.summaries.as_path().to_path_buf(),
                root:   root.clone(),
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
        if let Some(text) = first_of(&self.content.root.join(&self.content.dir), entry) {
            return Some(Found {
                text,
                not_kept: None,
            });
        }
        let found = first_of(self.clone.as_ref().ok()?, entry)?;
        let not_kept = if self.is_committed(text) {
            self.content.keep(entry, &found).err()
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
            return self.content.keep(entry, made);
        }
        let dir = self.clone.as_ref().map_err(|why| first_line(why))?;
        kept::write(dir, &entry.name(made), made).map_err(|why| first_line(&why))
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
        let file = self.file.canonicalize().ok()?;
        let (dir, name) = (file.parent()?, file.file_name()?.to_str()?);
        let asked = |args: &[&str], stdin: Option<&str>| {
            let out = git::named(dir, args, &[], stdin).ok()?;
            out.ok()
                .then(|| out.stdout.trim_end_matches('\n').to_string())
        };
        let top = asked(&["rev-parse", "--show-toplevel"], None)?;
        let top = Path::new(&top).canonicalize().ok()?;
        if !self
            .held_in
            .iter()
            .any(|held| top_of(held).is_some_and(|held| held == top))
        {
            return Some(false);
        }
        let committed = asked(
            &["rev-parse", "--verify", "--quiet", &format!("HEAD:./{name}")],
            None,
        )?;
        Some(asked(&["hash-object", "--no-filters", "--stdin"], Some(text))? == committed)
    }
}

/// The top of the work tree `dir` is in, resolved.
fn top_of(dir: &Path) -> Option<PathBuf> {
    let out = git::named(dir, &["rev-parse", "--show-toplevel"], &[], None).ok()?;
    if !out.ok() {
        return None;
    }
    Path::new(out.stdout.trim_end_matches('\n'))
        .canonicalize()
        .ok()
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
        let at = |path: PathBuf| AbsPath::new(path).map_err(|e| said(&e));
        let root = Root::new(&at(self.root.clone())?, self.denied.clone()).map_err(|e| said(&e))?;
        let contained = root.contain(&at(dir.clone())?).map_err(|e| said(&e))?;
        root.create_dir_all(&contained).map_err(|e| said(&e))?;
        let file = root.contain(&at(dir.join(name))?).map_err(|e| said(&e))?;
        root.write(&file, text).map_err(|e| said(&e))
    }
}

/// The first by name of the entries of `dir` that are `entry` and hold the text their name says, so
/// one half written or merged by hand is passed over.
pub fn first_of(dir: &Path, entry: &Kept) -> Option<String> {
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
        (entry.name(&text) == name).then(|| kept::read(&path).unwrap_or(text))
    })
}

fn first_line(why: &str) -> String {
    why.lines().next().unwrap_or_default().to_string()
}
