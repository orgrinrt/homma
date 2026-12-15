//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! A file a repository's release builds: declared in the root manifest as
//! `[[workspace.metadata.homma.built]]` at a virtual root and as
//! `[[package.metadata.homma.built]]` at a root package, read here and refused
//! for each fault the deep dive lists, naming the declaration.

use std::fmt;
use std::path::{Component, Path};

use tomlfuse_parse::{Document, Entry, Holds, Scalar};

use super::{packages, toml_doc, workspace};

/// Every key a declaration holds.
const KEYS: [&str; 7] =
    ["dir", "package", "bin", "pin_key", "revision_var", "answers", "rustflags"];

/// One file the release builds, as its declaration names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Built {
    /// The cargo workspace the file is built in, relative to the root.
    pub dir:          String,
    pub package:      String,
    pub bin:          String,
    /// The key under which a repository that pins the tool takes the row.
    pub pin_key:      String,
    /// The variable the build is handed the release's tag in.
    pub revision_var: Option<String>,
    /// Flags the build passes beside its own.
    pub rustflags:    Vec<String>,
    /// The arguments the built file is run with, where it is checked.
    pub answers:      Option<Vec<String>>,
}

/// A declaration that does not read as one, named by its place and its `bin`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltError {
    pub place: String,
    pub why:   String,
}

impl fmt::Display for BuiltError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the built file declaration {}: {}", self.place, self.why)
    }
}

impl std::error::Error for BuiltError {}

impl fmt::Display for Built {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "`{}` of `{}` in `{}`, pinned as `{}`",
            self.bin, self.package, self.dir, self.pin_key
        )
    }
}

/// The files the root manifest at `root` declares, in the order it declares
/// them, or the first fault. A root with no manifest, or declaring none,
/// builds nothing.
pub fn declared(root: &Path) -> Result<Vec<Built>, BuiltError> {
    let Ok(text) = std::fs::read_to_string(root.join("Cargo.toml")) else {
        return Ok(Vec::new());
    };
    let table = if workspace::is_virtual(&text) { "workspace" } else { "package" };
    let read = toml_doc::read(&text, |doc| read_all(&doc, table)).map_err(|why| {
        BuiltError {
            place: "of Cargo.toml".into(),
            why,
        }
    })??;
    for (i, b) in read.iter().enumerate() {
        let place = place(i, &b.bin);
        check_tree(root, b).map_err(|why| {
            BuiltError {
                place: place.clone(),
                why,
            }
        })?;
        for earlier in &read[.. i] {
            for (what, same) in
                [("bin", earlier.bin == b.bin), ("pin_key", earlier.pin_key == b.pin_key)]
            {
                if same {
                    return Err(BuiltError {
                        place,
                        why: format!("another declaration names the same `{what}`"),
                    });
                }
            }
        }
    }
    Ok(read)
}

fn place(i: usize, bin: &str) -> String {
    if bin.is_empty() {
        format!("{}", i + 1)
    } else {
        format!("{} (`{bin}`)", i + 1)
    }
}

fn read_all(doc: &Document<'_, '_>, table: &str) -> Result<Vec<Built>, BuiltError> {
    let Some(entry) = doc.get([table, "metadata", "homma", "built"]) else {
        return Ok(Vec::new());
    };
    if !matches!(entry.holds(), Holds::Array | Holds::ArrayOfTables) {
        return Err(BuiltError {
            place: "of Cargo.toml".into(),
            why:   "`built` is not an array of tables".into(),
        });
    }
    entry
        .children()
        .enumerate()
        .map(|(i, item)| {
            read_one(&item).map_err(|(bin, why)| {
                BuiltError {
                    place: place(i, &bin),
                    why,
                }
            })
        })
        .collect()
}

/// One declaration, or the fault with the `bin` it had where it had one.
fn read_one(item: &Entry<'_, '_>) -> Result<Built, (String, String)> {
    let bin = item
        .child("bin")
        .and_then(|e| toml_doc::string(&e))
        .unwrap_or_default();
    let fault = |why: String| (bin.clone(), why);
    if !matches!(item.holds(), Holds::Table | Holds::InlineTable) {
        return Err(fault("it is not a table".into()));
    }
    for child in item.children() {
        let key: String = child
            .key()
            .map(|k| k.name().chars().collect())
            .unwrap_or_default();
        if !KEYS.contains(&key.as_str()) {
            return Err(fault(format!("`{key}` is not a field of a declaration")));
        }
    }
    let required = |name: &str| {
        item.child(name)
            .and_then(|e| toml_doc::string(&e))
            .filter(|s| !s.is_empty())
            .ok_or_else(|| fault(format!("`{name}` is missing or empty")))
    };
    let dir = required("dir")?;
    let package = required("package")?;
    let bin = required("bin")?;
    let pin_key = required("pin_key")?;
    let revision_var = match item.child("revision_var") {
        None => None,
        Some(e) => {
            match toml_doc::string(&e) {
                None => return Err(fault("`revision_var` is not a string".into())),
                Some(s) if s.is_empty() => return Err(fault("`revision_var` is empty".into())),
                Some(s) => Some(s),
            }
        },
    };
    let rustflags = match item.child("rustflags") {
        None => Vec::new(),
        Some(e) => {
            strings(&e).ok_or_else(|| fault("`rustflags` is not an array of strings".into()))?
        },
    };
    let answers = match item.child("answers") {
        None => None,
        Some(e) => {
            let args =
                strings(&e).ok_or_else(|| fault("`answers` is not an array of strings".into()))?;
            if args.is_empty() {
                return Err(fault("`answers` is empty".into()));
            }
            Some(args)
        },
    };
    Ok(Built {
        dir,
        package,
        bin,
        pin_key,
        revision_var,
        rustflags,
        answers,
    })
}

fn strings(e: &Entry<'_, '_>) -> Option<Vec<String>> {
    if e.holds() != Holds::Array {
        return None;
    }
    e.children()
        .map(|c| {
            match c.scalar() {
                Some(Scalar::String(_)) => toml_doc::string(&c),
                _ => None,
            }
        })
        .collect()
}

/// The declaration against the tree: `dir` a contained directory holding a
/// cargo workspace, the package in it, the binary the package declares.
fn check_tree(root: &Path, b: &Built) -> Result<(), String> {
    let contained = !b.dir.is_empty()
        && Path::new(&b.dir)
            .components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir));
    if !contained {
        return Err(format!(
            "`dir` `{}` is not a directory inside the repository",
            b.dir
        ));
    }
    let base = root.join(&b.dir);
    let manifest = |rel: &str| -> Option<toml::Value> {
        std::fs::read_to_string(base.join(rel))
            .ok()
            .and_then(|t| toml::from_str(&t).ok())
    };
    let top = manifest("Cargo.toml");
    if !top
        .as_ref()
        .is_some_and(|t| t.get("workspace").is_some() || t.get("package").is_some())
    {
        return Err(format!("`dir` `{}` holds no cargo workspace", b.dir));
    }
    let mut rels = vec!["Cargo.toml".to_string()];
    rels.extend(packages::member_manifests(&base));
    for rel in rels {
        let Some(doc) = manifest(&rel) else { continue };
        let named = doc
            .get("package")
            .and_then(|p| p.get("name"))
            .and_then(|n| n.as_str());
        if named == Some(b.package.as_str()) {
            return if declares_bin(&base, &rel, &doc, &b.package, &b.bin) {
                Ok(())
            } else {
                Err(format!(
                    "package `{}` declares no binary `{}`",
                    b.package, b.bin
                ))
            };
        }
    }
    Err(format!("`{}` is not a package of `{}`", b.package, b.dir))
}

/// Whether the package whose manifest is `rel` under `base` has a binary
/// `bin`: a `[[bin]]` of that name, the package's own name over `src/main.rs`,
/// or a file or directory of that name in `src/bin`.
fn declares_bin(base: &Path, rel: &str, doc: &toml::Value, package: &str, bin: &str) -> bool {
    let dir = base
        .join(rel)
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let listed = doc
        .get("bin")
        .and_then(|b| b.as_array())
        .is_some_and(|bins| {
            bins.iter()
                .any(|b| b.get("name").and_then(|n| n.as_str()) == Some(bin))
        });
    listed
        || (package == bin && dir.join("src/main.rs").is_file())
        || dir.join("src/bin").join(format!("{bin}.rs")).is_file()
        || dir.join("src/bin").join(bin).join("main.rs").is_file()
}

#[cfg(test)]
#[path = "built_tests.rs"]
mod tests;
