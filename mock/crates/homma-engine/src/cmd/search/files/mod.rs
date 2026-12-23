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
use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow};
pub use form::told;
use grep_regex::{RegexMatcher, RegexMatcherBuilder};
use grep_searcher::sinks::Lossy;
use grep_searcher::{BinaryDetection, Searcher, SearcherBuilder};
use ignore::WalkBuilder;
use ignore::overrides::OverrideBuilder;
use nucleo_matcher::pattern::{AtomKind, CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};
use serde::Serialize;

use super::{QUESTION_LIMIT, shortened};
use crate::cli::OutputFormat;
use crate::cli::values::Form;
use crate::cmd::Outcome;
use crate::output::{HumanRender, emit};

/// The most hits a pattern or a glob gives where no limit is asked.
pub const FILES_LIMIT: usize = 100;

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
    /// How many files or directories could not be read, where any could not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unread:   Option<usize>,
    /// Why the question was not read as a citation, where it is written as one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uncited:  Option<String>,
}

impl HumanRender for FilesOut {
    fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
        if let Some(why) = &self.uncited {
            writeln!(out, "{why}")?;
        }
        writeln!(
            out,
            "asked of the files under {}, as {}; `--form` says it otherwise",
            self.dir, self.form
        )?;
        if self.hits.is_empty() {
            writeln!(out, "nothing there answers `{}`", self.question)?;
        }
        for hit in &self.hits {
            match (hit.line, &hit.text) {
                (Some(line), Some(text)) => writeln!(out, "{}:{line}: {text}", hit.path)?,
                _ => writeln!(out, "{}", hit.path)?,
            }
        }
        if let Some(n) = self.cut {
            writeln!(
                out,
                "cut at the limit, {n}: there are more, so raise it with `--limit`"
            )?;
        }
        if let Some(n) = self.unread {
            writeln!(out, "{n} could not be read")?;
        }
        Ok(())
    }
}

/// `question` asked of the files under `dir`, as `form` or the form its shape tells, and printed.
///
/// # Errors
/// An empty question, or one that does not read in its form.
pub fn run(
    dir: &Path,
    question: &str,
    form: Option<Form>,
    limit: Option<usize>,
    uncited: Option<String>,
    format: OutputFormat,
) -> Result<Outcome> {
    let mut out = asked(dir, question, form, limit)?;
    out.uncited = uncited;
    emit(&out, format)?;
    Ok(Outcome::Ok)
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
        unread: (tree.unread > 0).then_some(tree.unread),
        uncited: None,
    })
}

/// The files under a directory, as one search walks them.
struct Tree<'d> {
    dir:    &'d Path,
    unread: usize,
}

impl<'d> Tree<'d> {
    const fn new(dir: &'d Path) -> Self {
        Self {
            dir,
            unread: 0,
        }
    }

    /// Every file, in the order of their paths, handed to `each` until it says to stop.
    fn walk(&mut self, mut each: impl FnMut(&mut Self, &Path) -> bool) {
        let walk = WalkBuilder::new(self.dir)
            .sort_by_file_path(Ord::cmp)
            .build();
        for entry in walk {
            match entry {
                Ok(entry) if entry.file_type().is_some_and(|kind| kind.is_file()) => {
                    if !each(self, entry.path()) {
                        return;
                    }
                },
                Ok(_) => {},
                Err(_) => self.unread += 1,
            }
        }
    }

    /// Each line of `file` that `matcher` takes, handed to `each` until it says to stop.
    fn lines(
        &mut self,
        searcher: &mut Searcher,
        matcher: &RegexMatcher,
        file: &Path,
        mut each: impl FnMut(u64, &str) -> bool,
    ) {
        let sink = Lossy(|line, text| Ok(each(line, text)));
        if searcher.search_path(matcher, file, sink).is_err() {
            self.unread += 1;
        }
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
            let path = tree.shown(file);
            tree.lines(&mut searcher, &matcher, file, |line, text| {
                hits.push(FileHit {
                    path: path.clone(),
                    line: Some(line),
                    text: Some(shortened(text)),
                });
                hits.len() <= limit
            });
            hits.len() <= limit
        });
        Ok(hits)
    }

    /// The files whose path the glob `question` takes, to one past `limit`.
    fn named(&mut self, question: &str, limit: usize) -> Result<Vec<FileHit>> {
        let globs = OverrideBuilder::new(self.dir)
            .add(question)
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

    /// The `limit` lines nearest to the words `question`, best first.
    fn nearest(&mut self, question: &str, limit: usize) -> Result<Vec<FileHit>> {
        let words = Pattern::new(
            question,
            CaseMatching::Smart,
            Normalization::Smart,
            AtomKind::Fuzzy,
        );
        let every = expression("").map_err(|e| unread(Form::Prose, question, &e))?;
        let (mut searcher, mut matcher) = (searcher(), Matcher::new(Config::DEFAULT));
        let (mut chars, mut best) = (Vec::new(), Vec::new());
        self.walk(|tree, file| {
            let path: PathBuf = file.to_path_buf();
            tree.lines(&mut searcher, &every, file, |line, text| {
                if let Some(score) =
                    words.score(Utf32Str::new(text.trim(), &mut chars), &mut matcher)
                {
                    best.push((score, path.clone(), line, shortened(text)));
                    if best.len() > limit.saturating_mul(4).max(64) {
                        keep(&mut best, limit);
                    }
                }
                true
            });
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
