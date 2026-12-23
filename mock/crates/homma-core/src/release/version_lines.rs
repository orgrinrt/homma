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
use tomlfuse_parse::Holds;

use super::workspace::Layout;
use super::{lines, packages, toml_doc, tree, version};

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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub file: String,
    pub line: String,
}

/// The entries `KEY` holds in a parsed `release.toml`, or why it does not read
/// as an array of tables each with a string `file` and a string `line`. Other
/// keys of an entry are left alone.
pub fn read(value: &tomlfuse_parse::Entry<'_, '_>) -> Result<Vec<Entry>, String> {
    if !matches!(value.holds(), Holds::Array | Holds::ArrayOfTables) {
        return Err(format!("`{KEY}` is not an array"));
    }
    value
        .children()
        .enumerate()
        .map(|(i, item)| {
            if !matches!(item.holds(), Holds::InlineTable | Holds::Table) {
                return Err(format!("`{KEY}` entry {} is not a table", i + 1));
            }
            let field = |name: &str| {
                item.child(name)
                    .and_then(|e| toml_doc::string(&e))
                    .ok_or_else(|| format!("`{KEY}` entry {} has no string `{name}`", i + 1))
            };
            Ok(Entry {
                file: field("file")?,
                line: field("line")?,
            })
        })
        .collect()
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

/// What the plan reads of the lines: those the bump moves, and every file
/// holding a line at the version moved from or to, which the bump commit
/// takes where it differs from the trunk's.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Planned {
    pub moved: Vec<Moved>,
    /// Relative to the repository's root, each once, in the order first met.
    pub files: Vec<String>,
}

/// Why the lines could not be read or written.
#[derive(Debug)]
pub enum LinesError {
    /// A file `KEY` names that is not there.
    Missing {
        package: String,
        file:    String,
    },
    /// A `release.toml` that does not read.
    Declaration(lines::Unread),
    /// A line pattern holding `VERSION` other than exactly once.
    Pattern {
        file: String,
        line: String,
    },
    /// The root manifest, read for which version the bump writes.
    Manifest(version::VersionError),
    /// A line's file that could not be read or written.
    Io {
        file:   String,
        source: std::io::Error,
    },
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
            LinesError::Declaration(e) => write!(f, "{e}"),
            LinesError::Pattern {
                file,
                line,
            } => {
                write!(
                    f,
                    "`{KEY}` gives {file} the line `{line}`, which must hold `{VERSION}` exactly once"
                )
            },
            LinesError::Manifest(e) => write!(f, "{e}"),
            LinesError::Io {
                file,
                source,
            } => write!(f, "{file}: {source}"),
        }
    }
}

impl std::error::Error for LinesError {}

impl From<lines::Unread> for LinesError {
    fn from(e: lines::Unread) -> Self {
        LinesError::Declaration(e)
    }
}

impl From<version::VersionError> for LinesError {
    fn from(e: version::VersionError) -> Self {
        LinesError::Manifest(e)
    }
}

/// The entries the `release.toml` in `dir` names, the default where it names
/// none, and whether they were named.
fn entries(root: &Path, dir: &str) -> Result<(Vec<Entry>, bool), LinesError> {
    Ok(match lines::declaration(root, dir)?.version_lines {
        Some(named) => (named, true),
        None => {
            (
                vec![Entry {
                    file: DEFAULT_FILE.to_string(),
                    line: DEFAULT_LINE.to_string(),
                }],
                false,
            )
        },
    })
}

/// The packages whose version the bump writes, read off the one item of the
/// root `Cargo.toml` it writes: every crate inheriting `[workspace.package]
/// version` where the root has one, else the root's own package; the jsr and
/// npm names at the root; in a virtual workspace the primary alone.
pub fn moving(
    root: &Path,
    repo_kind: RepoKind,
    layout: &Layout,
) -> Result<Vec<Moving>, LinesError> {
    if matches!(layout, Layout::Set { .. }) {
        return bumped(root, layout);
    }
    let mut out: Vec<Moving> = Vec::new();
    if repo_kind.has_crate() {
        let own = lines::own(root)?;
        let workspace = version::cargo_writes_workspace(root)?;
        for c in packages::crates(root) {
            if own.iter().any(|m| m.name == c.name) {
                continue;
            }
            if writes(root, workspace, &c.manifest)? {
                out.push(of(c.name, &c.manifest));
            }
        }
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
    Ok(out)
}

/// Every cargo package whose version the bump writes, published or not: the
/// root's own where it carries its own version, each that inherits the root's,
/// or a set's primary.
pub fn bumped(root: &Path, layout: &Layout) -> Result<Vec<Moving>, LinesError> {
    if let Layout::Set {
        primary,
        ..
    } = layout
    {
        return Ok(vec![of(primary.name.clone(), &primary.manifest)]);
    }
    let mut out = Vec::new();
    let workspace = version::cargo_writes_workspace(root)?;
    let members = packages::member_manifests(root);
    for manifest in std::iter::once("Cargo.toml".to_string()).chain(members) {
        if writes(root, workspace, &manifest)? {
            out.extend(packages::declared_name(root, &manifest).map(|name| of(name, &manifest)));
        }
    }
    Ok(out)
}

/// The package `name` whose manifest is at `manifest`.
fn of(name: String, manifest: &str) -> Moving {
    Moving {
        name,
        dir: lines::dir_of(manifest).to_string(),
    }
}

/// Whether the bump writes the version of the package at `manifest`, where it
/// writes the root's `[workspace.package]` one as `workspace` says.
fn writes(root: &Path, workspace: bool, manifest: &str) -> Result<bool, LinesError> {
    if workspace { inherits(root, manifest) } else { Ok(manifest == "Cargo.toml") }
}

/// Whether the manifest at `manifest`, relative to `root`, carries its
/// version as `version.workspace = true`, the root's.
fn inherits(root: &Path, manifest: &str) -> Result<bool, LinesError> {
    let text = std::fs::read_to_string(root.join(manifest)).map_err(|source| {
        LinesError::Io {
            file: manifest.to_string(),
            source,
        }
    })?;
    toml_doc::read(&text, |doc| {
        doc.get(["package", "version", "workspace"])
            .and_then(|e| e.scalar())
            == Some(tomlfuse_parse::Scalar::Boolean(true))
    })
    .map_err(|why| LinesError::Manifest(version::VersionError::Manifest(manifest.into(), why)))
}

/// The pattern `line` with `name` in it, split around where the version goes,
/// or refused where it does not hold `VERSION` exactly once.
fn split<'a>(file: &str, line: &'a str) -> Result<(&'a str, &'a str), LinesError> {
    match line.split_once(VERSION) {
        Some((head, tail)) if !tail.contains(VERSION) => Ok((head, tail)),
        _ => {
            Err(LinesError::Pattern {
                file: file.to_string(),
                line: line.to_string(),
            })
        },
    }
}

/// Every line the bump moves for `packages`, from `from` to `to`, in package
/// order and then file and line order, and every file holding a line at
/// either version.
pub fn planned(
    root: &Path,
    packages: &[Moving],
    from: &Version,
    to: &Version,
) -> Result<Planned, LinesError> {
    let mut out = Planned::default();
    for p in packages {
        let (named, configured) = entries(root, &p.dir)?;
        for e in named {
            let file = tree::normal(&tree::join(&p.dir, &e.file));
            let (head, tail) = split(&file, &e.line)?;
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
                Err(source) => {
                    return Err(LinesError::Io {
                        file,
                        source,
                    });
                },
            };
            for (i, l) in text.lines().enumerate() {
                let moves = !bounded(l, &was).is_empty();
                if (moves || !bounded(l, &now).is_empty()) && !out.files.contains(&file) {
                    out.files.push(file.clone());
                }
                if moves {
                    out.moved.push(Moved {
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
pub fn apply(root: &Path, moved: &[Moved]) -> Result<Vec<String>, LinesError> {
    let mut files: Vec<String> = Vec::new();
    for m in moved {
        if !files.contains(&m.file) {
            files.push(m.file.clone());
        }
    }
    let mut written = Vec::new();
    for file in files {
        let path = root.join(&file);
        let io = |source: std::io::Error| {
            LinesError::Io {
                file: file.clone(),
                source,
            }
        };
        let text = std::fs::read_to_string(&path).map_err(&io)?;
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
            std::fs::write(&path, out).map_err(&io)?;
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
