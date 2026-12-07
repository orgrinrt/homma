//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface changes`: every row whose value, places or miss rule differs
//! between two commits of the content repository, by its key and what changed,
//! then each seat, and each role naming classes, whose guarded lists spell
//! other lines, by its id, and a change of the hook registrations of the user
//! settings; and `--check`, which refuses a commit message that does not carry
//! that list and end on the words of the blessing.
//!
//! Each side's rows are read as a start reads them, from that commit's files:
//! a commit by its revision through homma's reader of git, and the commit being
//! made from the index it is made from, which keeps the variables git handed a
//! hook.

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::{Context, Result, bail};
use homma_api::surface_keys::{KeyPlace, Miss};
use homma_core::Config;
use homma_core::release::git;
use homma_org::seats::{self, ComposedSeat, Rows, SeatOf};
use homma_org::surface_keys::{KeyLevels, KeyRow, Said, Shown, SurfaceValue, ValueRow, Word};

use super::Printer;
use crate::cmd::{Outcome, seat};

/// A commit the rows are read at.
enum At<'a> {
    /// A commit by its revision.
    Rev(&'a str),
    /// The commit being made, from the index it is made from.
    Made,
    /// No commit: the side of a first commit, which holds nothing.
    Nothing,
}

/// What one commit holds that what a seat is allowed is made of.
struct Side {
    /// The rows of homma's kinds.
    rows:  Rows,
    /// The hook rows of the user place its manifest's layers give.
    hooks: Vec<seat::RecordedHook>,
}

/// `homma surface changes [<rev>..<rev>] [--check <file>]`: the change of the
/// rows between the two commits of `range`, or between the head and the commit
/// being made where no range is given. With `check`, nothing where the list is
/// empty or the message in `check` carries each line of it and ends on the
/// words of `[surface] blessing`; else the list it owes and exit 1.
pub fn changes(
    cfg: &Config,
    manifest: &Path,
    range: Option<&str>,
    check: Option<&Path>,
    out: &mut Printer,
) -> Result<Outcome> {
    let (from, to) = match range {
        // A content repository's first commit has no head, and is compared
        // with no rows at all.
        None if git::sha(&cfg.workspace.path, "HEAD").is_err() => (At::Nothing, At::Made),
        None => (At::Rev("HEAD"), At::Made),
        Some(r) => {
            match r.split_once("..") {
                Some((a, b)) if !a.is_empty() && !b.is_empty() => (At::Rev(a), At::Rev(b)),
                _ => bail!("the range is not two commits as `<rev>..<rev>`"),
            }
        },
    };
    let (Some(old), Some(new)) = (
        side_at(cfg, manifest, &from, out)?,
        side_at(cfg, manifest, &to, out)?,
    ) else {
        return Ok(Outcome::Exit(1));
    };
    let ws = crate::cmd::org::load(manifest)?;
    // A side whose seats do not compose gives none: the earlier, so a commit
    // mending it lists every seat it composes; the later is refused as a start
    // would refuse it.
    let was = seats::check(&old.rows, &ws, &[]).unwrap_or_default();
    let now = match seats::check(&new.rows, &ws, &[]) {
        Ok(now) => now,
        Err(refused) => {
            out.refused(&refused);
            return Ok(Outcome::Exit(1));
        },
    };
    let mut listed = listed(&old.rows, &new.rows);
    listed.extend(allowed(&was, &now));
    if old.hooks != new.hooks {
        listed.push(Shown::line().said(Said::USER_HOOK_REGISTRATIONS_CHANGED));
    }
    let Some(file) = check else {
        for line in listed {
            out.line(line);
        }
        return Ok(Outcome::Ok);
    };
    if listed.is_empty() {
        return Ok(Outcome::Ok);
    }
    let Some(blessing) = cfg.surface.blessing.as_deref() else {
        out.line(Shown::line().said(Said::NO_BLESSING));
        for line in listed {
            out.line(line);
        }
        out.line(Shown::line().said(Said::SET).said(Said::BLESSING_KEY));
        return Ok(Outcome::Exit(1));
    };
    let message =
        std::fs::read_to_string(file).with_context(|| format!("reading {}", file.display()))?;
    if carries(&message, &listed, blessing) {
        return Ok(Outcome::Ok);
    }
    out.line(Shown::line().said(Said::MESSAGE_LACKS_THE_LIST));
    for line in listed {
        out.line(line);
    }
    Ok(Outcome::Exit(1))
}

/// Whether `message` carries every line of `listed` as a line of its own and
/// ends on `blessing`, blank lines and git's comment lines passed over.
fn carries(message: &str, listed: &[Shown], blessing: &str) -> bool {
    let lines: Vec<&str> = message
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    lines.last() == Some(&blessing.trim())
        && listed.iter().all(|l| {
            let l = l.to_string();
            lines.iter().any(|m| *m == l)
        })
}

/// The rows of homma's kinds and the hook rows of the user place as the commit
/// `at` holds them, or none with the refusals of the read printed.
///
/// The row files, the guarded lists `[surface] lists` names and the layers of
/// the manifest are read at that commit into a scratch directory, which the
/// registry reads the rows from and the manifest's layers are read from.
fn side_at(cfg: &Config, manifest: &Path, at: &At<'_>, out: &mut Printer) -> Result<Option<Side>> {
    let root = &cfg.workspace.path;
    let show = |path: &str| {
        match at {
            At::Rev(rev) => git::show(root, rev, path),
            At::Made => git::made_show(root, path),
            At::Nothing => Ok(None),
        }
    };
    let paths = match at {
        At::Rev(rev) => git::tracked_at(root, rev)?,
        At::Made => git::made_paths(root)?,
        At::Nothing => Vec::new(),
    };
    let scratch = tempfile::tempdir().context("making a scratch directory")?;
    let lists: Vec<&String> = cfg.surface.lists.values().collect();
    for path in paths
        .iter()
        .filter(|p| p.starts_with(seats::REGISTRY_DIR) || lists.contains(p))
    {
        let Some(text) = show(path)? else {
            continue;
        };
        let file = scratch.path().join(path);
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
        }
        std::fs::write(&file, text).with_context(|| format!("writing {}", file.display()))?;
    }
    let mut layers = Vec::new();
    for (_, label) in seat::layer_files(cfg, manifest) {
        if let Some(text) = show(&label)? {
            layers.push((label, text));
        }
    }
    let hooks = hooks_in(scratch.path(), &layers)?;
    let content = seat::content_at(cfg, scratch.path(), layers);
    // No commit names a list, so no list file is looked for.
    let content = match at {
        At::Nothing => content.lists(std::collections::BTreeMap::new()),
        _ => content,
    };
    match seats::load(&content) {
        Ok(rows) => {
            Ok(Some(Side {
                rows,
                hooks,
            }))
        },
        Err(refused) => {
            out.refused(&refused);
            Ok(None)
        },
    }
}

/// The hook rows of the user place the manifest's `layers`, lowest and the
/// manifest first, give when written under `dir` and read as a config is
/// read; none where the side holds no manifest.
fn hooks_in(dir: &Path, layers: &[(String, String)]) -> Result<Vec<seat::RecordedHook>> {
    let Some((manifest, _)) = layers.first() else {
        return Ok(Vec::new());
    };
    for (label, text) in layers {
        let file = dir.join(label);
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("making {}", parent.display()))?;
        }
        std::fs::write(&file, text).with_context(|| format!("writing {}", file.display()))?;
    }
    let cfg = Config::from_path(&dir.join(manifest))
        .map_err(|_| anyhow::anyhow!("the manifest `{manifest}` of a commit does not read"))?;
    Ok(seat::RecordedHook::of_user_place(&cfg.agent.hooks))
}

/// A line for each seat, and each role naming classes, whose guarded lists
/// spell other lines in `now` than in `was`, a seat on one side only counted
/// as spelling none.
fn allowed(was: &[ComposedSeat], now: &[ComposedSeat]) -> Vec<Shown> {
    let find =
        |seats: &'_ [ComposedSeat], of: &SeatOf| seats.iter().find(|s| s.of() == of).cloned();
    let mut ofs: Vec<&SeatOf> = Vec::new();
    for s in was.iter().chain(now) {
        if !ofs.contains(&s.of()) {
            ofs.push(s.of());
        }
    }
    ofs.into_iter()
        .filter_map(|of| {
            let differ = match (find(was, of), find(now, of)) {
                (Some(w), Some(n)) => !w.allows_as(&n),
                (Some(s), None) | (None, Some(s)) => !s.lists().is_empty(),
                (None, None) => false,
            };
            let id = find(now, of).or_else(|| find(was, of))?.row_id();
            differ.then(|| {
                Shown::line()
                    .id(&id)
                    .word(Word::Items)
                    .said(Said::OF_ITS_GUARDED_LISTS_CHANGED)
            })
        })
        .collect()
}

/// One line a change from `old` to `new`: the key rows by their key, then the
/// values classes give by their row, each added, taken out, or with what of
/// its value, places and miss rule changed.
fn listed(old: &Rows, new: &Rows) -> Vec<Shown> {
    let mut out = Vec::new();
    let keys: BTreeSet<&KeyLevels> = old
        .keys()
        .values()
        .chain(new.keys().values())
        .map(KeyRow::key)
        .collect();
    let by = |rows: &'_ Rows, key: &KeyLevels| -> Option<KeyRow> {
        rows.keys().values().find(|r| r.key() == key).cloned()
    };
    for key in keys {
        match (by(old, key), by(new, key)) {
            (None, Some(n)) => {
                out.push(given(
                    Shown::line().levels(key).said(Said::ADDED),
                    n.value(),
                ))
            },
            (Some(_), None) => out.push(Shown::line().levels(key).said(Said::TAKEN_OUT)),
            (Some(w), Some(n)) => key_changes(&w, &n, &mut out),
            (None, None) => {},
        }
    }
    let ids: BTreeSet<&String> = old.values().keys().chain(new.values().keys()).collect();
    for id in ids {
        let was = old
            .values()
            .get(id)
            .and_then(|v| at_key(old, v).map(|k| (k, v)));
        let now = new
            .values()
            .get(id)
            .and_then(|v| at_key(new, v).map(|k| (k, v)));
        match (was, now) {
            (Some((kw, w)), Some((kn, n))) if kw == kn => {
                if w.value() != n.value() {
                    out.push(value_change(
                        Shown::line().levels(kn).id(n.id()),
                        Some(w.value()),
                        Some(n.value()),
                    ));
                }
            },
            (was, now) => {
                if let Some((k, w)) = was {
                    out.push(Shown::line().levels(k).id(w.id()).said(Said::TAKEN_OUT));
                }
                if let Some((k, n)) = now {
                    out.push(
                        Shown::line()
                            .levels(k)
                            .id(n.id())
                            .said(Said::ADDED)
                            .value(n.value()),
                    );
                }
            },
        }
    }
    out
}

/// The levels of the key the value row `value` is given at in `rows`.
fn at_key<'a>(rows: &'a Rows, value: &ValueRow) -> Option<&'a KeyLevels> {
    rows.keys().get(value.key().as_str()).map(KeyRow::key)
}

/// A line each for what of a key row's value, places and miss rule changed.
fn key_changes(was: &KeyRow, now: &KeyRow, out: &mut Vec<Shown>) {
    if was.value() != now.value() {
        out.push(value_change(
            Shown::line().levels(now.key()),
            was.value(),
            now.value(),
        ));
    }
    let (pw, pn) = (was.places(), now.places());
    if pw != pn {
        let line = places(Shown::line().levels(now.key()).said(Said::PLACES), &pw);
        out.push(places(line.said(Said::TO), &pn));
    }
    if was.miss() != now.miss() {
        let line = miss(
            Shown::line().levels(now.key()).said(Said::MISS_RULE),
            was.miss(),
        );
        out.push(miss(line.said(Said::TO), now.miss()));
    }
}

/// The line with the change of a value: `text changed` where either side is
/// text, `items changed` where both are items, else the old and the new.
fn value_change(line: Shown, was: Option<&SurfaceValue>, now: Option<&SurfaceValue>) -> Shown {
    let line = line.said(Said::VALUE);
    let text = |v: Option<&SurfaceValue>| matches!(v, Some(SurfaceValue::Text(_)));
    let items = |v: Option<&SurfaceValue>| matches!(v, Some(SurfaceValue::Items { .. }));
    if text(was) || text(now) {
        return line.said(Said::TEXT_CHANGED);
    }
    if items(was) && items(now) {
        return line.said(Said::ITEMS_CHANGED);
    }
    given(given(line, was).said(Said::TO), now)
}

/// The line with a key row's value, or that classes give it.
fn given(line: Shown, value: Option<&SurfaceValue>) -> Shown {
    match value {
        Some(v) => line.value(v),
        None => line.said(Said::GIVEN_BY_CLASSES),
    }
}

/// The line with each of `places`.
fn places(line: Shown, places: &[KeyPlace]) -> Shown {
    places.iter().fold(line, |line, p| line.key_place(*p))
}

/// The line with a miss rule.
fn miss(line: Shown, rule: Option<Miss>) -> Shown {
    match rule {
        Some(Miss::Stop(place)) => {
            line.said(Said::MISS_STOP)
                .key_place(KeyPlace::ByHand(place))
        },
        Some(Miss::Report) => line.said(Said::MISS_REPORT),
        None => line.said(Said::NO_MISS_RULE),
    }
}
