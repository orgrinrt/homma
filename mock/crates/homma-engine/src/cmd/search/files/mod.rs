//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A question asked of the files under a directory, for one asked outside its workspace. The walk and
//! the globs are `ignore`'s, an expression is read by `grep-regex` and searched by `grep-searcher`,
//! and a fuzzy match is scored by `nucleo-matcher`. Each reads the files that are checked out and none
//! reads an object of git's, so a clone that lacks some fetches none of them for a search.

mod form;

use std::cmp::Reverse;
use std::io::Write;
use std::path::{Component, Path, PathBuf};

use anyhow::{Result, anyhow};
pub use form::told;
use grep_regex::{RegexMatcher, RegexMatcherBuilder};
use grep_searcher::{BinaryDetection, Searcher, SearcherBuilder, Sink, SinkMatch};
use ignore::WalkBuilder;
use ignore::overrides::OverrideBuilder;
use nucleo_matcher::pattern::{AtomKind, CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};
use serde::Serialize;

use super::framed::{Answered, Frame};
use super::{QUESTION_LIMIT, shortened};
use crate::cli::values::Form;
use crate::cmd::Outcome;
use crate::cmd::more::quoted::spelled;
use crate::output::HumanRender;

/// The most hits a pattern or a glob gives where no limit is asked.
pub const FILES_LIMIT: usize = 100;

/// How many of the files that could not be read are named to a person.
const UNREAD_SHOWN: usize = 3;

/// One hit: a file, or a line of one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FileHit {
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// The answer.
#[derive(Debug, Serialize)]
pub struct FilesOut {
    pub question: String,
    /// The word `--form` takes for the form it was asked in.
    pub form:     &'static str,
    /// The directory searched.
    pub dir:      String,
    pub hits:     Vec<FileHit>,
    /// The limit, where a pattern's or a glob's hits reached it and more were there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cut:      Option<usize>,
    /// What could not be read, each with why.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unread:   Vec<String>,
    /// Why the question was not read as a citation, where it is written as one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uncited:  Option<String>,
}

impl Answered for FilesOut {}

impl HumanRender for FilesOut {
    fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
        if let Some(why) = &self.uncited {
            writeln!(out, "{}", spelled(why))?;
        }
        writeln!(
            out,
            "asked of the files under {}, as {}; `--form` says it otherwise",
            spelled(&self.dir),
            self.form
        )?;
        if self.hits.is_empty() {
            writeln!(out, "nothing there answers `{}`", spelled(&self.question))?;
        }
        for hit in &self.hits {
            let path = spelled(&hit.path);
            match (hit.line, &hit.text) {
                (Some(line), Some(text)) => writeln!(out, "{path}:{line}: {}", spelled(text))?,
                _ => writeln!(out, "{path}")?,
            }
        }
        if let Some(n) = self.cut {
            writeln!(
                out,
                "cut at the limit, {n}: there are more, so raise it with `--limit`"
            )?;
        }
        for why in self.unread.iter().take(UNREAD_SHOWN) {
            writeln!(out, "not read: {}", spelled(why))?;
        }
        if let Some(more) = self
            .unread
            .len()
            .checked_sub(UNREAD_SHOWN)
            .filter(|n| *n > 0)
        {
            writeln!(out, "and {more} more not read")?;
        }
        Ok(())
    }
}

/// `question` asked of the files under `dir`, as `form` or the form its shape tells, and printed
/// through `frame`.
///
/// # Errors
/// An empty question, one that does not read in its form, or what the printing gives.
pub fn run(
    dir: &Path,
    question: &str,
    form: Option<Form>,
    limit: Option<usize>,
    uncited: Option<String>,
    frame: &Frame<'_>,
) -> Result<Outcome> {
    let mut out = asked(dir, question, form, limit)?;
    out.uncited = uncited;
    frame.say(&out)
}

/// What [`run`] prints.
///
/// # Errors
/// As [`run`].
pub fn asked(
    dir: &Path,
    question: &str,
    form: Option<Form>,
    limit: Option<usize>,
) -> Result<FilesOut> {
    if question.trim().is_empty() {
        return Err(anyhow!(
            "a search outside a workspace takes words; see `homma search --help`"
        ));
    }
    let form = form.unwrap_or_else(|| told(question, |q| expression(q).is_ok()));
    let limit = limit.unwrap_or(match form {
        Form::Prose => QUESTION_LIMIT,
        Form::Pattern | Form::Glob => FILES_LIMIT,
    });
    let mut tree = Tree::new(dir);
    let mut hits = match form {
        Form::Pattern => tree.lines_of(question, limit)?,
        Form::Glob => tree.named(question, limit)?,
        Form::Prose => tree.nearest(question, limit)?,
    };
    // The first two look for one past the limit, to know that there is one.
    let cut = (form != Form::Prose && hits.len() > limit).then_some(limit);
    hits.truncate(limit);
    Ok(FilesOut {
        question: question.to_string(),
        form: form.word(),
        dir: dir.display().to_string(),
        hits,
        cut,
        unread: tree.unread,
        uncited: None,
    })
}

/// The files under a directory, as one search walks them.
struct Tree<'d> {
    dir:    &'d Path,
    unread: Vec<String>,
}

impl<'d> Tree<'d> {
    const fn new(dir: &'d Path) -> Self {
        Self {
            dir,
            unread: Vec::new(),
        }
    }

    /// Every file, in the order of their paths, handed to `each` until it says to stop. Another file
    /// system mounted below is not gone into: a system's own holds files whose reading does not end.
    fn walk(&mut self, mut each: impl FnMut(&mut Self, &Path) -> bool) {
        let walk = WalkBuilder::new(self.dir)
            .same_file_system(true)
            .sort_by_file_path(Ord::cmp)
            .build();
        for entry in walk {
            let entry = match entry {
                Ok(entry) => entry,
                Err(why) => {
                    self.unread.push(why.to_string());
                    continue;
                },
            };
            // An ignore file that reads in part is said beside the entry it is met at.
            if let Some(why) = entry.error() {
                self.unread.push(why.to_string());
            }
            let is_file = entry.file_type().is_some_and(|kind| kind.is_file());
            if is_file && !each(self, entry.path()) {
                return;
            }
        }
    }

    /// Each line of `file` that `matcher` takes, handed to `each` until it says to stop. Whether the
    /// file is text: one found to be binary is none, whatever lines came before.
    fn lines(
        &mut self,
        searcher: &mut Searcher,
        matcher: &RegexMatcher,
        file: &Path,
        each: impl FnMut(u64, &str) -> bool,
    ) -> bool {
        let mut sink = Lines {
            each,
            binary: false,
        };
        if let Err(why) = searcher.search_path(matcher, file, &mut sink) {
            self.unread.push(format!("{}: {why}", self.shown(file)));
        }
        !sink.binary
    }

    fn shown(&self, file: &Path) -> String {
        file.strip_prefix(self.dir)
            .unwrap_or(file)
            .display()
            .to_string()
    }

    /// The lines the expression `question` matches, to one past `limit`.
    fn lines_of(&mut self, question: &str, limit: usize) -> Result<Vec<FileHit>> {
        let matcher = expression(question).map_err(|e| unread(Form::Pattern, question, &e))?;
        let mut searcher = searcher();
        let mut hits = Vec::new();
        self.walk(|tree, file| {
            let (path, before) = (tree.shown(file), hits.len());
            let is_text = tree.lines(&mut searcher, &matcher, file, |line, text| {
                hits.push(FileHit {
                    path: path.clone(),
                    line: Some(line),
                    text: Some(shortened(text)),
                });
                hits.len() <= limit
            });
            if !is_text {
                hits.truncate(before);
            }
            hits.len() <= limit
        });
        Ok(hits)
    }

    /// The files whose path the glob `question` takes, to one past `limit`.
    fn named(&mut self, question: &str, limit: usize) -> Result<Vec<FileHit>> {
        let glob = question.strip_prefix("./").unwrap_or(question);
        if glob.starts_with('!')
            || Path::new(glob)
                .components()
                .any(|c| c == Component::ParentDir)
        {
            let why = "a glob is of paths under the directory the question is asked in";
            return Err(unread(Form::Glob, question, &why));
        }
        let globs = OverrideBuilder::new(self.dir)
            .add(glob)
            .and_then(|globs| globs.build())
            .map_err(|e| unread(Form::Glob, question, &e))?;
        let mut hits = Vec::new();
        self.walk(|tree, file| {
            // Asked of each file and not handed to the walk, where a glob brings back what the
            // ignore files leave out.
            if globs.matched(file, false).is_whitelist() {
                hits.push(FileHit {
                    path: tree.shown(file),
                    line: None,
                    text: None,
                });
            }
            hits.len() <= limit
        });
        Ok(hits)
    }

    /// The `limit` lines nearest to the words `question`, best first. What stands at either end of a
    /// word and is no letter or digit is the sentence's and not the word's.
    fn nearest(&mut self, question: &str, limit: usize) -> Result<Vec<FileHit>> {
        let bare: Vec<&str> = question
            .split_whitespace()
            .map(|word| word.trim_matches(|c: char| !c.is_alphanumeric()))
            .filter(|word| !word.is_empty())
            .collect();
        let words = Pattern::new(
            &if bare.is_empty() { question.to_string() } else { bare.join(" ") },
            CaseMatching::Smart,
            Normalization::Smart,
            AtomKind::Fuzzy,
        );
        let every = expression("").map_err(|e| unread(Form::Prose, question, &e))?;
        let (mut searcher, mut matcher) = (searcher(), Matcher::new(Config::DEFAULT));
        let (mut chars, mut best) = (Vec::new(), Vec::new());
        self.walk(|tree, file| {
            let mut own = Vec::new();
            let is_text = tree.lines(&mut searcher, &every, file, |line, text| {
                let said = Utf32Str::new(text.trim(), &mut chars);
                if let Some(score) = words.score(said, &mut matcher) {
                    own.push((score, file.to_path_buf(), line, shortened(text)));
                }
                true
            });
            if is_text && !own.is_empty() {
                best.append(&mut own);
                keep(&mut best, limit);
            }
            true
        });
        keep(&mut best, limit);
        Ok(best
            .into_iter()
            .map(|(_, file, line, text)| {
                FileHit {
                    path: self.shown(&file),
                    line: Some(line),
                    text: Some(text),
                }
            })
            .collect())
    }
}

/// The lines a search hands on, and whether the file they are of is binary.
struct Lines<F> {
    each:   F,
    binary: bool,
}

impl<F: FnMut(u64, &str) -> bool> Sink for Lines<F> {
    type Error = std::io::Error;

    fn matched(&mut self, _: &Searcher, found: &SinkMatch<'_>) -> Result<bool, Self::Error> {
        let line = found.line_number().unwrap_or_default();
        Ok((self.each)(line, &String::from_utf8_lossy(found.bytes())))
    }

    fn binary_data(&mut self, _: &Searcher, _: u64) -> Result<bool, Self::Error> {
        self.binary = true;
        Ok(false)
    }
}

/// The `limit` best of `held`, best first, those of one score in the order they were met.
fn keep(held: &mut Vec<(u32, PathBuf, u64, String)>, limit: usize) {
    held.sort_by_key(|(score, ..)| Reverse(*score));
    held.truncate(limit);
}

fn expression(text: &str) -> Result<RegexMatcher, grep_regex::Error> {
    RegexMatcherBuilder::new()
        .line_terminator(Some(b'\n'))
        .build(text)
}

/// A searcher that numbers its lines and leaves a file off at its first NUL, which no text holds.
fn searcher() -> Searcher {
    SearcherBuilder::new()
        .line_number(true)
        .binary_detection(BinaryDetection::quit(b'\0'))
        .build()
}

/// The refusal of `question`, which does not read as `form`.
fn unread(form: Form, question: &str, why: &dyn std::fmt::Display) -> anyhow::Error {
    anyhow!(
        "`{question}` was taken for a {} and does not read as one: {why}; `--form` says it otherwise",
        form.word()
    )
}
