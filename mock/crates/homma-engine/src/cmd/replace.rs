//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma replace`: one text made another at every place it stands in the files named, shown before
//! it is made.
//!
//! The places are found here and written by the store's edit, which holds each file to the bytes the
//! places were found in.

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::{Context, Result, anyhow};
use homma_api::ReplaceConfig;
use homma_core::Config;
use homma_core::milestone::record::RECORD_PATH;
use homma_core::release::git;
use homma_org::workspace::relative_from;
use kolli::set;
use mockspace_store::{
    DirStore,
    Edit,
    Refuse,
    Splice,
    Store,
    StoreError,
    symlinks_on,
    validate_path,
};
use serde::Serialize;

use crate::cli::Homma;
use crate::cli::replace::{FromText, Replace, ToText, Write};
use crate::cli::values::Mark;
use crate::cmd::Outcome;
use crate::cmd::more::{self, Answer, Cut, Line, Word};

/// What writes the milestone record, which is held as a row of `written_by` is.
const RECORD_VERB: &str = "homma milestone";

/// The characters of a line that are shown round its first place.
const SHOWN: usize = 160;

/// What the line asks for.
#[derive(Debug, Clone, Copy)]
pub struct Asked<'a> {
    pub from:  &'a str,
    pub to:    &'a str,
    /// The mark of the places the caller was shown, which writes them.
    pub write: Option<Mark>,
    pub paths: &'a [&'a str],
}

/// A file with a place in it.
#[derive(Debug)]
struct Held {
    /// The path from the top of the tree.
    path:   String,
    text:   String,
    places: Vec<usize>,
}

/// What the files hold.
#[derive(Debug, Default)]
struct Found {
    held:      Vec<Held>,
    /// How many were passed over for not being text.
    not_text:  usize,
    /// How many git tracks and the disk lacks.
    not_there: usize,
}

/// The answer under `--output json`.
#[derive(Debug, Serialize)]
struct Document {
    places:    usize,
    written:   bool,
    mark:      String,
    not_text:  usize,
    not_there: usize,
    files:     Vec<InFile>,
}

#[derive(Debug, Serialize)]
struct InFile {
    path:   String,
    places: usize,
    /// The line of the first place.
    line:   usize,
}

/// The `[replace]` table of `cfg`, its defaults where there is no manifest or no table.
fn settings(cfg: Option<&Config>) -> Result<ReplaceConfig> {
    match cfg.and_then(|cfg| cfg.replace.as_ref()) {
        Some(table) => table.clone().try_into().context("reading `[replace]`"),
        None => Ok(ReplaceConfig::default()),
    }
}

/// `n` of `what`, one or many.
fn counted(n: usize, what: &str) -> String {
    format!("{n} {what}{}", if n == 1 { "" } else { "s" })
}

/// One line on standard error, and exit 1: the call ran, and wrote nothing or not all.
fn refused(why: &str) -> Outcome {
    eprintln!("homma: {why}");
    Outcome::Exit(1)
}

/// `line` cut to [`SHOWN`] characters round the `len` bytes at `at`.
fn around(line: &str, at: usize, len: usize) -> String {
    let whole = line.chars().count();
    if whole <= SHOWN {
        return line.trim().to_string();
    }
    let before = line[.. at].chars().count();
    let place = line[at .. line.len().min(at + len)].chars().count();
    let start = before
        .saturating_sub(SHOWN.saturating_sub(place) / 2)
        .min(whole - SHOWN);
    line.chars().skip(start).take(SHOWN).collect()
}

impl Held {
    /// The number of the line its first place is on, and that line, cut round the place.
    fn first(&self, from: &str) -> (usize, String) {
        let at = self.places[0];
        let start = self.text[.. at].rfind('\n').map_or(0, |n| n + 1);
        let end = self.text[at ..]
            .find('\n')
            .map_or(self.text.len(), |n| at + n);
        let number = self.text[.. at].matches('\n').count() + 1;
        (
            number,
            around(&self.text[start .. end], at - start, from.len()),
        )
    }
}

impl Found {
    /// What `paths` under `root` hold of `from`. A link, a path below one and what is no file are
    /// passed over.
    fn of(root: &Path, paths: &BTreeSet<String>, from: &str) -> Result<Self> {
        let all: Vec<&str> = paths.iter().map(String::as_str).collect();
        let links: BTreeSet<String> = symlinks_on(root, &all).into_iter().collect();
        let linked = |path: &str| {
            links.contains(path)
                || path
                    .match_indices('/')
                    .any(|(at, _)| links.contains(&path[.. at]))
        };
        let mut found = Self::default();
        for path in all {
            if linked(path) {
                continue;
            }
            let file = root.join(path);
            match std::fs::symlink_metadata(&file) {
                Ok(meta) if meta.is_file() => {},
                Ok(_) => continue,
                Err(_) => {
                    found.not_there += 1;
                    continue;
                },
            }
            let bytes =
                std::fs::read(&file).with_context(|| format!("reading {}", file.display()))?;
            let Some(text) = String::from_utf8(bytes)
                .ok()
                .filter(|text| !text.contains('\0'))
            else {
                found.not_text += 1;
                continue;
            };
            let places: Vec<usize> = text.match_indices(from).map(|(at, _)| at).collect();
            if !places.is_empty() {
                found.held.push(Held {
                    path: path.to_string(),
                    text,
                    places,
                });
            }
        }
        Ok(found)
    }

    /// The mark of making `from` into `to` here: the texts, and each file with a place, its path and
    /// its bytes, every part led by its length.
    fn mark(&self, from: &str, to: &str) -> Mark {
        let mut hash = blake3::Hasher::new();
        let files = self.held.iter().flat_map(|file| [&*file.path, &*file.text]);
        for part in [from, to].into_iter().chain(files) {
            hash.update(&(part.len() as u64).to_le_bytes());
            hash.update(part.as_bytes());
        }
        Mark::of(hash.finalize().as_bytes())
    }

    /// `, <n> not text` and `, <n> not on the disk`, for what was passed over that may hold the text.
    fn passed_over(&self) -> String {
        let mut said = String::new();
        if self.not_text > 0 {
            said.push_str(&format!(
                "; {} passed over for not being text",
                counted(self.not_text, "file")
            ));
        }
        if self.not_there > 0 {
            said.push_str(&format!(
                "; {} not on the disk",
                counted(self.not_there, "tracked file")
            ));
        }
        said
    }
}

/// Make `from` into `to` at every place of `held`, files under `root`.
fn write(root: &Path, held: Vec<Held>, from: &str, to: &str) -> Result<(), StoreError> {
    let mut edit = Edit::new();
    for file in held {
        let mut splice = Splice::new(file.path, file.text);
        for at in file.places {
            splice = splice
                .replace(at, at + from.len(), to)
                .expect("places found left to right are in bounds and do not overlap");
        }
        edit = edit.splice(splice);
    }
    DirStore::new(root).apply(&edit, "", &Refuse).map(|_| ())
}

/// `homma replace`, called in `here`, answered through the frame of the workspace at `root`.
///
/// # Errors
/// `here` is in no work tree, git or a file does not read, or the streams cannot be written.
pub fn run(
    here: &Path,
    root: &Path,
    cfg: Option<&Config>,
    asked: &Asked<'_>,
    json: bool,
) -> Result<Outcome> {
    let (more, rules) = (more::settings(cfg)?, settings(cfg)?);
    let tree = git::work_tree::locate(here)?
        .ok_or_else(|| anyhow!("{} is in no git work tree", here.display()))?;
    let mut paths = BTreeSet::new();
    for path in asked.paths {
        let listed = git::listed_under(here, &[&git::literal(path)])?;
        if listed.is_empty() {
            return Ok(refused(&format!("git lists no file under `{path}`")));
        }
        paths.extend(listed);
    }
    let found = Found::of(tree.root(), &paths, asked.from)?;
    let passed = found.passed_over();
    if found.held.is_empty() {
        return Ok(refused(&format!("the text is in no file there{passed}")));
    }

    // the edit would refuse it on the second call, after the first had offered it
    if let Some(why) = found
        .held
        .iter()
        .find_map(|file| validate_path(&file.path).err())
    {
        return Ok(refused(&format!("{why}, and nothing was written")));
    }

    let record = (RECORD_PATH.to_string(), RECORD_VERB.to_string());
    for (spec, verb) in rules.written_by.iter().chain([(&record.0, &record.1)]) {
        let its = git::listed_under(tree.root(), &[spec])?;
        let held = found
            .held
            .iter()
            .find(|file| its.binary_search(&file.path).is_ok());
        if let Some(file) = held {
            return Ok(refused(&format!(
                "`{}` is written by `{verb}` alone, and nothing was written",
                file.path
            )));
        }
    }

    let places: usize = found.held.iter().map(|file| file.places.len()).sum();
    let count = format!(
        "{} in {}",
        counted(places, "place"),
        counted(found.held.len(), "file")
    );
    let mark = found.mark(asked.from, asked.to);
    if let Some(shown) = asked.write {
        if shown != mark {
            return Ok(refused(&format!(
                "`{shown}` is not the mark of what is there now, {count}, so nothing was written"
            )));
        }
    }

    let here = here.canonicalize().unwrap_or_else(|_| here.to_path_buf());
    let mut files = Vec::new();
    let mut lines = String::new();
    for file in &found.held {
        let path = relative_from(&here, &tree.root().join(&file.path));
        let path = path.to_string_lossy().into_owned();
        let (line, text) = file.first(asked.from);
        let places = file.places.len();
        lines.push_str(&match asked.write {
            Some(_) => format!("{path}\n"),
            None => format!("{path}:{line} ({places}): {text}\n"),
        });
        files.push(InFile {
            path,
            places,
            line,
        });
    }
    let document = Document {
        places,
        written: asked.write.is_some(),
        mark: mark.to_string(),
        not_text: found.not_text,
        not_there: found.not_there,
        files,
    };
    if asked.write.is_some() {
        if let Err(why) = write(tree.root(), found.held, asked.from, asked.to) {
            return Ok(refused(&why.to_string()));
        }
    }
    if json {
        let text = serde_json::to_string_pretty(&document)? + "\n";
        return more::said(root, &more, Cut::Never, &Answer::of(text));
    }
    if document.written {
        let answer = Answer::of(format!("replaced {count}{passed}\n{lines}"));
        return more::said(root, &more, Cut::AtTheCap, &answer);
    }
    let paths = asked.paths.iter().map(|path| Word::read(path));
    let line = Line::<Replace, set![Homma]>::new()
        .with_value::<FromText, _>(Word::read(asked.from)?)
        .with_value::<ToText, _>(Word::read(asked.to)?)
        .with_value::<Write, _>(Word::read(&document.mark)?)
        .operands(paths.collect::<Result<_, _>>()?)?
        .typed();
    let answer =
        Answer::of(format!("{count}, nothing written{passed}\n{lines}")).choice("write them", line);
    more::said(root, &more, Cut::AtTheCap, &answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Three files of `old`, and what is found of it in them.
    fn three() -> (tempfile::TempDir, Found) {
        let dir = tempfile::tempdir().unwrap();
        let paths: BTreeSet<String> = ["a", "b", "c"].map(str::to_string).into();
        for path in &paths {
            std::fs::write(dir.path().join(path), "old\n").unwrap();
        }
        let found = Found::of(dir.path(), &paths, "old").unwrap();
        (dir, found)
    }

    fn texts(dir: &Path) -> [String; 3] {
        ["a", "b", "c"].map(|path| std::fs::read_to_string(dir.join(path)).unwrap())
    }

    // Mutation that fails it: each file written as it is reached, which leaves the first changed.
    #[test]
    fn a_file_changed_after_its_places_were_found_leaves_every_file_as_it_was() {
        let (dir, found) = three();
        std::fs::write(dir.path().join("b"), "an old one\n").unwrap();
        let why = write(dir.path(), found.held, "old", "new").unwrap_err();
        assert!(why.to_string().contains('b'), "{why}");
        assert_eq!(texts(dir.path()), ["old\n", "an old one\n", "old\n"]);
        // the control: with nothing changed the three are written
        let (dir, found) = three();
        write(dir.path(), found.held, "old", "new").unwrap();
        assert_eq!(texts(dir.path()), ["new\n"; 3]);
    }

    // Mutation that fails it: a mark of the count, of the texts alone, or of the parts run together.
    #[test]
    fn a_mark_is_of_both_texts_and_of_every_file_with_a_place() {
        let (dir, found) = three();
        let mark = found.mark("old", "new");
        assert_eq!(mark, three().1.mark("old", "new"));
        assert_ne!(mark, found.mark("old", "newer"));
        assert_ne!(found.mark("ab", "c"), found.mark("a", "bc"));
        std::fs::write(dir.path().join("c"), "old \n").unwrap();
        let paths: BTreeSet<String> = ["a", "b", "c"].map(str::to_string).into();
        let changed = Found::of(dir.path(), &paths, "old").unwrap();
        assert_ne!(mark, changed.mark("old", "new"));
    }
}
