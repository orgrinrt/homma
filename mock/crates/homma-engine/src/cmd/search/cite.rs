//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A question that is a citation: one word that names a place, as a reference path `letkajenkka`
//! reads or as a file's path with a line or a heading, and the place it names. What a step names is
//! the one thing here: an entry of a directory, or a heading of a file, by its name folded as a step
//! is written.

use std::fs::File;
use std::io::{BufRead, BufReader, Read as _, Write};
use std::num::{NonZeroU64, NonZeroUsize};
use std::path::{Path, PathBuf};

use letkajenkka::{Query, Selector, into_option, into_result};
use pulldown_cmark::{Event, OffsetIter, Options, Parser, Tag, TagEnd};
use serde::Serialize;

use super::framed::Answered;
use crate::cli::values::Form;
use crate::cmd::more::quoted::spelled;
use crate::output::HumanRender;

/// Git's own directory, which no step names an entry of and no path goes through.
const GIT: &str = ".git";

/// The extension of a file of markdown.
const MARKDOWN: &str = "md";

/// The directories a citation is looked for in.
#[derive(Debug, Clone)]
pub struct Bases {
    /// The directory the question is asked in.
    pub here:      PathBuf,
    /// The workspace root, where there is a workspace.
    pub root:      Option<PathBuf>,
    /// Each corpus by the last part of its name, folded, and its directory.
    pub corpora:   Vec<(String, PathBuf)>,
    /// How many bytes of a file are read for a place in it.
    pub max_bytes: NonZeroU64,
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
    /// The limit, where there were more places than that.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cut:      Option<usize>,
}

impl Answered for CiteOut {}

impl HumanRender for CiteOut {
    fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
        for place in &self.places {
            writeln!(out, "{}:{}", spelled(&place.path), place.line)?;
            writeln!(out, "    {}", spelled(&place.text))?;
        }
        if let Some(n) = self.cut {
            writeln!(out, "{}", super::cut_at(n))?;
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

/// What is left of a citation at a file: nothing, a line counted from one, or a heading's name folded.
enum Within {
    Whole,
    Line(NonZeroUsize),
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
/// comes before is a path by its slash or its dot, so a word with a `#` or a `:` is a word. A column
/// after the line is passed over.
fn path(question: &str) -> Option<(PathBuf, Within)> {
    let (path, within) = match question.rsplit_once('#') {
        Some((path, heading)) => (path, Within::Heading(step(heading))),
        None => {
            let (path, last) = question.rsplit_once(':')?;
            let last = last.parse().ok()?;
            let before = path.rsplit_once(':');
            match before.and_then(|(path, line)| Some((path, line.parse().ok()?))) {
                Some((path, line)) => (path, Within::Line(line)),
                None => (path, Within::Line(last)),
            }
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
                    match usize::try_from(*line).ok().and_then(NonZeroUsize::new) {
                        Some(line) => Within::Line(line),
                        None => continue,
                    }
                },
                _ => continue,
            };
            found.extend(within_file(&entry.path(), &within, bases));
        }
    }
}

fn pathed(path: &Path, within: &Within, bases: &Bases) -> Vec<Cited> {
    if in_git(path) {
        return Vec::new();
    }
    std::iter::once(&bases.here)
        .chain(&bases.root)
        .map(|dir| (dir, dir.join(path)))
        .filter(|(dir, file)| !leads_into_git(dir, file))
        .find_map(|(_, file)| within_file(&file, within, bases))
        .into_iter()
        .collect()
}

fn in_git(path: &Path) -> bool {
    path.iter().any(|part| part == GIT)
}

/// Whether `file`, its links followed, is in git's own directory, but for one `dir` is itself in.
fn leads_into_git(dir: &Path, file: &Path) -> bool {
    let Ok(file) = file.canonicalize() else {
        return false;
    };
    let below = dir.canonicalize().ok();
    in_git(
        below
            .and_then(|dir| file.strip_prefix(dir).ok())
            .unwrap_or(&file),
    )
}

/// The place `within` the file `file`, none where it is no file that reads or holds no such line or
/// heading that ends within the bytes read. Only a file of markdown has headings: a comment of another
/// kind of file begins as one does.
fn within_file(file: &Path, within: &Within, bases: &Bases) -> Option<Cited> {
    let (text, line) = match within {
        Within::Whole if is_markdown(file) => {
            let text = text_of(file, None, bases.max_bytes)?;
            let line = opening(&text);
            (text, line)
        },
        Within::Whole => (text_of(file, Some(NonZeroUsize::MIN), bases.max_bytes)?, 1),
        Within::Line(line) => (text_of(file, Some(*line), bases.max_bytes)?, line.get()),
        Within::Heading(name) if is_markdown(file) => {
            let text = text_of(file, None, bases.max_bytes)?;
            let line = heading(&text, name)?;
            (text, line)
        },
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
            // An empty file, which its name alone still names.
            None if matches!(within, Within::Whole) => String::new(),
            None => return None,
        },
    })
}

/// The whole lines of `file` to its line `to`, or to its end, that end within its first `most` bytes, less
/// the byte order mark it may open with;
/// none where it is no file that reads, or no line of it ends there. One that says it has no size is not
/// opened: a system's own files say so, and the reading of one may not end.
fn text_of(file: &Path, to: Option<NonZeroUsize>, most: NonZeroU64) -> Option<String> {
    let size = file.metadata().ok().filter(|held| held.is_file())?.len();
    let mut text = Vec::new();
    if size > 0 {
        let mut held = BufReader::new(File::open(file).ok()?.take(most.get()));
        let mut left = to.map_or(usize::MAX, NonZeroUsize::get);
        while left > 0 && held.read_until(b'\n', &mut text).ok()? > 0 {
            left -= 1;
        }
    }
    if size > most.get() {
        text.truncate(text.iter().rposition(|b| *b == b'\n')? + 1);
    }
    let text = String::from_utf8_lossy(&text);
    Some(text.strip_prefix('\u{feff}').unwrap_or(&text).to_string())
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

/// Where the settings that `text` opens with end, which is its start where it opens with none.
fn after_settings(text: &str) -> usize {
    let blocks = Options::ENABLE_YAML_STYLE_METADATA_BLOCKS
        | Options::ENABLE_PLUSES_DELIMITED_METADATA_BLOCKS;
    match Parser::new_ext(text, blocks).into_offset_iter().next() {
        Some((Event::Start(Tag::MetadataBlock(_)), at)) => at.end,
        _ => 0,
    }
}

/// The line `text` is named at as a whole: the first that holds anything after the settings it opens
/// with, and its first where it opens with none or holds nothing else.
fn opening(text: &str) -> usize {
    let settings = after_settings(text);
    match text[settings ..].find(|c: char| !c.is_whitespace()) {
        Some(at) if settings > 0 => line_at(text, settings + at),
        _ => 1,
    }
}

/// The line of `text` the byte `at` is on.
fn line_at(text: &str, at: usize) -> usize {
    text[.. at].matches('\n').count() + 1
}

/// The line of the first heading of `text` whose words fold to `name`, the settings it opens with left
/// out.
fn heading(text: &str, name: &str) -> Option<usize> {
    let settings = after_settings(text);
    let mut events: OffsetIter<'_, _> = Parser::new(&text[settings ..]).into_offset_iter();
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
            return Some(line_at(text, settings + at.start));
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

/// The places `question` names where it is a citation of `bases`, at most `limit` of them; and where it is
/// not, or `form` says what it is, why it was not read as one, none where it is not written as one.
///
/// # Errors
/// That it names no place here, for the answer to say.
pub fn cited(
    question: &str,
    form: Option<Form>,
    limit: Option<usize>,
    bases: &Bases,
) -> Result<CiteOut, Option<String>> {
    if form.is_some() {
        return Err(None);
    }
    match read(question, bases) {
        Read::Places(mut places) => {
            let cut = limit.filter(|limit| places.len() > *limit);
            places.truncate(limit.unwrap_or(usize::MAX));
            Ok(CiteOut {
                question: question.to_string(),
                places,
                cut,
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
