//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a search prints: its hits, a line per index, and the summary in their place where there is
//! one, in the JSON and as a person reads it. The summary is a model's, so to a person the frame prints
//! it, and what is homma's own here follows it.

use std::io::Write;

use serde::Serialize;

use super::beside::BesideOut;
use super::current::Currency;
use super::framed::Answered;
use super::preset;
use crate::cmd::more::quoted::{spelled, spelled_under};
use crate::cmd::summary::Pass;
use crate::output::HumanRender;

/// One hit, as printed.
#[derive(Debug, Serialize)]
pub struct HitOut {
    /// The index it came from.
    pub index:   String,
    pub path:    String,
    pub line:    usize,
    /// Who wrote it, where the index knows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class:   Option<String>,
    /// The day it was written, where the index knows; in a listing, the last day it changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date:    Option<String>,
    /// How many days before today that was, in a listing, where the day is known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub age:     Option<String>,
    pub excerpt: String,
    /// Its rank in its own index's answer.
    pub rank:    usize,
    pub score:   f64,
    /// The same document in other indexes, as `index:path`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub copies:  Vec<String>,
}

/// One index, and how it took the question.
#[derive(Debug, Serialize)]
pub struct IndexOut {
    pub name:      String,
    pub file:      String,
    pub answered:  bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documents: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model:     Option<String>,
    pub meaning:   bool,
    /// How long ago the file was last written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub written:   Option<String>,
    /// How current it was made before it was asked, where its file opened.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency:  Option<Currency>,
    /// Why it was not asked, or what it could not answer.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes:     Vec<String>,
}

/// The answer.
#[derive(Debug, Serialize)]
pub struct SearchOut {
    /// The question's words; empty, and absent from the JSON, for a listing.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub question:     String,
    /// The preset taken, where one was.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preset:       Option<String>,
    /// The filters applied, each `<field>=<values>`, where any were.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub filters:      Vec<String>,
    /// Whether it was a listing, as the index crate's question said.
    #[serde(skip)]
    pub listing:      bool,
    /// The limit, where a listing's hits reached it and so may have been cut there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cut:          Option<usize>,
    pub hits:         Vec<HitOut>,
    /// What stands beside the hits, a group a preset, where any is named.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub beside:       Vec<BesideOut>,
    pub indexes:      Vec<IndexOut>,
    /// The hits summarised, which the frame prints in their place, where `--summarise` asked and there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary:      Option<String>,
    /// Why `--summarise` gave no summary, where it did not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary_note: Option<String>,
    /// Why the question was not read as a citation, where it is written as one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uncited:      Option<String>,
}

impl SearchOut {
    /// The brief the hits are summarised for.
    #[must_use]
    pub fn brief(&self) -> String {
        let said = self.said();
        if self.lists() {
            return format!(
                "everything {said} keeps across the workspace's indexes: what changed where, the \
                 last to change first"
            );
        }
        format!(
            "the hits of a search for \"{}\"{}: which places answer it and what each says",
            self.question,
            kept_by(&said)
        )
    }

    /// Whether it is a listing, which asks no words.
    #[must_use]
    pub const fn lists(&self) -> bool {
        self.listing
    }

    /// Its preset and filters as said in a sentence; empty where it has neither.
    #[must_use]
    pub fn said(&self) -> String {
        preset::said(self.preset.as_deref(), &self.filters)
    }

    /// The hits as printed, the text the pass reads.
    #[must_use]
    pub fn hits_text(&self) -> String {
        let mut text = Vec::new();
        // Writing to a vector does not fail.
        let _ = self.render_hits(&mut text);
        String::from_utf8_lossy(&text).into_owned()
    }

    /// Take what the pass gave: the summary, or the reason there is none.
    pub fn take(&mut self, pass: Pass) {
        self.summary = pass.summary;
        self.summary_note = pass.note;
    }

    /// How many of the indexes were not asked, and how many were asked as they stood and are not known to
    /// hold every file; empty where each was asked and is current.
    fn unread(&self) -> String {
        let all = self.indexes.len();
        let shut = self.indexes.iter().filter(|i| !i.answered).count();
        let behind = self
            .indexes
            .iter()
            .filter(|i| i.answered && i.currency.as_ref().is_some_and(|c| !c.is_current()))
            .count();
        let not_asked = if shut == 1 { "was not asked" } else { "were not asked" };
        let as_stood =
            if behind == 1 { "was asked as it stood" } else { "were asked as they stood" };
        match (shut, behind) {
            (0, 0) => String::new(),
            (_, 0) => format!("; {shut} of the {all} indexes {not_asked}, as said below"),
            (0, _) => format!("; {behind} of the {all} indexes {as_stood}, as said below"),
            _ => {
                format!(
                    "; {shut} of the {all} indexes {not_asked} and {behind} {as_stood}, as said below"
                )
            },
        }
    }

    fn render_hits(&self, out: &mut dyn Write) -> std::io::Result<()> {
        if self.hits.is_empty() {
            let asked = self.indexes.iter().any(|i| i.answered);
            let unread = self.unread();
            let (said, question) = (spelled(&self.said()), spelled(&self.question));
            match (self.lists(), asked) {
                (true, true) => writeln!(out, "nothing any index holds is kept by {said}{unread}")?,
                (true, false) => {
                    writeln!(
                        out,
                        "no index could be asked for what {said} keeps; each is named below with \
                         why"
                    )?;
                },
                (false, true) => {
                    writeln!(
                        out,
                        "nothing in any index answers `{question}`{}{unread}",
                        kept_by(&said)
                    )?;
                },
                (false, false) => {
                    writeln!(
                        out,
                        "no index could be asked `{question}`{}; each is named below with why",
                        kept_by(&said)
                    )?;
                },
            }
        }
        render_each(&self.hits, out)
    }
}

/// Each of `hits`: its index, its place and what is said of it, then its excerpt and its copies.
pub(super) fn render_each(hits: &[HitOut], out: &mut dyn Write) -> std::io::Result<()> {
    let names: Vec<String> = hits.iter().map(|h| spelled(&h.index)).collect();
    let width = names.iter().map(String::len).max().unwrap_or(0);
    for (h, name) in hits.iter().zip(&names) {
        let mut said = Vec::new();
        if let Some(c) = &h.class {
            said.push(c.clone());
        }
        if let Some(d) = &h.date {
            said.push(d.clone());
        }
        if let Some(a) = &h.age {
            said.push(a.clone());
        }
        let said = if said.is_empty() { String::new() } else { format!("  ({})", said.join(", ")) };
        writeln!(out, "{name:width$}  {}:{}{said}", spelled(&h.path), h.line)?;
        writeln!(out, "{:width$}      {}", "", spelled(&h.excerpt))?;
        for c in &h.copies {
            writeln!(out, "{:width$}      also {}", "", spelled(c))?;
        }
    }
    Ok(())
}

/// ` kept by <said>`, or nothing where nothing is said.
fn kept_by(said: &str) -> String {
    if said.is_empty() { String::new() } else { format!(" kept by {said}") }
}

impl Answered for SearchOut {
    fn made(&self) -> Option<&str> {
        self.summary.as_deref()
    }
}

impl HumanRender for SearchOut {
    fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
        if let Some(why) = &self.uncited {
            writeln!(out, "{}", spelled(why))?;
        }
        if self.summary.is_none() {
            self.render_hits(out)?;
        }
        if let Some(n) = &self.summary_note {
            writeln!(out, "{}", spelled_under(n, "  "))?;
        }
        if let Some(n) = self.cut {
            writeln!(
                out,
                "cut at the limit, {n}: more may be kept, so raise it with `--limit`, or \
                 `listing_limit` under `[search]`"
            )?;
        }
        for group in &self.beside {
            group.render("BESIDE", out)?;
        }
        writeln!(out)?;
        writeln!(out, "INDEXES")?;
        let names: Vec<String> = self.indexes.iter().map(|i| spelled(&i.name)).collect();
        let width = names.iter().map(String::len).max().unwrap_or(0);
        for (i, name) in self.indexes.iter().zip(&names) {
            let mut when = i
                .written
                .as_deref()
                .map(|w| format!(", written {w}"))
                .unwrap_or_default();
            if let Some(c) = &i.currency {
                when.push_str(", ");
                when.push_str(&spelled(&c.said()));
            }
            if i.answered {
                let by = match (self.lists(), i.meaning) {
                    (true, _) => "listed by the days they changed",
                    (false, true) => "asked by words and meaning",
                    (false, false) => "asked by words",
                };
                write!(
                    out,
                    "  {name:width$}  {} documents, `{}` vectors, {by}{when}",
                    i.documents.unwrap_or(0),
                    spelled(i.model.as_deref().unwrap_or(""))
                )?;
            } else {
                write!(out, "  {name:width$}  not asked{when}")?;
            }
            let indent = " ".repeat(width + 6);
            for n in &i.notes {
                write!(out, "\n{indent}{}", spelled_under(n, &indent))?;
            }
            writeln!(out)?;
        }
        Ok(())
    }
}
