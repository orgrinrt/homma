//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The lines outside the manifests that name the version a package ships, a
//! readme's install line by default, moved by the bump with the manifest.
//! Which lines is `version-lines` in the `release.toml` of the package's
//! directory. A line moves only where it names the package at the exact
//! version the bump moves away from; it is a replacement of text on lines and
//! reads no format of the file.

use std::fmt;
use std::path::Path;

use homma_api::{RepoKind, Version};
use serde::Deserialize;

use super::lines::{self, DECLARATION};
use super::workspace::Layout;
use super::{packages, tree};

/// The key of `release.toml` naming the lines that move.
pub const KEY: &str = "version-lines";

/// The file moved where `KEY` is unset, beside the package's manifest.
pub const DEFAULT_FILE: &str = "README.md";

/// The line moved where `KEY` is unset: the cargo dependency line.
pub const DEFAULT_LINE: &str = "{package} = \"{version}\"";

/// Where a line pattern puts the package's name.
pub const PACKAGE: &str = "{package}";

/// Where a line pattern puts the version.
pub const VERSION: &str = "{version}";

/// One entry of `KEY`: a file relative to the package's directory and the
/// text of the line that names the version.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Entry {
    pub file: String,
    pub line: String,
}

/// A package whose version the bump writes, and its directory relative to
/// the root, `.` for the root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moving {
    pub name: String,
    pub dir:  String,
}

/// One line that moves: where it is, whose version it names, and the text
/// replaced on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moved {
    /// Relative to the repository's root.
    pub file:    String,
    /// Counted from 1.
    pub line:    usize,
    pub package: String,
    pub from:    Version,
    pub to:      Version,
    /// The pattern's text at `from`, which is replaced.
    pub was:     String,
    /// The pattern's text at `to`, which replaces it.
    pub now:     String,
}

impl fmt::Display for Moved {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{} {} {} to {}",
            self.file, self.line, self.package, self.from, self.to
        )
    }
}

/// Why the lines could not be read.
#[derive(Debug)]
pub enum LinesError {
    /// A file `KEY` names that is not there.
    Missing {
        package: String,
        file:    String,
    },
    /// A `release.toml` that does not read as toml, or whose `KEY` is not an
    /// array of entries.
    Unread {
        file: String,
        why:  String,
    },
    /// A line pattern holding `VERSION` other than exactly once.
    Pattern {
        file: String,
        line: String,
    },
    Io(std::io::Error),
}

impl fmt::Display for LinesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LinesError::Missing {
                package,
                file,
            } => {
                write!(
                    f,
                    "`{KEY}` names {file} for `{package}`, and there is no such file"
                )
            },
            LinesError::Unread {
                file,
                why,
            } => write!(f, "{file} does not read as `{KEY}`: {why}"),
            LinesError::Pattern {
                file,
                line,
            } => {
                write!(
                    f,
                    "`{KEY}` gives {file} the line `{line}`, which must hold `{VERSION}` exactly once"
                )
            },
            LinesError::Io(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for LinesError {}

impl From<std::io::Error> for LinesError {
    fn from(e: std::io::Error) -> Self {
        LinesError::Io(e)
    }
}

/// The entries the `release.toml` in `dir` names, the default where it names
/// none, and whether they were named.
fn entries(root: &Path, dir: &str) -> Result<(Vec<Entry>, bool), LinesError> {
    let declaration = tree::normal(&tree::join(dir, DECLARATION));
    let unread = |why: String| {
        LinesError::Unread {
            file: declaration.clone(),
            why,
        }
    };
    let default = || {
        vec![Entry {
            file: DEFAULT_FILE.to_string(),
            line: DEFAULT_LINE.to_string(),
        }]
    };
    let text = match std::fs::read_to_string(root.join(&declaration)) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok((default(), false)),
        Err(e) => return Err(e.into()),
    };
    let doc = toml::from_str::<toml::Value>(&text).map_err(|e| unread(e.to_string()))?;
    match doc.get(KEY) {
        None => Ok((default(), false)),
        Some(v) => {
            let named: Vec<Entry> = v.clone().try_into().map_err(|e| unread(e.to_string()))?;
            Ok((named, true))
        },
    }
}

/// The packages whose version the bump writes: in a single-version repo each
/// crate at `current` not on a line of its own, and the jsr and npm names, at
/// the root; in a virtual workspace the primary alone.
pub fn moving(root: &Path, repo_kind: RepoKind, layout: &Layout, current: &Version) -> Vec<Moving> {
    if let Layout::Set {
        primary,
        ..
    } = layout
    {
        return vec![Moving {
            name: primary.name.clone(),
            dir:  lines::dir_of(&primary.manifest).to_string(),
        }];
    }
    let mut out: Vec<Moving> = Vec::new();
    if repo_kind.has_crate() {
        let own = lines::own(root);
        out.extend(
            packages::crates(root)
                .into_iter()
                .filter(|c| !own.iter().any(|m| m.name == c.name))
                .filter(|c| {
                    c.version
                        .as_deref()
                        .and_then(|v| v.parse::<Version>().ok())
                        .as_ref()
                        == Some(current)
                })
                .map(|c| {
                    Moving {
                        dir:  lines::dir_of(&c.manifest).to_string(),
                        name: c.name,
                    }
                }),
        );
    }
    let named = packages::packages(root, repo_kind);
    for name in [named.jsr, named.npm].into_iter().flatten() {
        if !out.iter().any(|m| m.name == name) {
            out.push(Moving {
                name,
                dir: ".".to_string(),
            });
        }
    }
    out
}

/// Every line the bump moves for `packages`, from `from` to `to`, in package
/// order and then file and line order.
pub fn planned(
    root: &Path,
    packages: &[Moving],
    from: &Version,
    to: &Version,
) -> Result<Vec<Moved>, LinesError> {
    let mut out = Vec::new();
    for p in packages {
        let (named, configured) = entries(root, &p.dir)?;
        for e in named {
            let file = tree::normal(&tree::join(&p.dir, &e.file));
            let Some((head, tail)) = e.line.split_once(VERSION) else {
                return Err(LinesError::Pattern {
                    file,
                    line: e.line,
                });
            };
            if tail.contains(VERSION) {
                return Err(LinesError::Pattern {
                    file,
                    line: e.line,
                });
            }
            let at = |v: &Version| {
                format!(
                    "{}{v}{}",
                    head.replace(PACKAGE, &p.name),
                    tail.replace(PACKAGE, &p.name)
                )
            };
            let (was, now) = (at(from), at(to));
            let text = match std::fs::read_to_string(root.join(&file)) {
                Ok(t) => t,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound && !configured => continue,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    return Err(LinesError::Missing {
                        package: p.name.clone(),
                        file,
                    });
                },
                Err(e) => return Err(e.into()),
            };
            for (i, l) in text.lines().enumerate() {
                if !bounded(l, &was).is_empty() {
                    out.push(Moved {
                        file:    file.clone(),
                        line:    i + 1,
                        package: p.name.clone(),
                        from:    from.clone(),
                        to:      to.clone(),
                        was:     was.clone(),
                        now:     now.clone(),
                    });
                }
            }
        }
    }
    Ok(out)
}

/// Write every line of `moved` into its file, and return the files written,
/// each once, in the order first met. A line no longer holding the text it
/// was planned on is left, so a resumed run moves nothing twice.
pub fn apply(root: &Path, moved: &[Moved]) -> std::io::Result<Vec<String>> {
    let mut files: Vec<String> = Vec::new();
    for m in moved {
        if !files.contains(&m.file) {
            files.push(m.file.clone());
        }
    }
    let mut written = Vec::new();
    for file in files {
        let path = root.join(&file);
        let text = std::fs::read_to_string(&path)?;
        let mut out = String::with_capacity(text.len());
        let mut changed = false;
        for (i, l) in text.split_inclusive('\n').enumerate() {
            let mut line = l.to_string();
            for m in moved.iter().filter(|m| m.file == file && m.line == i + 1) {
                let next = replace_bounded(&line, &m.was, &m.now);
                changed |= next != line;
                line = next;
            }
            out.push_str(&line);
        }
        if changed {
            std::fs::write(&path, out)?;
            written.push(file);
        }
    }
    Ok(written)
}

/// Whether `c` goes on a package name: a letter, a digit, `-` or `_`.
fn goes_on_a_name(c: char) -> bool {
    c.is_alphanumeric() || c == '-' || c == '_'
}

/// Whether `c` goes on a version: what goes on a name, `.` and `+`.
fn goes_on_a_version(c: char) -> bool {
    goes_on_a_name(c) || c == '.' || c == '+'
}

/// Where `needle` stands in `line` bounded on both ends: not preceded by what
/// goes on a name, nor followed by what goes on a version.
fn bounded(line: &str, needle: &str) -> Vec<usize> {
    if needle.is_empty() {
        return Vec::new();
    }
    line.match_indices(needle)
        .map(|(i, _)| i)
        .filter(|&i| {
            let before = line[.. i].chars().next_back();
            let after = line[i + needle.len() ..].chars().next();
            !before.is_some_and(goes_on_a_name) && !after.is_some_and(goes_on_a_version)
        })
        .collect()
}

/// `line` with each bounded `was` made `now`.
fn replace_bounded(line: &str, was: &str, now: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut from = 0;
    for i in bounded(line, was) {
        out.push_str(&line[from .. i]);
        out.push_str(now);
        from = i + was.len();
    }
    out.push_str(&line[from ..]);
    out
}

#[cfg(test)]
#[path = "version_lines_tests.rs"]
mod tests;
