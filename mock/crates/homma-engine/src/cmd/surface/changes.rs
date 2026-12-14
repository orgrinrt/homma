//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface changes`: every row whose value, places or miss rule differs
//! between two commits of the content repository; each line a seat's guarded
//! lists add or take out, by the seat, exactly as the line is written; each
//! role row that now names another seat or other classes, by its id; each user
//! hook registration added or taken out, as it is registered; and last the
//! words of the blessing. `--check` refuses a commit message that does not
//! carry that list and end on the words.
//!
//! Each side is read from its own commit alone: its manifest and the layers
//! git tracks at it, its `[surface] lists` and list files, its guard and its
//! hook rows, each read by `homma-org` from that commit's files written under
//! a scratch root; the commit being made is read from the index it is made
//! from. A layer git does not track is no side's.

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::{Context, Result};
use homma_api::{AbsPath, ContainedPath, Root};
use homma_core::Config;
use homma_core::release::git;
use homma_org::seats::named::Named;
use homma_org::seats::{self, ComposedSeat, Content, RoleTarget, Rows, SeatOf};
use homma_org::surface_keys::{
    Blessing,
    Guarded,
    ListLine,
    Said,
    Shown,
    UserRegistration,
    surface_of,
};

use super::Printer;
use crate::cmd::{Outcome, agent};

mod rows;

/// A commit a side is read at.
enum At<'a> {
    /// A commit by its revision.
    Rev(&'a str),
    /// The commit being made, from the index it is made from.
    Made,
    /// No commit: the earlier side of a first commit, which holds nothing.
    Nothing,
}

/// What one commit holds that its change is listed from.
struct Side {
    /// The rows of homma's kinds.
    rows:     Rows,
    /// The keys of `[start]` a seat's losses rest on, as its manifest sets them.
    start:    rows::StartKeys,
    /// The lines of every guarded list the commit names.
    lines:    Vec<ListLine>,
    /// The registrations its hook rows of the user place give.
    hooks:    Vec<UserRegistration>,
    /// The words of its blessing, where it sets them.
    blessing: Option<Blessing>,
}

/// `homma surface changes [<rev>..<rev>] [--check <file>]`.
pub fn changes(
    cfg: &Config,
    manifest: &Path,
    range: Option<&str>,
    check: Option<&Path>,
    out: &mut Printer,
) -> Result<Outcome> {
    let root = &cfg.workspace.path;
    let Some((from, to)) = sides(root, range)? else {
        out.line(Shown::line().said(if range.is_some() {
            Said::RANGE_IS_NOT_TWO_COMMITS
        } else {
            Said::HEAD_DOES_NOT_RESOLVE
        }));
        return Ok(Outcome::Exit(1));
    };
    let ws = AbsPath::new(std::path::absolute(root)?)?;
    let ws = Root::new(&ws, agent::denied_for_aggregating(cfg, &ws)?)?;
    let label = manifest
        .strip_prefix(root)
        .unwrap_or(manifest)
        .to_string_lossy()
        .into_owned();
    let (Some(old), Some(new)) = (
        side_at(cfg, &ws, &label, &from, out)?,
        side_at(cfg, &ws, &label, &to, out)?,
    ) else {
        return Ok(Outcome::Exit(1));
    };
    let org = crate::cmd::org::load(manifest)?;
    // A side whose seats do not compose gives none: the earlier, so a commit
    // mending it lists every seat it composes; the later is refused as a start
    // would refuse it.
    let was = seats::check(&old.rows, &org, &[]).unwrap_or_default();
    let now = match seats::check(&new.rows, &org, &[]) {
        Ok(now) => now,
        Err(refused) => {
            out.refused(&refused);
            return Ok(Outcome::Exit(1));
        },
    };
    let mut listed = rows::listed(&old.rows, &new.rows);
    listed.extend(rows::steps(&old.rows, &new.rows));
    listed.extend(rows::removals(&old.rows, &new.rows));
    listed.extend(rows::start_keys(&old.start, &new.start));
    listed.extend(seat_lines(&was, &old.lines, &now, &new.lines));
    listed.extend(role_lines(&old.rows, &new.rows));
    listed.extend(registrations(&old.hooks, &new.hooks));
    let words = new.blessing;
    let Some(file) = check else {
        let ended = (!listed.is_empty()).then_some(words.as_ref()).flatten();
        for line in listed {
            out.line(line);
        }
        if let Some(words) = ended {
            out.line(Shown::line().blessing(words));
        }
        return Ok(Outcome::Ok);
    };
    if listed.is_empty() {
        return Ok(Outcome::Ok);
    }
    let Some(words) = words else {
        out.line(Shown::line().said(Said::NO_BLESSING));
        for line in listed {
            out.line(line);
        }
        out.line(Shown::line().said(Said::SET).said(Said::BLESSING_KEY));
        return Ok(Outcome::Exit(1));
    };
    let message =
        std::fs::read_to_string(file).with_context(|| format!("reading {}", file.display()))?;
    if carries(&message, &listed, &words, &comment_char(root)?) {
        return Ok(Outcome::Ok);
    }
    out.line(Shown::line().said(Said::MESSAGE_LACKS_THE_LIST));
    for line in listed {
        out.line(line);
    }
    out.line(Shown::line().blessing(&words));
    Ok(Outcome::Exit(1))
}

/// The two commits of `range`, or with none the head and the commit being
/// made, the head of a first commit being no commit; none where a commit of
/// the range does not resolve, or the head does not and is not unborn.
fn sides<'a>(root: &Path, range: Option<&'a str>) -> Result<Option<(At<'a>, At<'a>)>> {
    let Some(range) = range else {
        if git::sha(root, "HEAD").is_ok() {
            return Ok(Some((At::Rev("HEAD"), At::Made)));
        }
        return Ok(unborn(root)?.then_some((At::Nothing, At::Made)));
    };
    Ok(match range.split_once("..") {
        Some((a, b))
            if !a.is_empty()
                && !b.is_empty()
                && git::sha(root, a).is_ok()
                && git::sha(root, b).is_ok() =>
        {
            Some((At::Rev(a), At::Rev(b)))
        },
        _ => None,
    })
}

/// Whether the head is unborn: a branch git names as the head, which no ref
/// holds yet.
fn unborn(root: &Path) -> Result<bool> {
    let head = git::named(root, &["symbolic-ref", "-q", "HEAD"], &[], None)?;
    let branch = head.stdout.trim();
    if !head.ok() || branch.is_empty() {
        return Ok(false);
    }
    let held = git::named(root, &["show-ref", "--verify", "-q", branch], &[], None)?;
    Ok(!held.ok())
}

/// The character git takes a comment line of a message to start with: its
/// `core.commentString`, else its `core.commentChar`, else `#`, which is also
/// taken where git is left to choose one.
fn comment_char(root: &Path) -> Result<String> {
    for key in ["core.commentString", "core.commentChar"] {
        let got = git::named(root, &["config", "--get", key], &[], None)?;
        let set = got.stdout.trim_end_matches(['\n', '\r']);
        if got.ok() && !set.is_empty() && set != "auto" {
            return Ok(set.to_string());
        }
    }
    Ok("#".to_string())
}

/// Whether `message` carries every line of `listed` as a line of its own and
/// ends on the lines of `words` in order, once the lines starting with git's
/// comment character `comment` and the blank lines after the last are left
/// out.
fn carries(message: &str, listed: &[Shown], words: &Blessing, comment: &str) -> bool {
    let mut lines: Vec<&str> = message
        .lines()
        .filter(|l| !l.starts_with(comment))
        .map(str::trim)
        .collect();
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    let words: Vec<&str> = words.lines().collect();
    lines.ends_with(&words)
        && listed.iter().all(|l| {
            let l = l.to_string();
            lines.contains(&l.as_str())
        })
}

/// What the commit `at` holds, its files written under a scratch root and
/// read by `homma-org`, or none with the refusals of the read printed.
fn side_at(
    cfg: &Config,
    ws: &Root,
    manifest: &str,
    at: &At<'_>,
    out: &mut Printer,
) -> Result<Option<Side>> {
    let root = &cfg.workspace.path;
    let show = |path: &str| -> Result<Option<String>> {
        Ok(match at {
            At::Rev(rev) => git::show(root, rev, path)?,
            At::Made => git::made_show(root, path)?,
            At::Nothing => None,
        })
    };
    let scratch = tempfile::tempdir().context("making a scratch directory")?;
    let base = AbsPath::new(std::path::absolute(scratch.path())?)?;
    let under = Root::new(&base, agent::denied_for_aggregating(cfg, &base)?)?;
    let put = |path: &str, text: &str| -> Result<ContainedPath> {
        let file = under
            .contain(&base.join(path))
            .with_context(|| format!("{path} lies outside the commit's files"))?;
        if let Some(dir) = file.as_path().parent() {
            std::fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
        }
        std::fs::write(file.as_path(), text).with_context(|| format!("writing {path}"))?;
        Ok(file)
    };
    // The manifest and the layers it names at that commit, lowest first.
    let mut layers = Vec::new();
    let mut paths = Vec::new();
    let mut sources = None;
    let mut shell_tool = None;
    let mut start = rows::StartKeys::default();
    if let Some(text) = show(manifest)? {
        let beside = Path::new(manifest).parent().unwrap_or(Path::new(""));
        let parsed = Config::parse(&text).ok();
        sources = parsed.as_ref().and_then(|c| c.start.sources.clone());
        shell_tool = parsed.as_ref().and_then(|c| c.start.shell_tool.clone());
        start = rows::StartKeys {
            removal_roots:  parsed.as_ref().and_then(|c| c.start.removal_roots.clone()),
            floor_programs: parsed.as_ref().and_then(|c| c.start.floor_programs.clone()),
        };
        let named = parsed
            .map(|c| c.layers.names().to_vec())
            .unwrap_or_default();
        paths.push(put(manifest, &text)?);
        layers.push((manifest.to_string(), text));
        for name in named {
            let label = beside.join(name).to_string_lossy().into_owned();
            if let Some(text) = show(&label)? {
                paths.push(put(&label, &text)?);
                layers.push((label, text));
            }
        }
    }
    let (lists, guarded) = match paths.first() {
        Some(m) => surface_of(m).map_err(anyhow::Error::msg)?,
        None => (Default::default(), Guarded::shipped().clone()),
    };
    let tracked = match at {
        At::Rev(rev) => git::tracked_at(root, rev)?,
        At::Made => git::made_paths(root)?,
        At::Nothing => Vec::new(),
    };
    for path in tracked
        .iter()
        .filter(|p| p.starts_with(seats::REGISTRY_DIR) || lists.values().any(|l| l == *p))
    {
        if let Some(text) = show(path)? {
            put(path, &text)?;
        }
    }
    let content = crate::cmd::seat::with_host(
        Content::new(base.as_path(), layers)
            .named(cfg.workspace.name.as_str())
            .lists(lists.clone())
            .sources(sources)
            .shell_tool(shell_tool)
            .removal_roots(start.removal_roots.clone())
            .guarded(guarded.clone()),
        root,
    );
    let rows = match seats::load(&content) {
        Ok(rows) => rows,
        Err(refused) => {
            out.refused(&refused);
            return Ok(None);
        },
    };
    let mut lines = Vec::new();
    for file in lists.values() {
        let file = under
            .contain(&base.join(file))
            .with_context(|| format!("{file} lies outside the commit's files"))?;
        if file.as_path().is_file() {
            lines.extend(ListLine::read(&file, &guarded).map_err(anyhow::Error::msg)?);
        }
    }
    Ok(Some(Side {
        rows,
        start,
        lines,
        hooks: UserRegistration::read(ws, &paths).map_err(anyhow::Error::msg)?,
        blessing: Blessing::read(&paths).map_err(anyhow::Error::msg)?,
    }))
}

/// The lines the seat `seat` is composed with: each line of `lines` its lists
/// give, and the permission lines its calls give, the allowed ones less every
/// denied line and the denied ones.
fn of_seat(seat: Option<&ComposedSeat>, lines: &[ListLine]) -> BTreeSet<ListLine> {
    let Some(seat) = seat else {
        return BTreeSet::new();
    };
    let given = lines.iter().filter(|l| !l.is_permission()).filter(|l| {
        seat.lists().iter().any(|c| {
            c.key == l.key()
                && if l.denied() {
                    c.denied.contains_key(l.item())
                } else {
                    c.allowed.contains_key(l.item())
                }
        })
    });
    given
        .cloned()
        .chain(
            seat.permission_allow()
                .iter()
                .map(|i| ListLine::permission(false, i)),
        )
        .chain(
            seat.permission_deny()
                .iter()
                .map(|i| ListLine::permission(true, i)),
        )
        .collect()
}

/// Each line a seat, or a role's formed seat, is composed with at one side
/// and not at the other, by the seat's id: added where `now` has it, taken
/// out where `was` had it.
fn seat_lines(
    was: &[ComposedSeat],
    was_lines: &[ListLine],
    now: &[ComposedSeat],
    now_lines: &[ListLine],
) -> Vec<Shown> {
    let find =
        |seats: &'_ [ComposedSeat], of: &SeatOf| seats.iter().find(|s| s.of() == of).cloned();
    let mut ofs: Vec<&SeatOf> = Vec::new();
    for s in was.iter().chain(now) {
        if !ofs.contains(&s.of()) {
            ofs.push(s.of());
        }
    }
    let mut out = Vec::new();
    for of in ofs {
        let (w, n) = (find(was, of), find(now, of));
        let Some(id) = n.as_ref().or(w.as_ref()).map(ComposedSeat::row_id) else {
            continue;
        };
        let (before, after) = (
            of_seat(w.as_ref(), was_lines),
            of_seat(n.as_ref(), now_lines),
        );
        for line in before.union(&after) {
            let said = match (before.contains(line), after.contains(line)) {
                (false, true) => Said::ADDED,
                (true, false) => Said::TAKEN_OUT,
                _ => continue,
            };
            out.push(Shown::line().id(&id).said(said).list_line(line));
        }
    }
    out
}

/// Each role row whose seat or classes differ between `old` and `new`, by its
/// id: what it now names, or that it is taken out.
fn role_lines(old: &Rows, new: &Rows) -> Vec<Shown> {
    let ids: BTreeSet<&String> = old.roles().keys().chain(new.roles().keys()).collect();
    let mut out = Vec::new();
    for id in ids {
        let (was, now) = (old.roles().get(id), new.roles().get(id));
        if was.map(|r| &r.target) == now.map(|r| &r.target) {
            continue;
        }
        let line = match now {
            Some(row) => {
                new.answering(Named::Role, id).map(|rid| {
                    Shown::line().id(&rid).said(match row.target {
                        RoleTarget::Seat(_) => Said::NOW_NAMES_ANOTHER_SEAT,
                        RoleTarget::Classes(_) => Said::NOW_NAMES_OTHER_CLASSES,
                    })
                })
            },
            None => {
                old.answering(Named::Role, id)
                    .map(|rid| Shown::line().id(&rid).said(Said::TAKEN_OUT))
            },
        };
        out.extend(line);
    }
    out
}

/// Each user hook registration one side gives and the other does not, as it
/// is registered: added where `new` gives it, taken out where `old` did.
fn registrations(old: &[UserRegistration], new: &[UserRegistration]) -> Vec<Shown> {
    let (before, after): (BTreeSet<_>, BTreeSet<_>) = (old.iter().collect(), new.iter().collect());
    before
        .union(&after)
        .filter_map(|r| {
            let said = match (before.contains(r), after.contains(r)) {
                (false, true) => Said::ADDED,
                (true, false) => Said::TAKEN_OUT,
                _ => return None,
            };
            Some(
                Shown::line()
                    .said(Said::USER_HOOK_REGISTRATION)
                    .said(said)
                    .registration(r),
            )
        })
        .collect()
}
