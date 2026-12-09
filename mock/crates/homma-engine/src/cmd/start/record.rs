//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The start record: one file under the clone's common git directory, beside the binding record,
//! that every verb of a start reads. A start writes it before anything else it does, so none means
//! no start ran.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use homma_core::release::git;
use serde::{Deserialize, Serialize};

/// Where the record lies under the common git directory.
const RECORD: &str = "homma/start.toml";

/// Where the ids of the misses handed on lie, beside the record.
const FILED: &str = "homma/start-filed";

/// Where a start was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Refused {
    /// A layer of the config does not read.
    Config,
    /// The payload is refused.
    Payload,
    /// The bind is refused.
    Bind,
}

/// A start stopped: the one line it says, and the step that made it where a step did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Stopped {
    /// The one line of the stop.
    pub(crate) line: String,
    /// The step that exited 2, none for a stopping miss of the surface.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) step: Option<String>,
}

/// The record of a start. Tables come last, as the format wants.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Record {
    /// A start is at work: the first write of every start, cleared by whatever ends its work.
    pub(crate) running:  bool,
    /// Where a refusal was made, none where nothing was refused.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) refused:  Option<Refused>,
    /// The sources of the start that began the record and of each later start that kept the
    /// binding, in order.
    pub(crate) sources:  Vec<String>,
    /// A prompt was accepted.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(crate) accepted: bool,
    /// The start stopped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) stopped:  Option<Stopped>,
    /// The fields of the accepted prompt, by name.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) fields:   BTreeMap<String, String>,
}

/// Where the record of the clone at `root` lies.
pub(crate) fn path(root: &Path) -> Result<PathBuf> {
    Ok(git::common_dir(root)?.join(RECORD))
}

/// Where the ids of the misses handed on lie for the clone at `root`.
pub(crate) fn filed_path(root: &Path) -> Result<PathBuf> {
    Ok(git::common_dir(root)?.join(FILED))
}

impl Record {
    /// The record at `path`, none where there is no file. A file that does not read is a record
    /// that holds nothing, which the start about to write replaces.
    pub(crate) fn read(path: &Path) -> Result<Option<Self>> {
        match std::fs::read_to_string(path) {
            Ok(text) => Ok(Some(toml::from_str(&text).unwrap_or_default())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
        }
    }

    /// The record written whole to a file beside it, renamed over it.
    pub(crate) fn write(&self, path: &Path) -> Result<()> {
        let dir = path.parent().context("the record has a directory")?;
        std::fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
        let text = toml::to_string(self).context("the start record")?;
        let new = path.with_extension(format!("toml.{}.new", std::process::id()));
        std::fs::write(&new, text).with_context(|| format!("writing {}", new.display()))?;
        std::fs::rename(&new, path).with_context(|| format!("writing {}", path.display()))
    }
}

/// The ids already handed on, in the file beside the record.
pub(crate) fn filed(path: &Path) -> Result<Vec<String>> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(text.lines().map(str::to_string).collect()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}

/// `id` added to the ids handed on.
pub(crate) fn file(path: &Path, id: &str) -> Result<()> {
    use std::io::Write;
    let dir = path.parent().context("the file of ids has a directory")?;
    std::fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .with_context(|| format!("opening {}", path.display()))?;
    writeln!(f, "{id}").with_context(|| format!("writing {}", path.display()))
}
