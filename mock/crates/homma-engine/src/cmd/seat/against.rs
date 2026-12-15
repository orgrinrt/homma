//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat given --against <file>`: the user settings a seat would be given, compared with a
//! settings file by the one comparer, each differing path printed with how it differs and no value.
//! A path is printed at the levels a read of keys gives it, and a difference no read names is
//! counted under the nearest levels above it that a read names.

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::Result;
use homma_api::{AbsPath, ContainedPath, Root};
use homma_core::Config;
use homma_org::seats::Rows;
use homma_org::surface_keys::{
    Difference,
    Guarded,
    HookEvent,
    How,
    KeyLevels,
    Said,
    Shown,
    Step,
    VendorList,
    Word,
    compare,
};
use serde_json::{Map, Value};

use crate::cmd::surface::{Given, Printer, host_config, lay, read, settings_path};
use crate::cmd::{Outcome, agent};

/// Every read of keys that names a path by its levels: the key rows, the guarded entries and, where
/// `--list` names one, the keys of the vendor's list.
struct Reads<'a> {
    /// The path each read names and the levels it prints.
    names: Vec<(Vec<String>, &'a KeyLevels)>,
}

impl<'a> Reads<'a> {
    fn of(rows: &'a Rows, guarded: &'a Guarded, list: Option<&'a VendorList>) -> Self {
        let mut names: Vec<(Vec<String>, &KeyLevels)> = rows
            .keys()
            .values()
            .filter_map(|row| settings_path(row).map(|p| (p, row.key())))
            .collect();
        names.extend(
            guarded
                .entries()
                .iter()
                .map(|e| (e.as_slice().to_vec(), e.levels())),
        );
        names.extend(
            list.into_iter()
                .flat_map(VendorList::keys)
                .map(|k| (k.as_slice().to_vec(), k)),
        );
        Self {
            names,
        }
    }

    /// Whether the read `name` names `path` whole, level by level. A key of the list joins its
    /// levels by a dot and cannot tell a level holding a dot from two, so it names a path only where
    /// no level of the path holds one: its own levels hold none, and a path with such a level is
    /// equal to no key of the list.
    fn is(name: &(Vec<String>, &KeyLevels), path: &[&str]) -> bool {
        name.0.iter().map(String::as_str).eq(path.iter().copied())
    }

    /// The levels of the read that names `path` whole.
    fn naming(&self, path: &[&str]) -> Option<&'a KeyLevels> {
        self.names.iter().find(|n| Self::is(n, path)).map(|n| n.1)
    }

    /// The path and levels of the longest read that names a beginning of `path`, a proper one
    /// where `path` is the whole of a difference's path and any where a place in an array follows it.
    fn above(&self, path: &[&str], whole: bool) -> Option<(&[String], &'a KeyLevels)> {
        (1 .. path.len() + usize::from(!whole)).rev().find_map(|n| {
            self.names
                .iter()
                .find(|name| Self::is(name, &path[.. n]))
                .map(|name| (name.0.as_slice(), name.1))
        })
    }
}

/// Compare what `given` gives the user settings with the file `file`, which lies under the
/// workspace root or the host's config directory, `list` naming the vendor's list of keys read the
/// same way. One line a differing path that a read names whole: its levels, then `differs`, `missing`
/// or `extra`, a set the two counts of its items each beside its side's word, and a registration by
/// its event where a hook row is on it; a difference no read names is counted under the nearest levels
/// above it that one does, and in one line of its own where none does. Exit 1 where any differs, and
/// nothing printed and exit 0 where none does.
pub(super) fn compared(
    cfg: &Config,
    given: &Given,
    guarded: &Guarded,
    file: &Path,
    list: Option<&Path>,
    out: &mut Printer,
) -> Result<Outcome> {
    let Some(file) = readable(cfg, file, out)? else {
        return Ok(Outcome::Exit(1));
    };
    let listed = match list {
        None => None,
        Some(list) => {
            let Some(list) = readable(cfg, list, out)? else {
                return Ok(Outcome::Exit(1));
            };
            match VendorList::read(&list) {
                Ok(read) => Some(read),
                Err(unread) => {
                    out.refusal(unread.line());
                    return Ok(Outcome::Exit(1));
                },
            }
        },
    };
    let held = Value::Object(read(file.as_path())?);
    let owned = given.owned(given.laid.user());
    let mut seat = Map::new();
    lay(&mut seat, &owned, None);
    let events: Vec<HookEvent> = owned
        .hooks()
        .map(|hooks| {
            HookEvent::counted(hooks)
                .into_iter()
                .map(|(e, _)| e)
                .collect()
        })
        .unwrap_or_default();
    // What is compared and what it is compared by come from the seat's own rows and lists, so a
    // row added at the head since the start is no part of either.
    let reads = Reads::of(&given.rows, guarded, listed.as_ref());
    let differences = compare(&Value::Object(seat), &held, &given.kinds);
    let mut below: Vec<(&[String], &KeyLevels, usize)> = Vec::new();
    let mut none = 0;
    let mut said = BTreeSet::new();
    for difference in &differences {
        let (path, whole) = keys_of(difference);
        let line = registration(difference, &events, &mut said).or_else(|| {
            whole
                .then(|| named(difference, &path, &reads, guarded))
                .flatten()
        });
        if let Some(line) = line {
            out.line(line);
            continue;
        }
        match reads.above(&path, whole) {
            Some((at, levels)) => {
                match below.iter_mut().find(|b| b.0 == at) {
                    Some(b) => b.2 += 1,
                    None => below.push((at, levels, 1)),
                }
            },
            None => none += 1,
        }
    }
    for (_, levels, count) in below {
        out.line(
            Shown::line()
                .levels(levels)
                .count(count)
                .said(Said::PATHS_BELOW),
        );
    }
    if none > 0 {
        out.line(
            Shown::line()
                .count(none)
                .said(Said::PATHS_THAT_NO_READ_OF_KEYS_NAMES),
        );
    }
    Ok(if differences.is_empty() { Outcome::Ok } else { Outcome::Exit(1) })
}

/// The file `file` under the workspace root or the host's config directory, a file; where it is not,
/// the refusal is said and none is given.
fn readable(cfg: &Config, file: &Path, out: &mut Printer) -> Result<Option<ContainedPath>> {
    let Some(contained) = contained(cfg, file)? else {
        out.refusal(&format!(
            "{} lies under neither the workspace root nor the host's config directory",
            file.display()
        ));
        return Ok(None);
    };
    if !contained.as_path().is_file() {
        out.refusal(&format!("{contained} is not a file"));
        return Ok(None);
    }
    Ok(Some(contained))
}

/// The file under the workspace root or the host's config directory, whichever holds it.
pub(crate) fn contained(cfg: &Config, file: &Path) -> Result<Option<ContainedPath>> {
    let file = AbsPath::new(std::path::absolute(file)?)?;
    let clone = AbsPath::new(std::path::absolute(&cfg.workspace.path)?)?;
    let denied = agent::denied_for_aggregating(cfg, &clone)?;
    let mut roots = vec![clone];
    if let Ok(config) = host_config() {
        roots.push(AbsPath::new(std::path::absolute(config)?)?);
    }
    for dir in roots {
        let Ok(root) = Root::new(&dir, denied.clone().permitting(&dir)) else {
            continue;
        };
        if let Ok(contained) = root.contain(&file) {
            return Ok(Some(contained));
        }
    }
    Ok(None)
}

/// The keys of the difference's path up to the first place in an array, and whether the path has
/// no place in an array at all.
fn keys_of(difference: &Difference) -> (Vec<&str>, bool) {
    let keys: Vec<&str> = difference
        .path
        .iter()
        .map_while(|s| {
            match s {
                Step::Key(k) => Some(k.as_str()),
                Step::At(_) => None,
            }
        })
        .collect();
    let whole = keys.len() == difference.path.len();
    (keys, whole)
}

/// The word of how a difference differs, where it has no count.
fn how_word(how: How) -> Option<Word> {
    match how {
        How::Differs => Some(Word::Differs),
        How::Missing => Some(Word::Missing),
        How::Extra => Some(Word::Extra),
        How::Set {
            ..
        } => None,
    }
}

/// The line of a registration of the user settings that differs, by the event of the hook row that
/// is on it, once for each event and word, none where the difference is no registration's or no
/// hook row is on its event.
fn registration(
    difference: &Difference,
    events: &[HookEvent],
    said: &mut BTreeSet<(usize, Word)>,
) -> Option<Shown> {
    let mut steps = difference.path.iter();
    let (Some(Step::Key(hooks)), Some(Step::Key(event))) = (steps.next(), steps.next()) else {
        return None;
    };
    if hooks != "hooks" {
        return None;
    }
    let at = events.iter().position(|e| e.is(event))?;
    let whole = difference.path.len() <= 3;
    let word = if whole { how_word(difference.how)? } else { Word::Differs };
    said.insert((at, word))
        .then(|| Shown::line().event(&events[at]).word(word))
}

/// The line of `difference` at `path`, where a read names it whole or it is an entry's allowed or
/// denied side, and none where no read does.
fn named(
    difference: &Difference,
    path: &[&str],
    reads: &Reads<'_>,
    guarded: &Guarded,
) -> Option<Shown> {
    let word = |line: Shown| {
        match difference.how {
            How::Set {
                seat,
                file,
            } => {
                Some(
                    line.count(seat)
                        .said(Said::ONLY_THE_SEAT_HOLDS)
                        .count(file)
                        .said(Said::ONLY_THE_FILE_HOLDS),
                )
            },
            how => Some(line.word(how_word(how)?)),
        }
    };
    if let Some(levels) = reads.naming(path) {
        return word(Shown::line().levels(levels));
    }
    let (side, above) = path.split_last()?;
    let said = match *side {
        "allow" => Said::ALLOWED,
        "deny" => Said::DENIED,
        _ => return None,
    };
    let entry = guarded.entries().iter().find(|e| {
        e.as_slice()
            .iter()
            .map(String::as_str)
            .eq(above.iter().copied())
    })?;
    word(Shown::line().levels(entry.levels()).said(said))
}
