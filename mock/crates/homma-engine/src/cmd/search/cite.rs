//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A question that is a citation: one word that names a place, as a reference path `letkajenkka`
//! reads or as a file's path with a line or a heading, and the place it names. What a step names is
//! the one thing here: an entry of a directory, or a heading of a file, by its name folded as a step
//! is written.

use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::Result;
use letkajenkka::{Query, Selector, into_option, into_result};
use pulldown_cmark::{Event, OffsetIter, Parser, Tag, TagEnd};
use serde::Serialize;

use crate::cli::OutputFormat;
use crate::cli::values::Form;
use crate::cmd::Outcome;
use crate::output::{HumanRender, emit};

/// Git's own directory, which no step names an entry of.
const GIT: &str = ".git";

/// The extension of a file of markdown.
const MARKDOWN: &str = "md";

/// The directories a citation is looked for in.
#[derive(Debug, Clone, Default)]
pub struct Bases {
    /// The directory the question is asked in.
    pub here:    PathBuf,
    /// The workspace root, where there is a workspace.
    pub root:    Option<PathBuf>,
    /// Each corpus by the last part of its name, folded, and its directory.
    pub corpora: Vec<(String, PathBuf)>,
}

/// One place a citation names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Cited {
    pub path: String,
    pub line: usize,
    pub text: String,
}

/// The places a question names, as printed.
#[derive(Debug, Serialize)]
pub struct CiteOut {
    pub question: String,
    pub places:   Vec<Cited>,
}

impl HumanRender for CiteOut {
    fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
        for place in &self.places {
            writeln!(out, "{}:{}", place.path, place.line)?;
            writeln!(out, "    {}", place.text)?;
        }
        Ok(())
    }
}

/// What a question is, read as a citation.
#[derive(Debug, PartialEq, Eq)]
pub enum Read {
    /// No citation: more than a word, or a word of neither spelling.
    Not,
    /// One that names no place.
    Nowhere,
    Places(Vec<Cited>),
}

/// What is left of a citation at a file: nothing, a line, or a heading's name folded.
enum Within {
    Whole,
    Line(usize),
    Heading(String),
}

/// Whether `question` is written as a citation, of a place that is there or not.
pub fn written(question: &str) -> bool {
    !question.contains(char::is_whitespace)
        && (steps(question).is_some() || path(question).is_some())
}

/// `question` read as a citation, its place looked for in `bases`.
pub fn read(question: &str, bases: &Bases) -> Read {
    if question.is_empty() || question.contains(char::is_whitespace) {
        return Read::Not;
    }
    let places = match steps(question) {
        Some(steps) => referred(&steps, bases),
        None => {
            match path(question) {
                Some((path, within)) => pathed(&path, &within, bases),
                None => return Read::Not,
            }
        },
    };
    if places.is_empty() { Read::Nowhere } else { Read::Places(places) }
}

/// The steps of `question` where it is a reference path of two at least, all of them names but the
/// last, which may be a line.
fn steps(question: &str) -> Option<Vec<Selector<'_>>> {
    let path = into_option(into_result(Query::parse(question)).ok()?.path())?;
    let steps: Vec<Selector<'_>> = path.steps().map(|step| step.selector).collect();
    let (last, before) = steps.split_last()?;
    let named = |s: &Selector<'_>| matches!(s, Selector::Ident(_));
    (!before.is_empty()
        && before.iter().all(named)
        && (named(last) || matches!(last, Selector::Ordinal(_))))
    .then_some(steps)
}

/// The path and what is within it where `question` is a file's path with a line or a heading: what
/// comes before is a path by its slash or its dot, so a word with a `#` or a `:` is a word.
fn path(question: &str) -> Option<(PathBuf, Within)> {
    let (path, within) = match question.rsplit_once('#') {
        Some((path, heading)) => (path, Within::Heading(step(heading))),
        None => {
            let (path, line) = question.rsplit_once(':')?;
            (path, Within::Line(line.parse().ok().filter(|n| *n > 0)?))
        },
    };
    (path.contains(['/', '.']) && !path.contains("::")).then(|| (PathBuf::from(path), within))
}

fn referred(steps: &[Selector<'_>], bases: &Bases) -> Vec<Cited> {
    let mut found = Vec::new();
    if let Some(root) = &bases.root {
        entries(root, steps, bases, &mut found);
        if found.is_empty() {
            if let Some((Selector::Ident(first), rest)) = steps.split_first() {
                for (_, dir) in bases.corpora.iter().filter(|(name, _)| name == first) {
                    entries(dir, rest, bases, &mut found);
                }
            }
        }
    } else {
        entries(&bases.here, steps, bases, &mut found);
    }
    found
}

/// Every place `steps` name from the directory `dir` down, no link followed.
fn entries(dir: &Path, steps: &[Selector<'_>], bases: &Bases, found: &mut Vec<Cited>) {
    let Some((Selector::Ident(first), rest)) = steps.split_first() else {
        return;
    };
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    let mut held: Vec<_> = read
        .filter_map(Result::ok)
        .filter(|e| {
            let name = e.file_name();
            name != GIT && folded(&name.to_string_lossy()) == *first
        })
        .collect();
    held.sort_by_key(std::fs::DirEntry::file_name);
    for entry in held {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            entries(&entry.path(), rest, bases, found);
        } else if kind.is_file() {
            let within = match rest {
                [] => Within::Whole,
                [Selector::Ident(heading)] => Within::Heading((*heading).to_string()),
                [Selector::Ordinal(line)] => {
                    Within::Line(usize::try_from(*line).unwrap_or(usize::MAX))
                },
                _ => continue,
            };
            found.extend(within_file(&entry.path(), &within, bases));
        }
    }
}

fn pathed(path: &Path, within: &Within, bases: &Bases) -> Vec<Cited> {
    std::iter::once(&bases.here)
        .chain(&bases.root)
        .map(|dir| dir.join(path))
        .find_map(|file| within_file(&file, within, bases))
        .into_iter()
        .collect()
}

/// The place `within` the file `file`, none where it is no file that reads or holds no such line or
/// heading. Only a file of markdown has headings: a comment of another kind of file begins as one does.
fn within_file(file: &Path, within: &Within, bases: &Bases) -> Option<Cited> {
    if !file.is_file() {
        return None;
    }
    let text = String::from_utf8_lossy(&std::fs::read(file).ok()?).into_owned();
    let line = match within {
        Within::Whole => 1,
        Within::Line(line) => *line,
        Within::Heading(name) if is_markdown(file) => heading(&text, name)?,
        Within::Heading(_) => return None,
    };
    let base = bases.root.as_ref().unwrap_or(&bases.here);
    Some(Cited {
        path: file
            .strip_prefix(base)
            .or_else(|_| file.strip_prefix(&bases.here))
            .unwrap_or(file)
            .display()
            .to_string(),
        line,
        text: match text.lines().nth(line - 1) {
            Some(said) => super::shortened(said),
            None if line == 1 => String::new(),
            None => return None,
        },
    })
}

/// Whether `file` is of markdown: `md` among the extensions of its name, as `DESIGN.md.tmpl` has it.
fn is_markdown(file: &Path) -> bool {
    file.file_name().is_some_and(|name| {
        name.to_string_lossy()
            .split('.')
            .skip(1)
            .any(|e| e == MARKDOWN)
    })
}

/// The line of the first heading of `text` whose words fold to `name`.
fn heading(text: &str, name: &str) -> Option<usize> {
    let mut events: OffsetIter<'_, _> = Parser::new(text).into_offset_iter();
    while let Some((event, at)) = events.next() {
        if !matches!(event, Event::Start(Tag::Heading { .. })) {
            continue;
        }
        let mut words = String::new();
        for (event, _) in events.by_ref() {
            match event {
                Event::End(TagEnd::Heading(_)) => break,
                Event::Text(said) | Event::Code(said) => words.push_str(&said),
                Event::SoftBreak | Event::HardBreak => words.push(' '),
                _ => {},
            }
        }
        if step(&words) == name {
            return Some(text[.. at.start].matches('\n').count() + 1);
        }
    }
    None
}

/// The name of a file or a directory as a step writes it: less a leading dot and what follows the
/// first dot after it, then as [`step`].
pub fn folded(name: &str) -> String {
    let name = name.strip_prefix('.').unwrap_or(name);
    step(name.split('.').next().unwrap_or(name))
}

/// `words` as a step writes them: small letters and digits, one `_` for each run of anything else and
/// none at either end.
fn step(words: &str) -> String {
    words
        .split(|c: char| !c.is_alphanumeric())
        .filter(|part| !part.is_empty())
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join("_")
}

/// Print the places a citation names.
///
/// # Errors
/// What the printing gives.
pub fn print(places: &CiteOut, format: OutputFormat) -> Result<Outcome> {
    emit(places, format)?;
    Ok(Outcome::Ok)
}

/// The places `question` names where it is a citation of `bases`; and where it is not, or `form` says
/// what it is, why it was not read as one, none where it is not written as one.
///
/// # Errors
/// That it names no place here, for the answer to say.
pub fn cited(question: &str, form: Option<Form>, bases: &Bases) -> Result<CiteOut, Option<String>> {
    if form.is_some() {
        return Err(None);
    }
    match read(question, bases) {
        Read::Places(places) => {
            Ok(CiteOut {
                question: question.to_string(),
                places,
            })
        },
        Read::Not => Err(None),
        Read::Nowhere => {
            Err(Some(format!(
                "`{question}` is written as a citation and names no place that reads here, so it is \
                 searched for"
            )))
        },
    }
}
