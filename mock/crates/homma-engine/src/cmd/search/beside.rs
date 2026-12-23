//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What stands beside an answer: the top hits of each preset a table's `beside` names, asked words under
//! the preset's own fields, and apart from the answer's own. A search asks them its own words.

use std::borrow::Cow;
use std::io::Write;
use std::num::NonZeroUsize;
use std::time::SystemTime;

use anyhow::Result;
use homma_api::SearchConfig;
use serde::Serialize;

use super::current::Brought;
use super::discover::{self, Place};
use super::out::{HitOut, IndexOut, render_each};
use super::{Asked, ask};
use crate::cmd::more::quoted::{spelled, spelled_under};

/// One group, as printed.
#[derive(Debug, Serialize)]
pub struct BesideOut {
    /// The preset that gave it.
    pub preset: String,
    pub hits:   Vec<HitOut>,
    /// Why each index of it that was not asked was not.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes:  Vec<String>,
    /// How far from current each index of it was asked, where it was and the answer has no line for it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub behind: Vec<String>,
}

impl BesideOut {
    /// Its preset after `heading`, then its hits, why it has none, and which of its indexes were not
    /// current; nothing where each was, and held none.
    pub fn render(&self, heading: &str, out: &mut dyn Write) -> std::io::Result<()> {
        if self.hits.is_empty() && self.notes.is_empty() && self.behind.is_empty() {
            return Ok(());
        }
        writeln!(out)?;
        writeln!(out, "{heading}, by the preset `{}`", spelled(&self.preset))?;
        render_each(&self.hits, out)?;
        for note in &self.notes {
            writeln!(out, "  not asked: {}", spelled_under(note, "    "))?;
        }
        for behind in &self.behind {
            writeln!(out, "  {}", spelled_under(behind, "    "))?;
        }
        Ok(())
    }
}

/// One preset, and what it is asked of which places or why it is not.
#[derive(Debug)]
struct Group {
    preset: String,
    asked:  Result<(Asked, Vec<Place>), String>,
}

/// The presets asked beside a question, each with the places it asks.
#[derive(Debug, Default)]
pub struct Beside {
    groups: Vec<Group>,
    limit:  usize,
}

impl Beside {
    /// The presets `search` names, asked the words of `asked`, with `places` as [`Beside::over`] takes
    /// it. None stands beside a listing, and none is the preset `asked` took.
    pub fn named(
        search: &SearchConfig,
        asked: &Asked,
        places: impl Fn(&[String]) -> Result<Vec<Place>>,
    ) -> Self {
        let names = search
            .beside
            .iter()
            .filter(|name| !asked.lists() && asked.preset.as_ref() != Some(*name));
        Self::over(
            search,
            names,
            search.beside_limit,
            &asked.words,
            &[],
            places,
        )
    }

    /// The presets `names` of `search`, each asked `words` under its own fields and `fields`, one of
    /// these in the place of its own of the same name, for at most `limit` hits. `places` gives the
    /// indexes of the names a preset holds. One named twice is one, and one that is not there or whose
    /// places are refused is a group that says so.
    pub fn over<'n>(
        search: &SearchConfig,
        names: impl IntoIterator<Item = &'n String>,
        limit: NonZeroUsize,
        words: &str,
        fields: &[(&str, &str)],
        places: impl Fn(&[String]) -> Result<Vec<Place>>,
    ) -> Self {
        let asked = |name: &str| {
            let fields = fields.iter().map(|(f, v)| (*f, vec![(*v).to_string()]));
            let own = Asked::compose(
                &[words.to_string()],
                Some(name),
                search,
                fields.collect(),
                Vec::new(),
            )?;
            let places = places(&own.only).and_then(|all| discover::narrowed(all, &own.only))?;
            anyhow::Ok((own, places))
        };
        let mut groups: Vec<Group> = Vec::new();
        for name in names {
            if groups.iter().all(|g| g.preset != *name) {
                groups.push(Group {
                    preset: name.clone(),
                    asked:  asked(name).map_err(|e| format!("{e:#}")),
                });
            }
        }
        Self {
            groups,
            limit: limit.get(),
        }
    }

    /// Each group's top hits, less the ones `hits` holds and the ones a group before it gave. An index
    /// `brought` holds is asked as it stands, and one that `lines` has no line of is said where it was not
    /// current.
    pub fn of(
        &self,
        hits: &[HitOut],
        lines: &[IndexOut],
        now: SystemTime,
        brought: &mut Brought,
    ) -> Vec<BesideOut> {
        let mut given: Vec<BesideOut> = Vec::with_capacity(self.groups.len());
        for group in &self.groups {
            let (asked, places) = match &group.asked {
                Ok((asked, places)) => (asked, places),
                Err(why) => {
                    given.push(BesideOut {
                        preset: group.preset.clone(),
                        hits:   Vec::new(),
                        notes:  vec![why.clone()],
                        behind: Vec::new(),
                    });
                    continue;
                },
            };
            let held = || hits.iter().chain(given.iter().flat_map(|g| &g.hits));
            // Every hit left out may be one of the top.
            let most = self.limit + held().count();
            let answer = ask(places, asked, most, now, brought);
            let own = answer
                .hits
                .into_iter()
                .filter(|own| !held().any(|held| same(held, own)))
                .take(self.limit)
                .collect();
            let notes = answer
                .indexes
                .iter()
                .filter(|i| !i.answered)
                .map(|i| format!("{}: {}", i.name, i.notes.join("; ")))
                .collect();
            let behind = answer
                .indexes
                .iter()
                .filter(|i| i.answered && lines.iter().all(|line| line.name != i.name))
                .filter_map(|i| Some((&i.name, i.currency.as_ref()?)))
                .filter(|(_, how)| !how.is_current())
                .map(|(name, how)| format!("{name}: {}", how.said()))
                .collect();
            given.push(BesideOut {
                preset: group.preset.clone(),
                hits: own,
                notes,
                behind,
            });
        }
        given
    }
}

/// Whether `held` is the hit `own`: of the same line, and with a place of its own or of its copies that
/// is one of the other's too, whichever of the two leads the other.
fn same(held: &HitOut, own: &HitOut) -> bool {
    held.line == own.line && places(held).any(|place| places(own).any(|other| place == other))
}

/// Where `hit` is, as a copy of it is named, and where its copies are.
fn places(hit: &HitOut) -> impl Iterator<Item = Cow<'_, str>> {
    std::iter::once(Cow::Owned(format!("{}:{}", hit.index, hit.path)))
        .chain(hit.copies.iter().map(|copy| Cow::Borrowed(copy.as_str())))
}
