//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma search <words>`: one question across every index the workspace holds.
//!
//! A layer over the indexes and nothing more: each is opened through the index crate, brought
//! current by the crate's own refresh, which writes it, in [`current`], asked read only by its own
//! ranking, and the answers fused by rank there. What is homma's is which indexes exist and what
//! each is called, in [`discover`], what is asked, in [`preset`], and the printing, in [`out`]. No member's command is run and
//! no member knows of this.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use anyhow::Result;
use homma_api::SummaryConfig;
use muisti::layer::{self, Across, Member, Question};
use muisti::repo::Words;

use crate::cmd::Outcome;
use crate::cmd::summary::{self, OneShot, Pass};

pub mod beside;
pub mod cite;
pub mod current;
pub mod discover;
pub mod files;
pub mod framed;
pub mod out;
pub mod preset;
pub mod route;

pub use beside::Beside;
pub use cite::cited;
use current::{Brought, Opened};
use discover::Place;
use framed::Frame;
pub use out::{HitOut, IndexOut, SearchOut};
pub use preset::Asked;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_alone;
#[cfg(test)]
mod tests_behind;
#[cfg(test)]
mod tests_beside;
#[cfg(test)]
mod tests_chunker;
#[cfg(test)]
mod tests_cite;
#[cfg(test)]
mod tests_current;
#[cfg(test)]
mod tests_framed;
#[cfg(test)]
mod tests_fresh;
#[cfg(test)]
mod tests_fresh_edges;
#[cfg(test)]
mod tests_named_members;
#[cfg(test)]
mod tests_presets;
#[cfg(test)]
mod tests_spelled;
#[cfg(test)]
mod tests_waits;
#[cfg(test)]
mod tests_worktree;

/// What bounds a run of `homma search`.
#[derive(Debug, Clone, Copy)]
pub struct Bounds {
    /// The most hits it gives.
    pub hits:      usize,
    /// The most seconds it waits for other writers of its indexes.
    pub wait_secs: u64,
}

/// `homma search`: ask the indexes at `places`, and the groups `beside` holds, within `bounds`, and print
/// the answer through `frame`. Fails as a reported failure when no index answered.
///
/// # Errors
/// A name `only` gives that no index carries, or what the printing gives.
pub fn run(
    places: Vec<Place>,
    asked: &Asked,
    bounds: Bounds,
    beside: &Beside,
    summarise: Option<&SummaryConfig>,
    uncited: Option<String>,
    frame: &Frame<'_>,
) -> Result<Outcome> {
    let places = discover::narrowed(places, &asked.only)?;
    let model = summarise.map(summary::call::Asked::from);
    let summarise = summarise.zip(model.as_ref());
    let now = SystemTime::now();
    let mut brought = Brought::waiting(bounds.wait_secs);
    let mut out = answer(
        &places,
        asked,
        bounds.hits,
        beside,
        summarise,
        now,
        &mut brought,
    );
    out.uncited = uncited;
    let printed = frame.say(&out)?;
    Ok(if out.indexes.iter().any(|i| i.answered) {
        printed
    } else {
        Outcome::ReportedFailure
    })
}

/// How much of a line is printed as the text of a place.
const SHOWN: usize = 200;

/// `line` as the text of a place: less the blanks at its ends, and at most [`SHOWN`] characters of it.
fn shortened(line: &str) -> String {
    line.trim().chars().take(SHOWN).collect()
}

/// What is said of an answer that stopped at the limit `n` with more there.
fn cut_at(n: usize) -> String {
    format!("cut at the limit, {n}: there are more, so raise it with `--limit`")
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

/// [`ask`], with the groups of `beside`, and where `summarise` is given, its hits through the pass with
/// that table and model.
pub fn answer<M: OneShot>(
    places: &[Place],
    asked: &Asked,
    limit: usize,
    beside: &Beside,
    summarise: Option<(&SummaryConfig, &M)>,
    now: SystemTime,
    brought: &mut Brought,
) -> SearchOut {
    let mut out = ask(places, asked, limit, now, brought);
    out.beside = beside.of(&out.hits, &out.indexes, now, brought);
    summarised(out, summarise)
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

/// Ask `asked` of every place, one open at a time, at most `limit` hits, and shape the answer: a
/// question's hits by rank, a listing's by the day each last changed, with its age. A place `brought`
/// holds is asked as it stands.
pub fn ask(
    places: &[Place],
    asked: &Asked,
    limit: usize,
    now: SystemTime,
    brought: &mut Brought,
) -> SearchOut {
    let today = today(now);
    let q = Question::new(&asked.words, limit, today, &asked.narrowing);
    let lists = q.lists();
    // How each place was brought current, in the order given; filled as the question reaches it,
    // so each index is refreshed, asked and dropped before the next is opened.
    let mut currencies: Vec<Opened> = Vec::with_capacity(places.len());
    let across: Across = layer::across(
        places.iter().map(|p| {
            let (opened, how) = brought.open(p);
            currencies.push(how);
            (p.name.clone(), opened)
        }),
        &q,
        None::<&mut Words>,
    );
    let hits = across
        .hits
        .into_iter()
        .map(|h| {
            let (date, age) = if lists {
                (
                    h.passage.changed.and_then(date_of),
                    h.passage.changed.map(|d| self::age(today - d)),
                )
            } else {
                (h.passage.day.and_then(date_of), None)
            };
            HitOut {
                index: h.member,
                path: h.passage.path,
                line: h.passage.line,
                class: h.passage.class.map(|c| c.label().to_string()),
                date,
                age,
                excerpt: h.passage.excerpt,
                rank: h.rank,
                score: h.score,
                copies: h
                    .copies
                    .into_iter()
                    .map(|(index, path)| format!("{index}:{path}"))
                    .collect(),
            }
        })
        .collect::<Vec<HitOut>>();
    let cut = (lists && hits.len() == limit).then_some(limit);
    // Each member is one place asked in its turn, so the three are of one length and one order.
    debug_assert_eq!(
        (across.members.len(), currencies.len()),
        (places.len(), places.len())
    );
    let indexes = across
        .members
        .into_iter()
        .zip(places)
        .zip(currencies)
        .map(|((m, p), how)| index_out(m, p, how, now))
        .collect();
    SearchOut {
        question: asked.words.clone(),
        preset: asked.preset.clone(),
        filters: asked.filters(),
        listing: lists,
        cut,
        hits,
        beside: Vec::new(),
        indexes,
        summary: None,
        summary_note: None,
        uncited: None,
    }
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

/// The line of one place: how it answered or why it did not, how current it was made, and when
/// its file was last written as of `now`.
pub fn index_out(m: Member, p: &Place, (currency, caveats): Opened, now: SystemTime) -> IndexOut {
    // A file written while the question ran is newer than `now`, and was written just now.
    let shut = p.shut.is_some();
    let written = (!shut)
        .then(|| written(&p.index))
        .flatten()
        .map(|t| ago(now.duration_since(t).unwrap_or_default()));
    let mut notes = p.notes.clone();
    match m.answered {
        Ok(a) => {
            notes.extend(caveats);
            notes.extend(a.caveats);
            IndexOut {
                name: m.name,
                file: p.index.display().to_string(),
                answered: true,
                documents: Some(a.documents),
                model: Some(a.model),
                meaning: a.meaning,
                written,
                currency,
                notes,
            }
        },
        Err(why) => {
            // A place that is shut is said in its own words; the index crate's error for it is
            // only the stand-in that keeps it a member of the question, and its prefix is not true.
            notes.push(p.shut.clone().unwrap_or(why));
            // What the refusal leaves to do follows the refusal's own words.
            notes.extend(caveats);
            // An index not there is built by its own command, never by the question.
            if let Some(build) = p
                .build
                .as_ref()
                .filter(|_| p.shut.is_none() && !p.index.exists())
            {
                notes.push(format!("built by {build}"));
            }
            IndexOut {
                name: m.name,
                file: p.index.display().to_string(),
                answered: false,
                documents: None,
                model: None,
                meaning: false,
                written,
                currency,
                notes,
            }
        },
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
