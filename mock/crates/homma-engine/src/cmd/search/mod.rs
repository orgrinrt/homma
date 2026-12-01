//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma search <words>`: one question across every index the workspace holds.
//!
//! A layer over the indexes and nothing more: the command that writes them, `[search] command`,
//! opens each, brings it current, asks it by its own ranking and fuses the answers by rank, once per
//! search, in [`command`]. What is homma's is which indexes exist and what each is called, in
//! [`discover`], what is asked, in [`preset`], how each index's state is said, in [`current`], and
//! the printing, in [`out`]. homma links no index crate.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use anyhow::{Result, anyhow};
use homma_api::SummaryConfig;

use crate::cli::OutputFormat;
use crate::cmd::Outcome;
use crate::cmd::summary::{self, OneShot, Pass};
use crate::output::emit;

pub mod command;
pub mod current;
pub mod discover;
pub mod out;
pub mod preset;

use command::Answer;
use discover::Place;
pub use out::{HitOut, IndexOut, SearchOut};
pub use preset::Asked;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_command;
#[cfg(test)]
mod tests_presets;

/// `homma search`: discover the indexes under `root`, ask the command, print the answer. Fails as
/// a reported failure when no index answered.
///
/// # Errors
/// A name `only` gives that no index carries, and every refusal of the command's.
pub fn run(
    root: &Path,
    command: &str,
    places: Vec<Place>,
    asked: &Asked,
    limit: usize,
    summarise: Option<&SummaryConfig>,
    format: OutputFormat,
) -> Result<Outcome> {
    let places = discover::narrowed(places, &asked.only)?;
    let model = summarise.map(summary::call::Command::from);
    let summarise = summarise.zip(model.as_ref());
    let out = answer(
        &places,
        asked,
        limit,
        summarise,
        SystemTime::now(),
        |args| command::run(command, root, args),
    )?;
    emit(&out, format)?;
    Ok(if out.indexes.iter().any(|i| i.answered) {
        Outcome::Ok
    } else {
        Outcome::ReportedFailure
    })
}

/// How many hits a question gives where `--limit` is not given.
pub const QUESTION_LIMIT: usize = 10;

/// The pass a search goes through: the `[summary]` table `settings` reads where `--summarise`
/// asked for it, whatever it says, so it says why where it is off; and for a listing, which is
/// large by design, wherever the table has it on. `settings` is read only where one of the two may
/// want it.
///
/// # Errors
/// What `settings` gives.
pub fn pass_for(
    asked: &Asked,
    summarise: bool,
    settings: impl FnOnce() -> Result<SummaryConfig>,
) -> Result<Option<SummaryConfig>> {
    if !summarise && !asked.lists() {
        return Ok(None);
    }
    Ok(Some(settings()?).filter(|s| summarise || s.enabled))
}

/// [`ask`], and where `summarise` is given, its hits through the pass with that table and model.
///
/// # Errors
/// What `asks` refuses.
pub fn answer<M: OneShot>(
    places: &[Place],
    asked: &Asked,
    limit: usize,
    summarise: Option<(&SummaryConfig, &M)>,
    now: SystemTime,
    asks: impl FnOnce(&[String]) -> Result<Answer, String>,
) -> Result<SearchOut> {
    Ok(summarised(ask(places, asked, limit, now, asks)?, summarise))
}

/// `out` with its hits through the pass, where `summarise` is given; a search with no hits makes no
/// call.
fn summarised<M: OneShot>(
    mut out: SearchOut,
    summarise: Option<(&SummaryConfig, &M)>,
) -> SearchOut {
    if let Some((settings, model)) = summarise {
        if out.hits.is_empty() {
            out.take(Pass::none(
                "summary: there were no hits to summarise, so no call was made".to_string(),
            ));
            return out;
        }
        out.take(summary::pass_with(
            settings,
            model,
            &out.brief(),
            &out.hits_text(),
        ));
    }
    out
}

/// Ask `asked` of every place that is not shut through `asks`, which runs the command with the
/// arguments handed to it, at most `limit` hits, and shape the answer: a question's hits by rank,
/// a listing's by the day each last changed, with its age; a line per place in the order given.
/// With no place to hand over, the command is not run.
///
/// # Errors
/// What `asks` refuses, in its words.
pub fn ask(
    places: &[Place],
    asked: &Asked,
    limit: usize,
    now: SystemTime,
    asks: impl FnOnce(&[String]) -> Result<Answer, String>,
) -> Result<SearchOut> {
    let lists = asked.lists();
    let places: Vec<Place> = places.iter().map(named_whole).collect();
    let handed: Vec<&Place> = places.iter().filter(|p| p.shut.is_none()).collect();
    let answer = if handed.is_empty() {
        None
    } else {
        Some(asks(&command::args(&handed, asked, limit)).map_err(|e| {
            match &asked.preset {
                Some(name) => anyhow!("the search under the preset `{name}`: {e}"),
                None => anyhow!(e),
            }
        })?)
    };
    let (hits, indexes, today, words_only) = match answer {
        Some(a) => {
            let words_only = (!a.embedder.loaded).then(|| {
                let why = a
                    .embedder
                    .why
                    .unwrap_or_else(|| "no reason given".to_string());
                format!(
                    "asked by its words: `{}` did not load: {why}",
                    a.embedder.model
                )
            });
            (a.hits, a.indexes, a.today, words_only)
        },
        None => (Vec::new(), Vec::new(), today(now), None),
    };
    let hits = hits
        .into_iter()
        .map(|h| {
            let (date, age) = if lists {
                (
                    h.changed.and_then(date_of),
                    h.changed.map(|d| self::age(today - d)),
                )
            } else {
                (h.day.and_then(date_of), None)
            };
            HitOut {
                index: h.index,
                path: h.path,
                line: h.line,
                class: h.class,
                date,
                age,
                excerpt: h.excerpt,
                rank: h.rank,
                score: h.score,
                copies: h
                    .copies
                    .into_iter()
                    .map(|c| format!("{}:{}", c.index, c.path))
                    .collect(),
            }
        })
        .collect::<Vec<HitOut>>();
    let cut = (lists && hits.len() == limit).then_some(limit);
    let indexes = places
        .iter()
        .map(|p| {
            let said = indexes.iter().find(|i| i.name == p.name);
            let mut line = index_out(p, said, now);
            if let Some(note) = words_only.as_ref().filter(|_| line.answered) {
                line.notes.push(note.clone());
            }
            line
        })
        .collect();
    Ok(SearchOut {
        question: asked.words.clone(),
        preset: asked.preset.clone(),
        filters: asked.filters(),
        listing: lists,
        cut,
        hits,
        indexes,
        summary: None,
        summary_note: None,
    })
}

/// So many days before today, in words.
#[must_use]
pub fn age(days: i64) -> String {
    match days {
        0 => "today".to_string(),
        1 => "1 day ago".to_string(),
        n => format!("{n} days ago"),
    }
}

/// The line of one place: how it answered as the command said, or why it did not, how current it
/// was made, and when its file was last written as of `now`. A shut place, or one the command said
/// nothing of, did not answer.
#[must_use]
pub fn index_out(p: &Place, said: Option<&command::Index>, now: SystemTime) -> IndexOut {
    // A file written while the question ran is newer than `now`, and was written just now.
    let written = p
        .shut
        .is_none()
        .then(|| written(&p.index))
        .flatten()
        .map(|t| ago(now.duration_since(t).unwrap_or_default()));
    let mut notes = p.notes.clone();
    let shut = |notes: Vec<String>, why: String| {
        let mut notes = notes;
        notes.push(why);
        IndexOut {
            name: p.name.clone(),
            file: p.index.display().to_string(),
            answered: false,
            documents: None,
            model: None,
            meaning: false,
            written: written.clone(),
            currency: None,
            notes,
        }
    };
    if let Some(why) = &p.shut {
        // A place that is shut is said in its own words.
        return shut(notes, why.clone());
    }
    let Some(i) = said else {
        return shut(notes, "the command said nothing of it".to_string());
    };
    let (currency, more) = current::of(&i.state, p.build.as_deref());
    if !i.answered {
        notes.push(i.why.clone().unwrap_or_else(|| "not asked".to_string()));
    }
    notes.extend(i.caveats.iter().cloned());
    notes.extend(more);
    IndexOut {
        name: p.name.clone(),
        file: p.index.display().to_string(),
        answered: i.answered,
        documents: i.answered.then_some(i.documents).flatten(),
        model: i.answered.then(|| i.model.clone()).flatten(),
        meaning: i.answered && i.asked_by.as_deref() == Some("meaning"),
        written,
        currency,
        notes,
    }
}

/// `now` as days since 1970-01-01, in UTC.
#[must_use]
pub fn today(now: SystemTime) -> i64 {
    let since_epoch = now
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default();
    i64::try_from(since_epoch.as_secs() / 86_400).unwrap_or(0)
}

/// When the index file or the log written ahead of it last changed, whichever is later.
fn written(index: &Path) -> Option<SystemTime> {
    let mut wal = index.as_os_str().to_owned();
    wal.push("-wal");
    [index.to_path_buf(), PathBuf::from(wal)]
        .iter()
        .filter_map(|f| std::fs::metadata(f).and_then(|m| m.modified()).ok())
        .max()
}

/// A span as the coarsest unit that says it.
fn ago(d: Duration) -> String {
    let s = d.as_secs();
    match s {
        0 .. 120 => format!("{s} s ago"),
        120 .. 7_200 => format!("{} min ago", s / 60),
        7_200 .. 172_800 => format!("{} h ago", s / 3_600),
        _ => format!("{} days ago", s / 86_400),
    }
}

/// A day since 1970-01-01 as `YYYY-MM-DD`.
fn date_of(day: i64) -> Option<String> {
    let t = jiff::Timestamp::from_second(day.checked_mul(86_400)?).ok()?;
    Some(t.to_zoned(jiff::tz::TimeZone::UTC).date().to_string())
}

/// `p`, or where its name holds `=`, which the command reads as the end of the name, the same place
/// shut with why.
fn named_whole(p: &Place) -> Place {
    if p.shut.is_none() && p.name.contains('=') {
        return Place {
            shut: Some(format!(
                "its name holds `=`, which the command reads as the end of a name, so `{}` is not \
                 handed to it",
                p.name
            )),
            ..p.clone()
        };
    }
    p.clone()
}
