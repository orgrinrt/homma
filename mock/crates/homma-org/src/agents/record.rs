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
//! of the engine that wrote it, and the set of files it was given. A file whose modification time is not older than the record's own
//! write is taken as possibly changed, as git takes an entry not older than its index.

use std::collections::BTreeMap;
use std::path::Path;

use homma_api::{AbsPath, Denied, Root};
use serde::{Deserialize, Serialize};

use super::Facets;

/// Why a record could not be read or written.
pub type Result<T> = std::result::Result<T, Error>;

/// A record that does not read, or one that cannot be read or written, by path and cause.
#[derive(Debug)]
pub struct Error(String, Failed);

/// Which of the two failures an [`Error`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Failed {
    /// The file was read and its text is no record.
    Text,
    /// The file could not be read or written.
    File,
}

impl Error {
    /// Whether the file was read and its text is no record, as against a file that could not be
    /// read or written at all.
    #[must_use]
    pub fn is_text(&self) -> bool {
        self.1 == Failed::Text
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

/// Where the record lies under the tree's git directory, beside the other records of homma's.
pub const RECORD: &str = "homma/generated.toml";

/// A file as last seen: its size, its modification time and its inode.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stat {
    size:  u64,
    sec:   i64,
    nsec:  i64,
    inode: u64,
}

impl Stat {
    /// The file `path` as it is now, none where it cannot be read.
    #[must_use]
    pub fn of(path: &Path) -> Option<Self> {
        Self::from_meta(&std::fs::metadata(path).ok()?)
    }

    /// The entry `path` is as it is now, a link taken as the link and not followed, none where it
    /// cannot be read.
    #[must_use]
    pub fn of_link(path: &Path) -> Option<Self> {
        Self::from_meta(&std::fs::symlink_metadata(path).ok()?)
    }

    /// What `meta` says of a file.
    fn from_meta(meta: &std::fs::Metadata) -> Option<Self> {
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
    #[must_use]
    pub fn not_older_than(&self, than: &Self) -> bool {
        (self.sec, self.nsec) >= (than.sec, than.nsec)
    }
}

/// A file the generation wrote: the template it was made from, the file as last seen and the
/// digest of its bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Written {
    /// The name of the template the file was made from.
    pub template: String,
    /// The file as last seen.
    pub stat:     Stat,
    /// The digest of the bytes written.
    pub digest:   Digest,
}

/// What the generation last saw and wrote.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    /// The revision of the engine that wrote it.
    pub engine:    Revision,
    /// The files read to know which files there are, by their path under the tree.
    #[serde(default)]
    pub read:      BTreeMap<String, Stat>,
    /// The directories whose entries decide which files there are, each with the names it lists.
    #[serde(default)]
    pub listings:  BTreeMap<String, Vec<String>>,
    /// The templates the files were made from, by their name.
    #[serde(default)]
    pub templates: BTreeMap<String, Stat>,
    /// The files written, by their name in the agents directory.
    #[serde(default)]
    pub written:   BTreeMap<String, Written>,
    /// The set of agent files the run was given, the classes the bound seat may dispatch and its
    /// main thread's facet: a run given another set makes every file again. None for a record
    /// written before the entry, which is another set than any a run is given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub given:     Option<Facets>,
}

impl Record {
    /// The record at `path`, none where there is no file, and its refusal by path where the file
    /// does not read.
    ///
    /// # Errors
    /// The file is there and its text holds no record ([`Error::is_text`]), or it cannot be read.
    pub fn read(path: &Path) -> Result<Option<Self>> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) if e.kind() == std::io::ErrorKind::InvalidData => {
                return Err(Error(
                    format!("{} does not read ({e})", path.display()),
                    Failed::Text,
                ));
            },
            Err(e) => {
                return Err(Error(
                    format!("{} cannot be read ({e})", path.display()),
                    Failed::File,
                ));
            },
        };
        toml::from_str(&text).map(Some).map_err(|e| {
            let why = e.message().replace('\n', " ");
            Error(
                format!("{} does not read ({why})", path.display()),
                Failed::Text,
            )
        })
    }

    /// Replace the record at `path` by the replacing write of a root over its directory, made
    /// where it is not there.
    ///
    /// # Errors
    /// The directory cannot be made, the root refuses the path or the write is refused.
    pub fn write(&self, path: &Path, denied: &Denied) -> Result<()> {
        let file_error = |line: String| Error(line, Failed::File);
        let said =
            |e: &dyn std::fmt::Display| file_error(format!("writing {}: {e}", path.display()));
        let dir = path
            .parent()
            .ok_or_else(|| file_error(format!("{} has no directory", path.display())))?;
        std::fs::create_dir_all(dir)
            .map_err(|e| file_error(format!("making {}: {e}", dir.display())))?;
        let dir = AbsPath::new(dir).map_err(|e| said(&e))?;
        let root = Root::new(&dir, denied.clone().permitting(&dir)).map_err(|e| said(&e))?;
        let name = path
            .file_name()
            .ok_or_else(|| file_error(format!("{} names no file", path.display())))?;
        let file = root.contain(&dir.join(name)).map_err(|e| said(&e))?;
        let text = toml::to_string(self).map_err(|e| said(&e))?;
        root.write(&file, text).map_err(|e| said(&e))
    }
}

/// The digest of a file's bytes. It is written to the record as the hex string it is, and a read
/// refuses anything that is not sixty-four lowercase hexadecimal characters, so a record holding
/// such a value does not read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub struct Digest(String);

/// The length of a digest as the hex string the record holds.
const DIGEST_LEN: usize = 64;

impl TryFrom<String> for Digest {
    type Error = String;

    fn try_from(text: String) -> std::result::Result<Self, Self::Error> {
        let hex = text.len() == DIGEST_LEN
            && text
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a' ..= b'f').contains(&b));
        if hex {
            Ok(Self(text))
        } else {
            Err(format!(
                "`{text}` is no digest: sixty-four lowercase hexadecimal characters"
            ))
        }
    }
}

impl Digest {
    /// The digest of `bytes`.
    #[must_use]
    pub fn of(bytes: &[u8]) -> Self {
        Self(blake3::hash(bytes).to_hex().to_string())
    }

    /// The digest as the hex string the record holds.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Digest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// The revision of the engine that wrote a record, as `homma --version` prints it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Revision(String);

impl Revision {
    /// The revision `printed` names.
    #[must_use]
    pub fn of(printed: &str) -> Self {
        Self(printed.to_string())
    }
}

/// The names a directory lists, sorted; none where it is not there.
#[must_use]
pub fn listing(dir: &Path) -> Vec<String> {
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
#[must_use]
pub fn key(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .into_owned()
}
