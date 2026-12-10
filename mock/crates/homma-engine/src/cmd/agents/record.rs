//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The generation record of a tree: what the generation of the agent files last saw and wrote, in
//! the tree's own git directory.
//!
//! It holds, for each file the generation read to know which files there are, its size, its
//! modification time and its inode; for each directory whose entries decide which files those
//! are, the names it lists; for each template a file was made from, the same of the template; for
//! each file written, the same of it and the digest of its bytes; and, as one entry, the revision
//! of the engine that wrote it. A file whose modification time is not older than the record's own
//! write is taken as possibly changed, as git takes an entry not older than its index.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result, anyhow};
use homma_api::{AbsPath, Denied, Root};
use serde::{Deserialize, Serialize};

/// Where the record lies under the tree's git directory, beside the other records of homma's.
pub(crate) const RECORD: &str = "homma/generated.toml";

/// A file as last seen: its size, its modification time and its inode.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Stat {
    size:  u64,
    sec:   i64,
    nsec:  i64,
    inode: u64,
}

impl Stat {
    /// The file `path` as it is now, none where it cannot be read.
    pub(crate) fn of(path: &Path) -> Option<Self> {
        let meta = std::fs::metadata(path).ok()?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            Some(Self {
                size:  meta.len(),
                sec:   meta.mtime(),
                nsec:  meta.mtime_nsec(),
                inode: meta.ino(),
            })
        }
        #[cfg(not(unix))]
        {
            let since = meta
                .modified()
                .ok()?
                .duration_since(std::time::UNIX_EPOCH)
                .ok()?;
            Some(Self {
                size:  meta.len(),
                sec:   i64::try_from(since.as_secs()).ok()?,
                nsec:  i64::from(since.subsec_nanos()),
                inode: 0,
            })
        }
    }

    /// Whether the file was modified at or after `than`, the time of the record's own write: its
    /// bytes may have changed within the same tick of the clock with nothing here to show it.
    pub(crate) fn not_older_than(&self, than: &Self) -> bool {
        (self.sec, self.nsec) >= (than.sec, than.nsec)
    }
}

/// A file the generation wrote: the template it was made from, the file as last seen and the
/// digest of its bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Written {
    pub(crate) template: String,
    pub(crate) stat:     Stat,
    pub(crate) digest:   String,
}

/// What the generation last saw and wrote.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Record {
    /// The revision of the engine that wrote it.
    pub(crate) engine:    String,
    /// The files read to know which files there are, by their path under the tree.
    #[serde(default)]
    pub(crate) read:      BTreeMap<String, Stat>,
    /// The directories whose entries decide which files there are, each with the names it lists.
    #[serde(default)]
    pub(crate) listings:  BTreeMap<String, Vec<String>>,
    /// The templates the files were made from, by their name.
    #[serde(default)]
    pub(crate) templates: BTreeMap<String, Stat>,
    /// The files written, by their name in the agents directory.
    #[serde(default)]
    pub(crate) written:   BTreeMap<String, Written>,
}

impl Record {
    /// The record at `path`, none where there is no file, and its refusal by path where the file
    /// does not read.
    pub(crate) fn read(path: &Path) -> Result<Option<Self>> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(anyhow!("{}: {e}", path.display())),
        };
        toml::from_str(&text).map(Some).map_err(|e| {
            anyhow!(
                "{} does not read ({e}): remove it, and the next generation records afresh, \
                     reporting and leaving each file it cannot tell is homma's",
                path.display()
            )
        })
    }

    /// Replace the record at `path` by the replacing write of a root over its directory, made
    /// where it is not there.
    pub(crate) fn write(&self, path: &Path, denied: &Denied) -> Result<()> {
        let dir = path
            .parent()
            .ok_or_else(|| anyhow!("{} has no directory", path.display()))?;
        std::fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
        let dir = AbsPath::new(dir)?;
        let root = Root::new(&dir, denied.clone().permitting(&dir))?;
        let name = path
            .file_name()
            .ok_or_else(|| anyhow!("{} names no file", path.display()))?;
        let file = root.contain(&dir.join(name))?;
        root.write(&file, toml::to_string(self)?)
            .with_context(|| format!("writing {}", path.display()))
    }
}

/// The digest of `bytes`, as a hex string.
pub(crate) fn digest(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

/// The names a directory lists, sorted; none where it is not there.
pub(crate) fn listing(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// The key of `path` in a record: under the tree it is relative to it, else as it is.
pub(crate) fn key(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .into_owned()
}
