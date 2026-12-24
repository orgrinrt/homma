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

/// What git answers of each of `asked`, an answer or its words for each, in order, by one start for all
/// of them. Where that fails git does not say at which, so each is asked of alone, and the failure is
/// the one's that fails there.
fn in_one_go<T, A>(
    asked: &[T],
    ask: &impl Fn(&[T]) -> Result<Vec<A>, String>,
) -> Vec<Result<A, String>> {
    if asked.is_empty() {
        return Vec::new();
    }
    match ask(asked) {
        Ok(answers) => answers.into_iter().map(Ok).collect(),
        Err(why) if asked.len() == 1 => vec![Err(why)],
        Err(_) => {
            asked
                .chunks(1)
                .flat_map(|one| in_one_go(one, ask))
                .collect()
        },
    }
}

/// The exit of a git given a call it does not know.
const UNKNOWN_CALL: i32 = 129;

/// The exits a shell that ran git and saw a signal end it ends with by itself, the signal's number on top
/// of 128. The first of them is a git's own as well.
const OF_A_SIGNAL: std::ops::RangeInclusive<i32> = 130 ..= 192;

/// How a start of git failed, with why.
enum Failed {
    /// It ended by itself, so all it had to say is said.
    Ended(String),
    /// A signal ended it, or it was not run to its end, so it may have more to say than it did.
    Cut(String),
    /// It does not know the call, which is of its age and of nothing it was asked about.
    Unknown,
}

/// What `git` prints for `args`, `stdin` written to it, and how it failed where it did.
fn printed(root: &Path, args: &[&str], stdin: Option<&str>) -> (String, Option<Failed>) {
    match crate::release::git::named(root, args, &[], stdin) {
        Ok(out) if out.ok() => (out.stdout, None),
        Ok(out) if out.status == Some(UNKNOWN_CALL) && !out.stderr.trim().is_empty() => {
            (out.stdout, Some(Failed::Unknown))
        },
        Ok(out) if out.status.is_some_and(|exit| !OF_A_SIGNAL.contains(&exit)) => {
            let why = why_of(&out.stderr);
            (out.stdout, Some(Failed::Ended(why)))
        },
        Ok(out) if out.stderr.trim().is_empty() => {
            (
                out.stdout,
                Some(Failed::Cut("a signal ended git".to_string())),
            )
        },
        Ok(out) => {
            let why = why_of(&out.stderr);
            (out.stdout, Some(Failed::Cut(why)))
        },
        Err(e) => (String::new(), Some(Failed::Cut(e.to_string()))),
    }
}

/// The same, where nothing it printed is of use once it failed.
fn said(root: &Path, args: &[&str], stdin: Option<&str>) -> Result<String, String> {
    match printed(root, args, stdin) {
        (said, None) => Ok(said),
        (_, Some(Failed::Ended(why) | Failed::Cut(why))) => Err(why),
        (_, Some(Failed::Unknown)) => Err("git does not know the call".to_string()),
    }
}

/// Why git failed, of all that was written on its standard error: the lines it begins as its own, since
/// what merges a file for it writes there too, or all of them where it begins none.
pub(crate) fn why_of(written: &str) -> String {
    let lines = |own: bool| -> Vec<&str> {
        written
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .filter(|line| !own || line.starts_with("error: ") || line.starts_with("fatal: "))
            .collect()
    };
    let why = [lines(true), lines(false)]
        .into_iter()
        .find(|lines| !lines.is_empty())
        .unwrap_or_else(|| vec!["git gave no reason"]);
    why.join("\n")
}

/// The words for an answer of git's that is not in the form it is asked for in.
const OUT_OF_FORM: &str = "git answered in a form that is not read here";

/// `read`, or the words for an answer that is out of form.
fn in_form<A>(read: Option<A>) -> Result<A, String> {
    read.ok_or_else(|| OUT_OF_FORM.to_string())
}

/// What merging each of `tips` into `trunk` came to, in order. Git ends at the first merge it refuses,
/// having printed all before it, so that is the one after the last printed, and the merges go on after
/// it, each made once. Where it was cut off it may have printed none of what it made, so which merge that
/// was in is not known, and each branch left is asked of alone.
///
/// # Errors
/// This git does not know the call, which says nothing of any of them.
fn merged(
    root: &Path,
    trunk: &str,
    tips: &[&str],
) -> Result<Vec<Result<Merged, String>>, MilestoneError> {
    let mut merged = Vec::with_capacity(tips.len());
    while merged.len() < tips.len() {
        let left = &tips[merged.len() ..];
        let pairs: String = left.iter().map(|tip| format!("{trunk} {tip}\n")).collect();
        let args = ["merge-tree", "--write-tree", "--name-only", "--no-messages", "--stdin"];
        let (said, failed) = printed(root, &args, Some(&pairs));
        merged.extend(merges_of(&said).into_iter().take(left.len()).map(Ok));
        let left = &tips[merged.len() ..];
        match failed {
            Some(Failed::Unknown) => return Err(MilestoneError::GitTooOld),
            _ if left.is_empty() => {},
            Some(Failed::Cut(_)) if tips.len() > 1 => {
                for one in left.chunks(1) {
                    merged.extend(self::merged(root, trunk, one)?);
                }
            },
            Some(Failed::Ended(why) | Failed::Cut(why)) => merged.push(Err(why)),
            None => merged.push(Err(OUT_OF_FORM.to_string())),
        }
    }
    Ok(merged)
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
/// and `0` where it is not, its tree, the files in conflict, and an empty field. They are read up to the
/// first that is not whole.
pub(crate) fn merges_of(printed: &str) -> Vec<Merged> {
    let mut fields = printed.split_terminator('\0');
    let mut whole = || {
        let clean = fields.next()?;
        let tree = fields.next().filter(|tree| is_id(tree))?;
        let mut files = Vec::new();
        loop {
            match fields.next()? {
                "" => break,
                file => files.push(file.to_string()),
            }
        }
        match clean {
            "1" => Some(Merged::Clean(tree.to_string())),
            "0" => Some(Merged::Conflicted(files)),
            _ => None,
        }
    };
    std::iter::from_fn(&mut whole).collect()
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

    /// Whether nothing read of it so far says another call.
    fn lands(&self) -> bool {
        self.branch.call == Call::Land
    }

    fn unreadable(&mut self, why: String) {
        self.branch.call = Call::Unreadable;
        self.branch.reason = Some(why);
    }
}

/// The commit of each of `some`, in order.
fn tips_of<'a>(some: &[&'a Reading]) -> Vec<&'a str> {
    some.iter().map(|one| one.branch.tip.as_str()).collect()
}

/// Asks one thing of every branch of `readings` that has no other call yet than to land, and gives each
/// its answer. One git fails on is unreadable, and is asked nothing more.
///
/// # Errors
/// Git could not be asked at all.
fn each<A>(
    readings: &mut [Reading],
    ask: impl Fn(&[&Reading]) -> Result<Vec<Result<A, String>>, MilestoneError>,
    take: impl Fn(&mut Reading, A),
) -> Result<(), MilestoneError> {
    let asked: Vec<&Reading> = readings.iter().filter(|one| one.lands()).collect();
    let answers = ask(&asked)?;
    for (reading, answer) in readings.iter_mut().filter(|one| one.lands()).zip(answers) {
        match answer {
            Ok(answer) => take(reading, answer),
            Err(why) => reading.unreadable(why),
        }
    }
    Ok(())
}

/// The trunk, by its commit and by its name.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Trunk<'a> {
    pub(crate) id:   &'a str,
    pub(crate) name: &'a str,
}

/// The name of a `file` in conflict. One that is a directory on the other side git names for the side that
/// holds it, `<path>~<side>` and a number after an `_` where that is taken, by what it was given for that
/// side. That is the commit, so of the `sides`, each its commit and its name, it is given the name, as git
/// writes one.
fn for_its_side(file: &str, sides: [(&str, &str); 2]) -> String {
    let taken = |rest: &str| {
        rest.strip_prefix('_')
            .map_or(rest.is_empty(), |n| n.bytes().all(|b| b.is_ascii_digit()))
    };
    sides
        .into_iter()
        .find_map(|(id, name)| {
            let (path, rest) = file.rsplit_once(&format!("~{id}"))?;
            taken(rest).then(|| format!("{path}~{}{rest}", name.replace('/', "_")))
        })
        .unwrap_or_else(|| file.to_string())
}

/// Reads each branch of `tips`, a name and its commit, against `trunk`, and leaves out one the
/// trunk holds. A failure of git on a branch is that branch's call and never the report's.
///
/// # Errors
/// The trunk's own tree does not read, or git is too old to be asked.
pub(crate) fn read(
    root: &Path,
    trunk: Trunk<'_>,
    tips: Vec<(String, String)>,
) -> Result<Vec<Branch>, MilestoneError> {
    let trunk_tree = git(root, &["rev-parse", &format!("{}^{{tree}}", trunk.id)])?;
    let trunk_tree = trunk_tree.trim();
    let mut readings: Vec<Reading> = tips
        .into_iter()
        .map(|(name, tip)| Reading::new(name, tip))
        .collect();
    each(
        &mut readings,
        |some| {
            Ok(in_one_go(&tips_of(some), &|tips| {
                let args = [&["rev-list", "--parents"], tips, &["--not", trunk.id, "--"]].concat();
                Ok(commits_of(&said(root, &args, None)?, tips))
            }))
        },
        |reading, commits| reading.branch.commits = commits,
    )?;
    readings.retain(|one| one.branch.commits > 0 || !one.lands());
    each(
        &mut readings,
        |some| {
            Ok(in_one_go(&tips_of(some), &|tips| {
                let ranges: Vec<String> = tips
                    .iter()
                    .map(|tip| format!("{}...{tip}", trunk.id))
                    .collect();
                let mut args = vec!["rev-parse"];
                args.extend(ranges.iter().map(String::as_str));
                in_form(bases_of(&said(root, &args, None)?, tips.len()))
            }))
        },
        |reading, base| {
            match base {
                Some(base) => reading.base = base,
                None => reading.branch.call = Call::Unrelated,
            }
        },
    )?;
    each(
        &mut readings,
        |some| {
            Ok(in_one_go(some, &|some| {
                // A commit and the one to take for its parent, so what is counted leads to the tip.
                let pairs: String = some
                    .iter()
                    .map(|one| format!("{} {}\n", one.branch.tip, one.base))
                    .collect();
                let args = [&["diff-tree", "--stdin", "-r", "-z"], &NUMSTAT[..]].concat();
                in_form(changed_of(
                    &said(root, &args, Some(&pairs))?,
                    &tips_of(some),
                ))
            }))
        },
        |reading, changed| reading.branch.changed = changed,
    )?;
    each(
        &mut readings,
        |some| merged(root, trunk.id, &tips_of(some)),
        |reading, merged| {
            match merged {
                Merged::Clean(tree) if tree == trunk_tree => reading.branch.call = Call::Empty,
                Merged::Clean(_) => {},
                Merged::Conflicted(files) if files.is_empty() => {
                    reading.unreadable("git names no file of its conflict".to_string());
                },
                Merged::Conflicted(files) => {
                    let sides =
                        [(trunk.id, trunk.name), (&reading.branch.tip, &reading.branch.name)];
                    reading.branch.conflicts =
                        files.iter().map(|file| for_its_side(file, sides)).collect();
                    reading.branch.call = Call::MergeTrunk;
                },
            }
        },
    )?;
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
    let trunk = Trunk {
        id:   &trunk_tip,
        name: &trunk_ref,
    };
    read(root, trunk, read_on)
}
