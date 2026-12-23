//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma read <path>`: a file whole, or first what a long one holds.
//!
//! What a file over the threshold gives is chosen in [`Kind::of`], by the ending of its name: prose
//! has an abstract made by a small model ([`made`]) and kept by the file's bytes ([`store`]), code of a
//! language with a parser its outline ([`outline`]), and any other file is printed through the frame.

use std::path::Path;

use anyhow::{Context, Result};
use homma_api::{MoreConfig, ReadConfig, Workspace};
use homma_core::Config;
use kolli::set;
use serde::Serialize;

use crate::cli::values::{FilePath, LineRange, LinesOf};
use crate::cli::{Homma, OutputFormat, read as cli};
use crate::cmd::more::{self, Answer, Cut, Line, Word};
use crate::cmd::{Outcome, summary};

pub mod made;
pub mod outline;
pub mod store;
#[cfg(test)]
mod tests;

use made::{ABSTRACT_BYTES, Made, Maker};
use outline::{Language, Lines};
use store::Stores;

/// Which form of the file was asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asked {
    /// The file where it is short, else what it holds.
    First,
    Lines(LinesOf),
    Summary,
    Whole,
}

/// What a file over the threshold gives.
#[derive(Debug, Clone, Copy)]
enum Kind {
    /// Its abstract.
    Prose,
    /// Its outline.
    Code(Language),
    /// Itself, through the frame.
    Other,
}

impl Kind {
    fn of(name: &str, cfg: &ReadConfig) -> Self {
        if cfg.prose.iter().any(|ending| ending.ends(name)) {
            Self::Prose
        } else {
            Language::of_name(name).map_or(Self::Other, Self::Code)
        }
    }
}

/// The form an answer has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Form {
    Whole,
    Range,
    Abstract,
    Outline,
    Summary,
}

/// The sizes a file is held to, in bytes.
#[derive(Debug, Clone, Copy)]
struct Sizes {
    /// The threshold: up to it a file is printed whole.
    whole: usize,
    /// The frame's cap, the least a choice gives beyond what was printed.
    cap:   usize,
}

/// What is printed of a file.
struct Told {
    form:        Form,
    text:        String,
    cut:         Cut,
    /// Whether an abstract says it holds the whole file.
    holds_whole: Option<bool>,
    /// The lines of an outline's first item.
    first:       Option<Lines>,
    /// Why the text is not what was asked for first, where it is not.
    note:        Option<String>,
    /// What else standard error is told, a line each.
    said:        Vec<String>,
}

impl Told {
    const fn of(form: Form, text: String, cut: Cut) -> Self {
        Self {
            form,
            text,
            cut,
            holds_whole: None,
            first: None,
            note: None,
            said: Vec::new(),
        }
    }

    /// The file through the frame, since `why`.
    fn instead(text: String, why: String) -> Self {
        Self {
            note: Some(why),
            ..Self::of(Form::Whole, text, Cut::AtTheCap)
        }
    }
}

/// The document of `--output json`.
#[derive(Serialize)]
struct Document<'a> {
    path:        &'a str,
    bytes:       usize,
    lines:       usize,
    form:        Form,
    text:        &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    holds_whole: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    note:        Option<&'a str>,
}

/// The `[read]` table of `cfg`, its defaults where there is no manifest or no table.
///
/// # Errors
/// The table does not read.
fn settings(cfg: Option<&Config>) -> Result<ReadConfig> {
    match cfg.and_then(|cfg| cfg.read.as_ref()) {
        Some(table) => table.clone().try_into().context("reading `[read]`"),
        None => Ok(ReadConfig::default()),
    }
}

/// The text of the file at `path`, or why it has none, in a line.
pub(crate) fn text_of(path: &str) -> Result<String, String> {
    let at = Path::new(path);
    let failed = |e: std::io::Error| format!("`{path}`: {e}");
    if !std::fs::metadata(at).map_err(failed)?.is_file() {
        return Err(format!("`{path}` is no file"));
    }
    String::from_utf8(std::fs::read(at).map_err(failed)?)
        .map_err(|_| format!("`{path}` is not UTF-8, so nothing of it is printed"))
}

/// The lines `asked` of `text`, each with its own ending, or that they are past its end.
fn range(path: &str, text: &str, asked: LinesOf) -> Result<String, String> {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let Some(from) = lines
        .get(asked.first - 1 ..)
        .filter(|from| !from.is_empty())
    else {
        return Err(format!(
            "`{path}` has {} lines, and {} is past them",
            lines.len(),
            asked.first
        ));
    };
    let many = asked.last.map_or(from.len(), |last| last - asked.first + 1);
    Ok(from.iter().take(many).copied().collect())
}

/// What `asked` gives of `text`, or why it gives nothing, in a line.
fn told(
    path: &str,
    text: String,
    asked: Asked,
    cfg: &ReadConfig,
    sizes: Sizes,
    maker: impl FnOnce() -> Result<Maker>,
) -> Result<Result<Told, String>> {
    let kind = Kind::of(path, cfg);
    let short = text.len() <= sizes.whole;
    Ok(Ok(match (asked, kind) {
        (Asked::Whole, _) => Told::of(Form::Whole, text, Cut::Never),
        (Asked::Lines(lines), _) => {
            match range(path, &text, lines) {
                Ok(lines) => Told::of(Form::Range, lines, Cut::Never),
                Err(why) => return Ok(Err(why)),
            }
        },
        (Asked::Summary, Kind::Code(_) | Kind::Other) => {
            return Ok(Err(format!(
                "no summary is made of `{path}`, which `prose` under `[read]` does not name as prose"
            )));
        },
        _ if short => Told::of(Form::Whole, text, Cut::Never),
        (Asked::First, Kind::Other) => {
            Told::instead(
                text,
                format!("nothing here outlines `{path}`, so it is as it is"),
            )
        },
        (Asked::First, Kind::Code(language)) => {
            match language.outline(&text, sizes.cap) {
                Ok(outline) => outlined(&text, outline),
                Err(why) => Told::instead(text, format!("no outline of `{path}`: {why}")),
            }
        },
        (Asked::First, Kind::Prose) => {
            let mut maker = maker()?;
            let made = maker.abstract_of(&text);
            let mut told = match made {
                Ok(made) => abstracted(&text, &made),
                Err(why) => Told::instead(text, format!("no abstract of `{path}`: {why}")),
            };
            told.said.extend(maker.not_kept);
            told
        },
        (Asked::Summary, Kind::Prose) => {
            let mut maker = maker()?;
            let mut told = match maker.summary_of(&text) {
                Ok(made) if made.text.len() >= text.len() => {
                    let why = format!("the summary of `{path}` is no shorter than the file");
                    Told {
                        cut: Cut::Never,
                        ..Told::instead(text, why)
                    }
                },
                Ok(made) => Told::of(Form::Summary, made.text, Cut::AtTheCap),
                Err(why) => Told::instead(text, format!("no summary of `{path}`: {why}")),
            };
            told.said.extend(maker.not_kept);
            told
        },
    }))
}

/// The abstract `made` of `text`, less its last line, and what standard error is told of it.
fn abstracted(text: &str, made: &Made) -> Told {
    let (shown, holds) = made::parted(&made.text);
    Told {
        holds_whole: Some(holds),
        said: vec![format!(
            "an abstract, {}, of {} bytes in {} lines",
            if made.kept { "kept" } else { "made now" },
            text.len(),
            text.lines().count()
        )],
        ..Told::of(Form::Abstract, format!("{shown}\n"), Cut::Never)
    }
}

/// The outline `made` of `text`, and what standard error is told of it.
fn outlined(text: &str, made: outline::Outline) -> Told {
    Told {
        first: Some(made.first),
        said: vec![format!(
            "an outline, of {} items in {} bytes and {} lines",
            made.items,
            text.len(),
            text.lines().count()
        )],
        ..Told::of(Form::Outline, made.text, Cut::AtTheCap)
    }
}

/// `homma read`: `path` as `asked`, through the frame. Exit 1 and one line where it gives nothing.
///
/// # Errors
/// A table of the manifest does not read, or the streams cannot be written.
pub fn run(
    root: &Path,
    cfg: Option<(&Config, &Workspace)>,
    path: &str,
    asked: Asked,
    output: OutputFormat,
) -> Result<Outcome> {
    let manifest = cfg.map(|(cfg, _)| cfg);
    let (more, read) = (more::settings(manifest)?, settings(manifest)?);
    let refused = |why: &str| {
        eprintln!("homma: {why}");
        Ok(Outcome::Exit(1))
    };
    let text = match text_of(path) {
        Ok(text) => text,
        Err(why) => return refused(&why),
    };
    let (bytes, lines) = (text.len(), text.lines().count());
    let size = |n: u64| usize::try_from(n).unwrap_or(usize::MAX);
    // Under a cap and an abstract the raw file is hardly longer than the abstract that offers it.
    let cap = size(more.cap_bytes.get());
    let sizes = Sizes {
        whole: size(read.whole_bytes).max(cap.saturating_add(ABSTRACT_BYTES)),
        cap,
    };
    let maker = || {
        Ok(match cfg {
            Some((cfg, ws)) => {
                Maker::of(
                    summary::settings(cfg)?,
                    Some(Stores::of(root, cfg, ws, read.members, Path::new(path))?),
                )
            },
            None => Maker::of(homma_api::SummaryConfig::default(), None),
        })
    };
    let told = match told(path, text, asked, &read, sizes, maker)? {
        Ok(told) => told,
        Err(why) => return refused(&why),
    };
    if matches!(output, OutputFormat::Json) {
        let document = Document {
            path,
            bytes,
            lines,
            form: told.form,
            text: &told.text,
            holds_whole: told.holds_whole,
            note: told.note.as_deref(),
        };
        let text = format!("{}\n", serde_json::to_string(&document)?);
        return printed(root, &more, Cut::Never, &Answer::of(text), &told);
    }
    let mut answer = match told.form {
        Form::Whole | Form::Range | Form::Outline => Answer::of(told.text.clone()),
        Form::Abstract | Form::Summary => Answer::made(told.text.clone()),
    };
    let line = || Line::<cli::Read, set![Homma]>::new();
    let file = || Word::<FilePath>::read(path);
    if let Some(lines) = told.first {
        let lines = Word::<LineRange>::read(&lines.to_string())?;
        let typed = line()
            .with_value::<cli::Lines, _>(lines)
            .operand(file()?)
            .typed();
        answer = answer.choice("the lines of an item, here the first", typed);
    }
    if told.holds_whole == Some(false) {
        let typed = line().with::<cli::Summary, _>().operand(file()?).typed();
        answer = answer.choice("the full summary", typed);
    }
    if matches!(told.form, Form::Abstract | Form::Outline) {
        let typed = line().with::<cli::Whole, _>().operand(file()?).typed();
        answer = answer.choice("the full raw file", typed);
    }
    printed(root, &more, told.cut, &answer, &told)
}

/// `answer` through the frame, then what standard error is told of it.
fn printed(
    root: &Path,
    more: &MoreConfig,
    cut: Cut,
    answer: &Answer,
    told: &Told,
) -> Result<Outcome> {
    let outcome = more::said(root, more, cut, answer)?;
    for line in told.note.iter().chain(&told.said) {
        eprintln!("homma: {line}");
    }
    Ok(outcome)
}
