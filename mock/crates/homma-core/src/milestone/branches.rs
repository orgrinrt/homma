//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The branches the trunk does not hold, with what landing each would take.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use serde::Serialize;

use super::range::{NUMSTAT, counted};
use super::{MilestoneError, commit, exists, git};

/// Branch names that are never a candidate for landing.
const NEVER: [&str; 2] = ["badges", "HEAD"];

/// What a reader would do with a branch, read off the numbers beside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Call {
    /// It merges into the trunk without a conflict.
    Land,
    /// It conflicts with the trunk, so the trunk is merged into it first.
    MergeTrunk,
    /// Merging it into the trunk gives the trunk's own tree.
    Empty,
    /// It shares no history with the trunk.
    Unrelated,
    /// Git could not compare it with the trunk; the reason is beside it.
    Unreadable,
}

impl Call {
    pub fn word(self) -> &'static str {
        match self {
            Call::Land => "land",
            Call::MergeTrunk => "merge-trunk",
            Call::Empty => "empty",
            Call::Unrelated => "unrelated",
            Call::Unreadable => "unreadable",
        }
    }
}

/// One branch the trunk does not contain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Branch {
    pub name:      String,
    pub tip:       String,
    pub commits:   u64,
    pub changed:   u64,
    pub conflicts: Vec<String>,
    pub call:      Call,
    /// Git's words, for the calls that are about git failing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason:    Option<String>,
}

/// How many branches one start of git is asked of. The lines written to it are then shorter than the
/// least a pipe holds, with the longest ids a commit has, so git never waits to be read while it is
/// still being written to.
const AT_ONCE: usize = 30;

/// What git answers of each of `asked`, one start for up to [`AT_ONCE`] of them: an answer or git's
/// words for each, in order. Git ends at the first it cannot read, so where a start fails each it was
/// given is asked of alone, and the failure is the one's that fails there.
fn in_one_go<T, A>(
    asked: &[T],
    ask: impl Fn(&[T]) -> Result<Vec<A>, String>,
) -> Vec<Result<A, String>> {
    fn answers<T, A>(
        some: &[T],
        ask: &impl Fn(&[T]) -> Result<Vec<A>, String>,
    ) -> Vec<Result<A, String>> {
        match ask(some) {
            Ok(all) => all.into_iter().map(Ok).collect(),
            Err(why) if some.len() == 1 => vec![Err(why)],
            Err(_) => some.chunks(1).flat_map(|one| answers(one, ask)).collect(),
        }
    }
    asked
        .chunks(AT_ONCE)
        .flat_map(|some| answers(some, &ask))
        .collect()
}

/// What `git` prints for `args`, `stdin` written to it, or its words where it fails.
fn said(root: &Path, args: &[&str], stdin: Option<&str>) -> Result<String, String> {
    let out = crate::release::git::named(root, args, &[], stdin).map_err(|e| e.to_string())?;
    if out.ok() {
        return Ok(out.stdout);
    }
    let words = [&out.stderr, &out.stdout]
        .into_iter()
        .map(|said| said.trim())
        .find(|said| !said.is_empty())
        .unwrap_or("git gave no reason");
    Err(words.to_string())
}

/// `read`, or the words for an answer of git's that is not in the form it is asked for in.
fn in_form<A>(read: Option<A>) -> Result<A, String> {
    read.ok_or_else(|| "git answered in a form that is not read here".to_string())
}

/// How many commits each of `tips` reaches among those `listed`, a line each with its parents after it,
/// as `git rev-list --parents` prints the ones the trunk does not hold.
pub(crate) fn commits_of(listed: &str, tips: &[&str]) -> Vec<u64> {
    let parents: HashMap<&str, Vec<&str>> = listed
        .lines()
        .filter_map(|line| {
            let mut ids = line.split(' ');
            Some((ids.next()?, ids.collect()))
        })
        .collect();
    tips.iter()
        .map(|tip| {
            let mut seen = HashSet::new();
            let mut ahead = vec![*tip];
            while let Some(id) = ahead.pop() {
                match parents.get(id) {
                    Some(parents) if seen.insert(id) => ahead.extend(parents),
                    _ => {},
                }
            }
            seen.len() as u64
        })
        .collect()
}

/// The first merge base of each of `many` ranges, none where the two share no history, as
/// `git rev-parse <trunk>...<tip>` prints them: both ends of a range, then each base after a `^`.
pub(crate) fn bases_of(printed: &str, many: usize) -> Option<Vec<Option<String>>> {
    let mut lines = printed.lines().peekable();
    let bases = (0 .. many)
        .map(|_| {
            lines.next().filter(|end| is_id(end))?;
            lines.next().filter(|end| is_id(end))?;
            let base = lines.next_if(|line| line.starts_with('^'));
            while lines.next_if(|line| line.starts_with('^')).is_some() {}
            Some(base.map(|base| base[1 ..].to_string()))
        })
        .collect::<Option<Vec<_>>>()?;
    lines.next().is_none().then_some(bases)
}

/// The lines changed up to each of `tips`, as `git diff-tree --stdin --numstat -z` prints them: the tip
/// of a pair and then its files, and nothing at all for a pair that changes none.
pub(crate) fn changed_of(printed: &str, tips: &[&str]) -> Option<Vec<u64>> {
    let mut changed = vec![0; tips.len()];
    let mut at = None;
    for record in printed.split('\0').filter(|record| !record.is_empty()) {
        if let Some((_, added, deleted)) = counted(record) {
            changed[at?] += added + deleted;
        } else {
            // In the order they were asked for, so of two branches on one commit each has its own.
            let from = at.map_or(0, |at| at + 1);
            at = Some(from + tips[from ..].iter().position(|tip| *tip == record)?);
        }
    }
    Some(changed)
}

/// What merging a branch into the trunk came to.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Merged {
    /// No conflict; the tree the merge made.
    Clean(String),
    /// The files in conflict, none where git names none.
    Conflicted(Vec<String>),
}

/// The merges `git merge-tree --stdin --name-only --no-messages` prints: for each `1` where it is clean
/// and `0` where it is not, its tree, the files in conflict, and an empty field.
pub(crate) fn merges_of(printed: &str) -> Option<Vec<Merged>> {
    let mut fields = printed.split('\0');
    let mut merges = Vec::new();
    while let Some(clean) = fields.next().filter(|field| !field.is_empty()) {
        let tree = fields.next().filter(|tree| is_id(tree))?;
        let files = fields
            .by_ref()
            .take_while(|file| !file.is_empty())
            .map(str::to_string)
            .collect();
        merges.push(match clean {
            "1" => Merged::Clean(tree.to_string()),
            "0" => Merged::Conflicted(files),
            _ => return None,
        });
    }
    Some(merges)
}

/// Whether `text` is the id of an object, of either length git writes.
fn is_id(text: &str) -> bool {
    matches!(text.len(), 40 | 64) && text.bytes().all(|b| b.is_ascii_hexdigit())
}

/// A branch as it is read, with its merge base once that is known.
struct Reading {
    branch: Branch,
    base:   String,
}

impl Reading {
    fn new(name: String, tip: String) -> Self {
        Self {
            branch: Branch {
                name,
                tip,
                commits: 0,
                changed: 0,
                conflicts: Vec::new(),
                call: Call::Land,
                reason: None,
            },
            base:   String::new(),
        }
    }

    fn unreadable(&mut self, why: String) {
        self.branch.call = Call::Unreadable;
        self.branch.reason = Some(why);
    }
}

/// Asks one thing of every branch of `readings` that has no other call yet than to land, and gives each
/// its answer. One git fails on is unreadable, and is asked nothing more.
fn each<A>(
    readings: &mut [Reading],
    ask: impl Fn(&[&Reading]) -> Result<Vec<A>, String>,
    take: impl Fn(&mut Reading, A),
) {
    let lands = |reading: &&mut Reading| reading.branch.call == Call::Land;
    let asked: Vec<&Reading> = readings
        .iter()
        .filter(|reading| reading.branch.call == Call::Land)
        .collect();
    let answers = in_one_go(&asked, ask);
    for (reading, answer) in readings.iter_mut().filter(lands).zip(answers) {
        match answer {
            Ok(answer) => take(reading, answer),
            Err(why) => reading.unreadable(why),
        }
    }
}

/// Reads each branch of `tips`, a name and its commit, against the commit `trunk`, and leaves out one the
/// trunk holds. A failure of git on a branch is that branch's call and never the report's.
///
/// # Errors
/// The trunk's own tree does not read.
pub(crate) fn read(
    root: &Path,
    trunk: &str,
    tips: Vec<(String, String)>,
) -> Result<Vec<Branch>, MilestoneError> {
    let trunk_tree = git(root, &["rev-parse", &format!("{trunk}^{{tree}}")])?;
    let trunk_tree = trunk_tree.trim();
    let tips_of = |some: &[&Reading]| -> Vec<String> {
        some.iter().map(|one| one.branch.tip.clone()).collect()
    };
    let mut readings: Vec<Reading> = tips
        .into_iter()
        .map(|(name, tip)| Reading::new(name, tip))
        .collect();
    each(
        &mut readings,
        |some| {
            let tips = tips_of(some);
            let tips: Vec<&str> = tips.iter().map(String::as_str).collect();
            let args = [&["rev-list", "--parents"], &tips[..], &["--not", trunk, "--"]].concat();
            Ok(commits_of(&said(root, &args, None)?, &tips))
        },
        |reading, commits| reading.branch.commits = commits,
    );
    readings.retain(|one| one.branch.commits > 0 || one.branch.call == Call::Unreadable);
    each(
        &mut readings,
        |some| {
            let ranges: Vec<String> = tips_of(some)
                .iter()
                .map(|tip| format!("{trunk}...{tip}"))
                .collect();
            let mut args = vec!["rev-parse"];
            args.extend(ranges.iter().map(String::as_str));
            in_form(bases_of(&said(root, &args, None)?, some.len()))
        },
        |reading, base| {
            match base {
                Some(base) => reading.base = base,
                None => reading.branch.call = Call::Unrelated,
            }
        },
    );
    each(
        &mut readings,
        |some| {
            // A commit and the one to take for its parent, so what is counted leads to the tip.
            let pairs: String = some
                .iter()
                .map(|one| format!("{} {}\n", one.branch.tip, one.base))
                .collect();
            let args = [&["diff-tree", "--stdin", "-r", "-z"], &NUMSTAT[..]].concat();
            let tips = tips_of(some);
            let tips: Vec<&str> = tips.iter().map(String::as_str).collect();
            in_form(changed_of(&said(root, &args, Some(&pairs))?, &tips))
        },
        |reading, changed| reading.branch.changed = changed,
    );
    each(
        &mut readings,
        |some| {
            let pairs: String = some
                .iter()
                .map(|one| format!("{trunk} {}\n", one.branch.tip))
                .collect();
            let args = ["merge-tree", "--write-tree", "--name-only", "--no-messages", "--stdin"];
            let merges = in_form(merges_of(&said(root, &args, Some(&pairs))?))?;
            in_form((merges.len() == some.len()).then_some(merges))
        },
        |reading, merged| {
            match merged {
                Merged::Clean(tree) if tree == trunk_tree => reading.branch.call = Call::Empty,
                Merged::Clean(_) => {},
                Merged::Conflicted(files) if files.is_empty() => {
                    reading.unreadable("git names no file of its conflict".to_string());
                },
                Merged::Conflicted(files) => {
                    reading.branch.conflicts = files;
                    reading.branch.call = Call::MergeTrunk;
                },
            }
        },
    );
    Ok(readings.into_iter().map(|one| one.branch).collect())
}

/// Every branch, from `origin` and the local heads, that `trunk` does not
/// contain, except the trunk, the release line, `badges` and `HEAD`.
pub fn branches(root: &Path, trunk: &str, release: &str) -> Result<Vec<Branch>, MilestoneError> {
    let remote = format!("origin/{trunk}");
    let trunk_ref = if exists(root, &remote) { remote } else { trunk.to_string() };
    let trunk_tip = commit(root, &trunk_ref)?;
    let listing = git(root, &[
        "for-each-ref",
        "--format=%(objectname) %(refname)",
        "refs/heads",
        "refs/remotes/origin",
    ])?;
    // a name held both locally and on origin is read at origin's tip, since
    // the local one may be stale
    let mut tips: BTreeMap<String, String> = BTreeMap::new();
    for (tip, full) in listing.lines().filter_map(|line| line.split_once(' ')) {
        if let Some(name) = full.strip_prefix("refs/remotes/origin/") {
            tips.insert(name.to_string(), tip.to_string());
        } else if let Some(name) = full.strip_prefix("refs/heads/") {
            tips.entry(name.to_string())
                .or_insert_with(|| tip.to_string());
        }
    }
    let read_on = tips
        .into_iter()
        .filter(|(name, _)| name != trunk && name != release && !NEVER.contains(&name.as_str()))
        .collect();
    read(root, &trunk_tip, read_on)
}
