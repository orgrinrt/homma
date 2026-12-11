//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The comparer of the classes' agent files with a directory.
//!
//! What a directory is compared against is what the generation gives, the one rendering of
//! [`Personas::files`](super::Personas::files), so a directory a start wrote is equal to it. A file
//! whose name does not end in `.md`, or begins with a dot, is no agent file and is not compared.
//! No text of any file is read into a result: a difference is a name and how it differs.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use super::{AgentsError, GENERATED_SUFFIX};

/// How an agent file differs from what the classes give.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How {
    /// Both hold the file, with other bytes.
    Differs,
    /// A class gives the file and the directory lacks it.
    Missing,
    /// The directory holds a file no class gives.
    Extra,
}

/// One file that differs: its name in the directory and how.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Difference {
    /// The file's name, the suffix `.md` included.
    pub file: String,
    /// How it differs.
    pub how:  How,
}

/// Whether `name` is the name of an agent file: it ends in `.md` and does not begin with a dot.
pub fn is_agent_file(name: &str) -> bool {
    name.ends_with(GENERATED_SUFFIX) && !name.starts_with('.')
}

/// Compare `files`, the name and the bytes of each file the classes give, with the agent files of
/// `dir`, one difference a file in the order of the file names. A file of `dir` for which `claimed`
/// answers true by its name without the suffix is no class's and is not extra: an identity's
/// definition sits in the same directory.
///
/// # Errors
/// The directory or a file of it cannot be read.
pub fn compare(
    files: &[(String, String)],
    dir: &Path,
    claimed: impl Fn(&str) -> bool,
) -> Result<Vec<Difference>, AgentsError> {
    let unreadable = |path: &Path, cause| {
        AgentsError::Unreadable {
            path: path.to_path_buf(),
            cause,
        }
    };
    let mut held = BTreeSet::new();
    for entry in fs::read_dir(dir).map_err(|e| unreadable(dir, e))? {
        let path = entry.map_err(|e| unreadable(dir, e))?.path();
        let Some(name) = path.file_name().and_then(|f| f.to_str()) else {
            continue;
        };
        if path.is_file() && is_agent_file(name) {
            held.insert(name.to_string());
        }
    }
    let mut differences = Vec::new();
    let mut given = BTreeSet::new();
    for (name, text) in files {
        let file = format!("{name}{GENERATED_SUFFIX}");
        given.insert(file.clone());
        if !held.contains(&file) {
            differences.push(Difference {
                file,
                how: How::Missing,
            });
            continue;
        }
        let path = dir.join(&file);
        let bytes = fs::read(&path).map_err(|e| unreadable(&path, e))?;
        if bytes != text.as_bytes() {
            differences.push(Difference {
                file,
                how: How::Differs,
            });
        }
    }
    for file in held.difference(&given) {
        let stem = file.strip_suffix(GENERATED_SUFFIX).unwrap_or(file);
        if !claimed(stem) {
            differences.push(Difference {
                file: file.clone(),
                how:  How::Extra,
            });
        }
    }
    differences.sort_by(|a, b| a.file.cmp(&b.file));
    Ok(differences)
}
