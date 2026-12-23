//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What stands beside a question's hits: the top hits of each preset `beside` under `[search]`
//! names, asked the same words under the preset's own fields, and apart from the hits.

use std::borrow::Cow;
use std::io::Write;
use std::slice::from_ref;
use std::time::SystemTime;

use anyhow::Result;
use homma_api::SearchConfig;
use serde::Serialize;

use super::discover::{self, Place};
use super::out::{HitOut, render_each};
use super::{Asked, ask};

/// One group, as printed.
#[derive(Debug, Serialize)]
pub struct BesideOut {
    /// The preset that gave it.
    pub preset: String,
    pub hits:   Vec<HitOut>,
    /// Why each index of it that was not asked was not.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes:  Vec<String>,
}

impl BesideOut {
    /// Its preset, then its hits or why it has none; nothing where it was asked and held none.
    pub(super) fn render(&self, out: &mut dyn Write) -> std::io::Result<()> {
        if self.hits.is_empty() && self.notes.is_empty() {
            return Ok(());
        }
        writeln!(out)?;
        writeln!(out, "BESIDE, by the preset `{}`", self.preset)?;
        render_each(&self.hits, out)?;
        for note in &self.notes {
            writeln!(out, "  not asked: {note}")?;
        }
        Ok(())
    }
}

/// One preset, what it is asked, and its places or why it has none.
#[derive(Debug)]
struct Group {
    preset: String,
    asked:  Asked,
    places: Result<Vec<Place>, String>,
}

/// The presets asked beside a question, each with the places it asks.
#[derive(Debug, Default)]
pub struct Beside {
    groups: Vec<Group>,
    limit:  usize,
}

impl Beside {
    /// The presets `search` names, asked the words of `asked`, with `places` giving the indexes of
    /// the names a preset holds. None stands beside a listing, none is the preset `asked` took, and one
    /// named twice is one. A preset whose places are refused is a group that says so.
    ///
    /// # Errors
    /// What a preset is refused for.
    pub fn named(
        search: &SearchConfig,
        asked: &Asked,
        places: impl Fn(&[String]) -> Result<Vec<Place>>,
    ) -> Result<Self> {
        let mut groups: Vec<Group> = Vec::new();
        if !asked.lists() {
            for name in &search.beside {
                if asked.preset.as_ref() == Some(name) || groups.iter().any(|g| g.preset == *name) {
                    continue;
                }
                let own = Asked::compose(
                    from_ref(&asked.words),
                    Some(name),
                    search,
                    Vec::new(),
                    Vec::new(),
                )?;
                let held = places(&own.only).and_then(|all| discover::narrowed(all, &own.only));
                groups.push(Group {
                    preset: name.clone(),
                    asked:  own,
                    places: held.map_err(|e| format!("{e:#}")),
                });
            }
        }
        Ok(Self {
            groups,
            limit: search.beside_limit.get(),
        })
    }

    /// Each group's top hits, less the ones `hits` holds and the ones a group before it gave.
    pub fn of(&self, hits: &[HitOut], now: SystemTime) -> Vec<BesideOut> {
        let mut given: Vec<BesideOut> = Vec::with_capacity(self.groups.len());
        for group in &self.groups {
            let places = match &group.places {
                Ok(places) => places,
                Err(why) => {
                    given.push(BesideOut {
                        preset: group.preset.clone(),
                        hits:   Vec::new(),
                        notes:  vec![why.clone()],
                    });
                    continue;
                },
            };
            let held = || hits.iter().chain(given.iter().flat_map(|g| &g.hits));
            // Every hit left out may be one of the top.
            let answer = ask(places, &group.asked, self.limit + held().count(), now);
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
            given.push(BesideOut {
                preset: group.preset.clone(),
                hits: own,
                notes,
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
