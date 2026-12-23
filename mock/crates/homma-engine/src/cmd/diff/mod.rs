//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma diff`: a change in the form it is worth reading in, a small one whole and a large one as its
//! files and hunks, with a line to type for each thing left out.

use std::io::Write as _;
use std::path::Path;

use anyhow::{Context, Result, anyhow};
use homma_api::AskConfig;
use homma_core::Config;
use homma_core::change::{self, Change, Of, Unread};
use homma_core::release::git;
use homma_core::release::git::patch::{Became, FileChange, Hunk};
use kolli::set;
use serde::Serialize;

use crate::cli::Homma;
use crate::cli::diff::{Abstract, Commit, Diff, Hunk as HunkFlag, Range, Whole};
use crate::cli::values::Place;
use crate::cmd::more::quoted::spelled;
use crate::cmd::more::{self, Answer, Cut, Line, Word};
use crate::cmd::{Outcome, summary};

mod gist;
mod short;

/// How the change is to be given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Form<'a> {
    /// Whole where it is small, and in the short form where it is not.
    Fitting,
    /// The hunks that begin at these places.
    Hunks(Vec<Place<'a>>),
    Whole,
    Abstract,
}

/// What the line asks for.
#[derive(Debug, Clone)]
pub struct Asked<'a> {
    pub of:    Of<'a>,
    pub form:  Form<'a>,
    pub paths: &'a [&'a str],
}

/// The answer under `--output json`.
#[derive(Debug, Serialize)]
struct Document<'a> {
    patch:       &'a str,
    bytes:       usize,
    added:       u64,
    deleted:     u64,
    files:       Vec<InFile<'a>>,
    in_conflict: &'a [String],
    not_tracked: &'a [String],
}

#[derive(Debug, Serialize)]
struct InFile<'a> {
    path:    &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    from:    Option<&'a str>,
    /// Neither where git holds the file as not text.
    #[serde(skip_serializing_if = "Option::is_none")]
    added:   Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    deleted: Option<u64>,
    is:      Vec<String>,
    hunks:   Vec<InHunk<'a>>,
}

#[derive(Debug, Serialize)]
struct InHunk<'a> {
    place:   String,
    added:   u64,
    deleted: u64,
    heading: String,
    text:    &'a str,
}

/// The answer of `--abstract` under `--output json`.
#[derive(Debug, Serialize)]
struct AbstractDocument<'a> {
    patch:      &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    r#abstract: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    note:       Option<&'a str>,
}

/// A file and those of its hunks that are given.
type Given<'a> = (&'a FileChange, Vec<&'a Hunk>);

/// Every hunk of every file.
fn every(change: &Change) -> Vec<Given<'_>> {
    change
        .patch
        .files
        .iter()
        .map(|file| (file, file.hunks().collect()))
        .collect()
}

/// The hunks that begin at `places`, each file's in its order, or why one is none. A file of another
/// type is given whole, since one of its two sections does not apply without the other.
fn chosen<'a>(change: &'a Change, places: &[Place<'_>]) -> Result<Vec<Given<'a>>, String> {
    let files = &change.patch.files;
    let named = |file: &FileChange, at: &Place<'_>| short::shown(&file.path) == at.path;
    for at in places {
        let mut hunks = files
            .iter()
            .filter(|file| named(file, at))
            .flat_map(|file| file.hunks().map(move |hunk| (file, hunk)))
            .peekable();
        if hunks.peek().is_none() {
            let known = files.iter().map(|file| short::shown(&file.path));
            return Err(format!(
                "no hunk begins at {at}: the change has none in such a file, and its files are {}",
                some_of(known.collect())
            ));
        }
        let mut known: Vec<_> = hunks.collect();
        if !known.iter().any(|(_, hunk)| hunk.line == at.line) {
            // the nearest first, since a place that is none is most often one that moved
            known.sort_by_key(|(_, hunk)| hunk.line.abs_diff(at.line));
            let known = known.iter().map(|(file, hunk)| short::place(file, hunk));
            return Err(format!(
                "no hunk begins at {at}: the nearest of the file are {}",
                some_of(known.collect())
            ));
        }
    }
    let asked = |file: &FileChange, hunk: &Hunk| {
        places
            .iter()
            .any(|at| at.line == hunk.line && named(file, at))
    };
    Ok(files
        .iter()
        .map(|file| {
            let all = file.became == Became::OfAnotherType && file.hunks().any(|h| asked(file, h));
            let hunks: Vec<_> = file
                .hunks()
                .filter(|hunk| all || asked(file, hunk))
                .collect();
            (file, hunks)
        })
        .filter(|(_, hunks)| !hunks.is_empty())
        .collect())
}

/// The first few of `names` on one line, and how many more there are.
fn some_of(names: Vec<String>) -> String {
    const FEW: usize = 5;
    let more = names.len().saturating_sub(FEW);
    let few = names.iter().take(FEW).map(String::as_str);
    let few = few.collect::<Vec<_>>().join(", ");
    match (names.len(), more) {
        (0, _) => "none".to_string(),
        (_, 0) => few,
        _ => format!("{few} and {more} more"),
    }
}

/// A patch of the hunks of `given`.
fn patch_of(change: &Change, given: &[Given<'_>]) -> String {
    let mut out = String::new();
    for (file, hunks) in given {
        for section in &file.sections {
            let its = section.hunks.iter().filter(|hunk| hunks.contains(hunk));
            let its: String = its.map(|hunk| change.patch.hunk(hunk)).collect();
            if !its.is_empty() {
                out.push_str(change.patch.head(section));
                out.push_str(&its);
            }
        }
    }
    out
}

fn document<'a>(change: &'a Change, digest: &'a str, given: &[Given<'a>]) -> Document<'a> {
    let patch = &change.patch;
    let (added, deleted) = short::counts(patch);
    let files = given.iter().map(|(file, hunks)| {
        InFile {
            path:    &file.path,
            from:    match &file.became {
                Became::Moved(from) => Some(from),
                _ => None,
            },
            added:   file.counts.map(|(added, _)| added),
            deleted: file.counts.map(|(_, deleted)| deleted),
            is:      short::is(file),
            hunks:   hunks
                .iter()
                .map(|hunk| {
                    InHunk {
                        place:   short::place(file, hunk),
                        added:   hunk.added,
                        deleted: hunk.deleted,
                        heading: short::heading(patch, hunk),
                        text:    patch.hunk(hunk),
                    }
                })
                .collect(),
        }
    });
    Document {
        patch: digest,
        bytes: patch.bytes.len(),
        added,
        deleted,
        files: files.collect(),
        in_conflict: &change.in_conflict,
        not_tracked: &change.not_tracked,
    }
}

/// `$line`, the call with a form given, with the change and the paths of `$asked` as they were given.
macro_rules! again {
    ($asked:ident, $line:expr) => {{
        let paths = $asked.paths.iter().map(|path| Word::read(path));
        let line = $line.operands(paths.collect::<Result<_, _>>()?)?;
        match $asked.of {
            Of::Tree => line.typed(),
            Of::Range(range) => {
                line.with_value::<Range, _>(Word::read(range.text())?)
                    .typed()
            },
            Of::Commit(commit) => line.with_value::<Commit, _>(Word::read(commit)?).typed(),
        }
    }};
}

/// The largest hunk of `change`, the first of those as large.
fn largest(change: &Change) -> Option<(&FileChange, &Hunk)> {
    let length = |hunk: &Hunk| change.patch.hunk(hunk).len();
    change
        .patch
        .files
        .iter()
        .flat_map(|file| file.hunks().map(move |hunk| (file, hunk)))
        .reduce(|best, next| if length(next.1) > length(best.1) { next } else { best })
}

/// The short form of `change` with what it leaves out offered, an abstract of it where `on`.
///
/// # Errors
/// A word of the call that was read once is not read again.
fn short_form(change: &Change, digest: &str, asked: &Asked<'_>, on: bool) -> Result<Answer> {
    let line = || Line::<Diff, set![Homma]>::new();
    let mut answer = Answer::of(short::form(change, digest));
    if let Some((file, hunk)) = largest(change) {
        let place = Word::read(&short::place(file, hunk))?;
        let line = again!(asked, line().with_one_of::<HunkFlag, _>(place));
        answer = answer.choice("one hunk by its place, the largest", line);
    }
    let whole = again!(asked, line().with::<Whole, _>());
    answer = answer.choice("the whole patch", whole);
    if on {
        let gist = again!(asked, line().with::<Abstract, _>());
        answer = answer.choice("an abstract of it", gist);
    }
    Ok(answer)
}

/// One line on standard error. A stream whose reader is gone has nobody to tell.
fn tell(line: &str) {
    let _ = writeln!(std::io::stderr(), "homma: {line}");
}

/// The bounds `homma ask` keeps its answers under, which hold for an abstract too.
fn bounds(cfg: Option<&Config>) -> Result<AskConfig> {
    match cfg.and_then(|cfg| cfg.ask.as_ref()) {
        Some(table) => table.clone().try_into().context("reading `[ask]`"),
        None => Ok(AskConfig::default()),
    }
}

/// `homma diff`, called in `here`, answered through the frame of the workspace at `root`.
///
/// # Errors
/// `here` is in no work tree, git refused what was asked, a table does not read, or the streams cannot
/// be written.
pub fn run(
    here: &Path,
    root: &Path,
    cfg: Option<&Config>,
    asked: &Asked<'_>,
    json: bool,
) -> Result<Outcome> {
    let more = more::settings(cfg)?;
    let summary = cfg.map(summary::settings).transpose()?.unwrap_or_default();
    let tree = git::work_tree::locate(here)?
        .ok_or_else(|| anyhow!("{} is in no git work tree", here.display()))?;
    let say = |cut, text| more::said(root, &more, cut, &Answer::of(text));
    let say_json = |text: serde_json::Result<String>| say(Cut::Never, text? + "\n");

    let change = match change::read(here, tree.root(), asked.of, asked.paths) {
        Ok(change) => change,
        Err(why @ Unread::Nowhere(_)) => {
            tell(&spelled(&why.to_string()));
            return Ok(Outcome::Exit(1));
        },
        Err(why) => return Err(why.into()),
    };
    let patch = &change.patch;
    let digest = &blake3::hash(&patch.bytes).to_hex()[.. 16];
    let given = match &asked.form {
        Form::Hunks(places) => {
            match chosen(&change, places) {
                Ok(given) => given,
                Err(why) => {
                    tell(&why);
                    return Ok(Outcome::Exit(1));
                },
            }
        },
        _ => every(&change),
    };

    // why the abstract asked for is not there
    let mut none = None;
    if asked.form == Form::Abstract && (json || !change.is_none()) {
        let made = if patch.text.is_empty() {
            Err("there is no abstract: no file git tracks changed".to_string())
        } else {
            gist::of(tree.root(), &summary, &bounds(cfg)?, digest, &patch.text)
        };
        if json {
            return say_json(serde_json::to_string_pretty(&AbstractDocument {
                patch:      digest,
                r#abstract: made.as_ref().ok().map(|gist| gist.text.as_str()),
                note:       made.as_ref().err().map(String::as_str),
            }));
        }
        match made {
            Ok(gist) => {
                let outcome = more::said(root, &more, Cut::AtTheCap, &Answer::made(gist.text))?;
                let kept = if gist.kept { "kept from before" } else { "made now" };
                tell(&format!("an abstract of patch {digest}, {kept}"));
                return Ok(outcome);
            },
            Err(why) => none = Some(why),
        }
    }

    let text = match asked.form {
        Form::Hunks(_) => patch_of(&change, &given),
        _ => short::beside(&change) + &patch.text,
    };
    let two_caps = usize::try_from(more.cap_bytes.get().saturating_mul(2)).unwrap_or(usize::MAX);
    let too_large = asked.form == Form::Fitting && text.len() > two_caps;
    // what is beside a patch has no shorter form
    let is_short = !patch.text.is_empty() && (too_large || none.is_some());
    let replaced =
        (json || !is_short) && !patch.is_text() && text.contains(char::REPLACEMENT_CHARACTER);
    let outcome = if json {
        say_json(serde_json::to_string_pretty(&document(
            &change, digest, &given,
        )))?
    } else if change.is_none() {
        say(Cut::Never, "no change\n".to_string())?
    } else if is_short {
        let answer = short_form(&change, digest, asked, summary.enabled)?;
        more::said(root, &more, Cut::AtTheCap, &answer)?
    } else {
        say(Cut::AtTheCap, text)?
    };
    if let Some(why) = none {
        tell(&why);
    }
    if replaced {
        tell("a byte that is not UTF-8 is printed replaced, so this does not apply as a patch");
    }
    Ok(outcome)
}
