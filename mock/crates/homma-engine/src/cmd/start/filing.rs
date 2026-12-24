//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A failure handed on, once a kind until a start sees the kind pass: to the program `[start] file`
//! names, with the kind's id and its one line as arguments. The ids handed lie in a file beside the
//! start record and the failures the program did not take in another, which also holds the passes a
//! hander that did not hold the hand-on lock saw. Every write of the two files is whole and made under
//! the record's lock, held for the write alone and never while the program runs; handing on is done
//! by one hander at a time under the tree's hand-on lock, tried once. One budget, `[start] file_seconds`,
//! bounds all the handing on of one hander, and the first failure the program does not take ends it
//! there, every failure not yet handed staying owed.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use homma_api::StartConfig;
use homma_core::Config;
use serde::{Deserialize, Serialize};

use super::program;
use super::record::{self, Judged, Outcome, Record, Step};
use crate::cmd::surface::{Drift, Read, Reported, SHARED_PLACE};
use crate::cmd::util::bounded;
use crate::files::{self, Lock};

/// What leads the id of the kind of a step's failure.
const STEP: &str = "step:";

/// What leads the id of the kind of a drift.
const DRIFT: &str = "drift:";

/// What leads the id of the kind of a fault a rehearsal names.
const REHEARSAL: &str = "rehearsal:";

/// What leads the id of the kind of a removal that failed or that the run refused.
const REMOVAL: &str = "removal:";

/// The id of the kind of a failure of the step `id`.
pub(crate) fn step_kind(id: &str) -> String {
    format!("{STEP}{id}")
}

/// The id of the kind of a failure of the removal row `id`.
pub(crate) fn removal_kind(id: &str) -> String {
    format!("{REMOVAL}{id}")
}

/// The id of the kind of the drift of the row `row` at the place `place`, by the word of each.
pub(crate) fn drift_kind(row: &str, place: &str) -> String {
    format!("{DRIFT}{row}:{place}")
}

/// Whether `id` is the kind of a drift.
pub(crate) fn is_drift(id: &str) -> bool {
    id.starts_with(DRIFT)
}

/// Whether `id` is the kind of a reported miss of the surface check, which has no word leading it, as
/// the kinds of the steps, the removals, the drifts and the rehearsal's faults have.
pub(crate) fn is_miss(id: &str) -> bool {
    ![STEP, REMOVAL, DRIFT, REHEARSAL]
        .iter()
        .any(|lead| id.starts_with(lead))
}

/// A failure of a kind: its id, and the one line handed with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Failure {
    /// The kind's id.
    pub(crate) id:   String,
    /// The one line.
    pub(crate) line: String,
}

/// What a hander saw: the failures it found, and the kinds it saw pass.
#[derive(Debug, Default)]
pub(crate) struct Seen {
    /// The failures, each a kind.
    pub(crate) failed: Vec<Failure>,
    /// The kinds that passed, by id.
    pub(crate) passed: Vec<String>,
}

/// One entry of the file of failures owed: a failure the program did not take, or the pass of a
/// kind a hander that did not hold the hand-on lock saw, kept in the order seen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    /// The kind's id.
    id:     String,
    /// The line of a failure, none for a pass.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    line:   String,
    /// When it was seen.
    seen:   String,
    /// The entry is a pass.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    passed: bool,
}

/// The file of failures owed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Owed {
    /// The entries, in the order seen.
    owed: Vec<Entry>,
}

/// What the two files hold, read and written together.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct State {
    /// The ids handed.
    filed: Vec<String>,
    /// The failures owed.
    owed:  Owed,
    /// The file of failures owed did not read and is replaced by what is written.
    lost:  bool,
}

impl State {
    /// The last entry of the kind `id`.
    fn last(&self, id: &str) -> Option<&Entry> {
        self.owed.owed.iter().rev().find(|e| e.id == id)
    }

    /// `failure` seen at `at`: a failure of the kind already owed with no pass after it is the same
    /// failure, handed as one with the later line, and any other is added after the entries.
    fn fail(&mut self, failure: Failure, at: &str) {
        let last = self.owed.owed.iter().rposition(|e| e.id == failure.id);
        match last {
            Some(i) if !self.owed.owed[i].passed => self.owed.owed[i].line = failure.line,
            _ => {
                self.owed.owed.push(Entry {
                    id:     failure.id,
                    line:   failure.line,
                    seen:   at.to_string(),
                    passed: false,
                });
            },
        }
    }

    /// The kind `id` seen passing at `at`: kept only where a kind is held or owed, the pass of a kind
    /// nobody holds being no news, and once after the last entry of the kind.
    fn pass(&mut self, id: String, at: &str) {
        let held = self.filed.contains(&id) || self.owed.owed.iter().any(|e| e.id == id);
        if held && !self.last(&id).is_some_and(|e| e.passed) {
            self.owed.owed.push(Entry {
                id,
                line: String::new(),
                seen: at.to_string(),
                passed: true,
            });
        }
    }

    /// The next failure to hand, in the order seen, the entries before it applied: a pass takes its id
    /// out of the file of ids handed, and a failure of a kind the file holds was handed already and
    /// is dropped.
    fn next(&mut self) -> Option<Entry> {
        while let Some(first) = self.owed.owed.first().cloned() {
            if first.passed {
                self.filed.retain(|i| *i != first.id);
            } else if !self.filed.contains(&first.id) {
                return Some(first);
            }
            self.owed.owed.remove(0);
        }
        None
    }

    /// The failure of the kind `id` taken by the program: the id is kept, and the entry is out.
    fn taken(&mut self, id: &str) {
        if !self.filed.iter().any(|i| i == id) {
            self.filed.push(id.to_string());
        }
        if let Some(at) = self.owed.owed.iter().position(|e| e.id == id && !e.passed) {
            self.owed.owed.remove(at);
        }
    }

    /// The ids of the failures owed, once each, in the order seen.
    fn failures(&self) -> Vec<String> {
        let mut ids: Vec<String> = Vec::new();
        for e in self.owed.owed.iter().filter(|e| !e.passed) {
            if !ids.contains(&e.id) {
                ids.push(e.id.clone());
            }
        }
        ids
    }
}

/// The two files of a tree, the record they are written under and the hand-on lock.
pub(crate) struct Files {
    /// The tree's start record, whose lock the writes of the two files are made under.
    record: PathBuf,
    /// The ids handed.
    filed:  PathBuf,
    /// The failures owed.
    owed:   PathBuf,
    /// The file of the hand-on lock.
    lock:   PathBuf,
    /// What was said of a file that did not read, not yet printed.
    notes:  Mutex<Vec<String>>,
}

impl Files {
    /// The files of `tree`.
    pub(crate) fn of(tree: &Judged) -> Self {
        Self {
            record: tree.record(),
            filed:  tree.filed(),
            owed:   tree.owed(),
            lock:   tree.hand_lock(),
            notes:  Mutex::new(Vec::new()),
        }
    }

    /// What the two files hold now.
    fn read(&self) -> Result<State> {
        let filed = record::filed(&self.filed)?;
        let (owed, lost) = match std::fs::read_to_string(&self.owed) {
            Ok(text) => {
                match toml::from_str::<Owed>(&text) {
                    Ok(owed) => (owed, false),
                    Err(e) => {
                        let note = format!(
                            "the file of failures owed, {}, does not read ({}), so it is replaced \
                             and what it held is lost",
                            self.owed.display(),
                            e.message().replace('\n', " ")
                        );
                        self.notes
                            .lock()
                            .unwrap_or_else(|p| p.into_inner())
                            .push(note);
                        (Owed::default(), true)
                    },
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Owed::default(), false),
            Err(e) => {
                return Err(e).with_context(|| format!("reading {}", self.owed.display()));
            },
        };
        Ok(State {
            filed,
            owed,
            lost,
        })
    }

    /// The change `change` made to what the files hold, written whole where it changed anything, all
    /// under the record's lock and nothing else.
    fn change<T>(&self, change: impl FnOnce(&mut State) -> T) -> Result<T> {
        record::locked(&self.record, || {
            let before = self.read()?;
            let mut after = before.clone();
            let out = change(&mut after);
            if after.filed != before.filed {
                Self::write(&self.filed, "start-filed", &lines(&after.filed))?;
            }
            if after.owed != before.owed || after.lost {
                let text = if after.owed.owed.is_empty() {
                    String::new()
                } else {
                    toml::to_string(&after.owed).context("the file of failures owed")?
                };
                Self::write(&self.owed, "start-owed", &text)?;
            }
            Ok(out)
        })
    }

    /// `text` written whole over `path`, the file taken out where it is empty.
    fn write(path: &Path, name: &str, text: &str) -> Result<()> {
        if text.is_empty() {
            return match std::fs::remove_file(path) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(e).with_context(|| format!("removing {}", path.display())),
            };
        }
        let dir = path.parent().context("the file has a directory")?;
        files::write_atomic(dir, name, path, text)
    }

    /// Every id the files hold, handed or owed as a failure, once each: the kinds a hander may see
    /// pass.
    pub(crate) fn kinds(&self) -> Result<Vec<String>> {
        let state = self.read()?;
        let mut ids = state.filed.clone();
        for id in state.failures() {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        Ok(ids)
    }

    /// What was said of a file that did not read, taken out.
    fn take_notes(&self) -> Vec<String> {
        std::mem::take(&mut *self.notes.lock().unwrap_or_else(|p| p.into_inner()))
    }
}

/// `ids` as the lines of the file of ids handed.
fn lines(ids: &[String]) -> String {
    ids.iter().map(|id| format!("{id}\n")).collect()
}

/// What a hander needs: the program's key, the root it runs from and the files.
pub(crate) struct Hand<'a> {
    /// The `[start]` table: `file` and `file_seconds`.
    pub(crate) start: &'a StartConfig,
    /// The content repository's root, which the program runs from.
    pub(crate) root:  &'a Path,
    /// The tree's files.
    pub(crate) files: &'a Files,
}

/// The program `argv` run with the failure's id and its line, bounded by `limit` with its group:
/// whether it took it, by exit 0. A program that is not found, or exits otherwise, or is ended, did
/// not.
fn taken(root: &Path, argv: &[String], entry: &Entry, limit: Duration) -> bool {
    let Some(mut command) = program::command(root, argv) else {
        return false;
    };
    command
        .arg(&entry.id)
        .arg(&entry.line)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let Ok(child) = bounded::spawn(&mut command) else {
        return false;
    };
    matches!(bounded::run(child, "", limit), Ok(ran) if ran.status.success())
}

/// What `seen` is handed on: the failures and the passes written first to the file of failures owed,
/// so it always holds what is owed, then, where the hand-on lock is got at one try, every entry in the
/// order seen, each failure to the program and each pass out of the file of ids handed. The lines to
/// say: one for each failure kept owed, and what was said of a file that did not read. Where `[start]
/// file` is unset nothing is handed and nothing is kept.
///
/// # Errors
/// A file cannot be read or written.
pub(crate) fn hand_on(hand: &Hand<'_>, seen: Seen) -> Result<Vec<String>> {
    let Some(argv) = hand.start.file.as_deref() else {
        return Ok(Vec::new());
    };
    let ends = Instant::now() + Duration::from_secs(hand.start.file_seconds());
    let files = hand.files;
    let at = jiff::Timestamp::now().to_string();
    let own: Vec<String> = seen.failed.iter().map(|f| f.id.clone()).collect();
    files.change(|state| {
        for failure in seen.failed {
            state.fail(failure, &at);
        }
        for id in seen.passed {
            state.pass(id, &at);
        }
    })?;
    let dir = files.lock.parent().context("the lock has a directory")?;
    std::fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
    let mut said = Vec::new();
    let Some(_held) = Lock::take_within(&files.lock, Duration::ZERO)? else {
        if !own.is_empty() {
            said.push(format!(
                "another hander holds the hand-on lock, so the failures of {} are kept owed, to be \
                 handed by the hander that holds it or by the next",
                own.iter()
                    .map(|id| format!("`{id}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        said.extend(files.take_notes());
        return Ok(said);
    };
    while let Some(entry) = files.change(State::next)? {
        let left = ends.saturating_duration_since(Instant::now());
        let spent = left.is_zero();
        if spent || !taken(hand.root, argv, &entry, left) {
            let rest = files.change(|state| state.failures())?;
            if spent {
                said.push(format!(
                    "the budget `[start] file_seconds` of the handing on is spent, so the failures \
                     of {} are kept owed, to be handed at a later start",
                    quoted(&rest)
                ));
            } else {
                said.push(format!(
                    "the program `[start] file` names did not take `{}`, so it and every failure \
                     after it, {}, are kept owed, to be handed at a later start",
                    entry.id,
                    quoted(&rest)
                ));
            }
            break;
        }
        files.change(|state| state.taken(&entry.id))?;
    }
    said.extend(files.take_notes());
    Ok(said)
}

/// `ids` in backticks, joined by a comma.
fn quoted(ids: &[String]) -> String {
    ids.iter()
        .map(|id| format!("`{id}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// What a start's own part saw of the surface check: each `reported` miss and each of the `drifts` a
/// failure of its kind, and where the check looked for them, each miss kind the files hold that is no
/// longer reported and each drift kind they hold that is no longer found a pass.
///
/// # Errors
/// A file cannot be read.
pub(crate) fn of_check(
    files: &Files,
    reported: &[Reported],
    drifts: &[Drift],
    read: &Read,
) -> Result<Seen> {
    let found: Vec<(String, String)> = drifts
        .iter()
        .map(|d| (drift_kind(&d.row, d.place), d.line.to_string()))
        .collect();
    let failed = reported
        .iter()
        .map(|m| (m.id.clone(), m.line.to_string()))
        .chain(found.iter().cloned())
        .map(|(id, line)| {
            Failure {
                id,
                line,
            }
        })
        .collect();
    let passed = if matches!(read, Read::Nothing) {
        Vec::new()
    } else {
        // What the rows alone say was looked for by either, a drift at a place homma writes by one.
        let looked = |id: &String| {
            *read == Read::All || is_miss(id) || id.ends_with(&format!(":{SHARED_PLACE}"))
        };
        files
            .kinds()?
            .into_iter()
            .filter(looked)
            .filter(|id| {
                (is_miss(id) && !reported.iter().any(|r| r.id == *id))
                    || (is_drift(id) && !found.iter().any(|(kind, _)| kind == id))
            })
            .collect()
    };
    Ok(Seen {
        failed,
        passed,
    })
}

/// The line of a step that failed or stopped the start: its id, what became of it and the last line
/// it kept.
fn step_line(step: &Step) -> String {
    let what = if step.outcome == Outcome::Stopped { "stopped the start" } else { "failed" };
    match step.kept.iter().rev().find(|l| !l.trim().is_empty()) {
        Some(last) => format!("the step `{}` {what}: {}", step.id, last.trim()),
        None => format!("the step `{}` {what}", step.id),
    }
}

/// What the record holds of its removals and its steps: each removal failed, which takes no `miss`
/// and fails as a step of `stop` does, and each step failed, reported or stopped a failure of its
/// kind, and each removal or step passed a pass of it.
fn steps(rec: &Record) -> Seen {
    let mut seen = Seen::default();
    for removal in &rec.removals {
        let kind = removal_kind(&removal.id);
        match removal.outcome {
            Outcome::Failed => {
                let last = removal.lines.iter().rev().find(|l| !l.trim().is_empty());
                seen.failed.push(Failure {
                    id:   kind,
                    line: match last {
                        Some(last) => {
                            format!("the removal `{}` failed: {}", removal.id, last.trim())
                        },
                        None => format!("the removal `{}` failed", removal.id),
                    },
                });
            },
            Outcome::Passed => seen.passed.push(kind),
            _ => {},
        }
    }
    for step in &rec.steps {
        match step.outcome {
            Outcome::Failed | Outcome::Reported | Outcome::Stopped => {
                seen.failed.push(Failure {
                    id:   step_kind(&step.id),
                    line: step_line(step),
                });
            },
            Outcome::Passed => seen.passed.push(step_kind(&step.id)),
            _ => {},
        }
    }
    seen
}

/// The handing on of the process of the steps, once the last step of its run has ended: each step the
/// record holds failed handed by its kind, and each that passed seen to pass. The lines to say, which
/// the process has no session to print, are for the record's closing lines.
///
/// # Errors
/// A file cannot be read or written, or the record cannot be read.
pub(crate) fn of_steps(cfg: &Config, tree: &Judged) -> Result<Vec<String>> {
    if cfg.start.file.is_none() {
        return Ok(Vec::new());
    }
    let rec = Record::read(&tree.record())?.unwrap_or_default();
    let files = Files::of(tree);
    hand_on(
        &Hand {
            start: &cfg.start,
            root:  &cfg.workspace.path,
            files: &files,
        },
        steps(&rec),
    )
}

/// The id of the kind of a rehearsal's fault of `area`, then `what` where it names one: `rehearsal:`
/// and the area's word, then `:` and `what`.
pub(crate) fn rehearsal_kind(area: &str, what: &str) -> String {
    if what.is_empty() {
        format!("{REHEARSAL}{area}")
    } else {
        format!("{REHEARSAL}{area}:{what}")
    }
}

/// What a rehearsal saw: each fault named a failure of its kind, and each kind of the files that
/// leads with `rehearsal:` and the word of an area the rehearsal checked, and was not named, a pass.
/// An area the rehearsal did not check, a session key unset or the check rows with the clone's run
/// lock held among them, passes no kind.
///
/// # Errors
/// A file cannot be read.
pub(crate) fn of_rehearsal(files: &Files, failed: Vec<Failure>, checked: &[&str]) -> Result<Seen> {
    let passed = files
        .kinds()?
        .into_iter()
        .filter(|id| {
            id.strip_prefix(REHEARSAL).is_some_and(|rest| {
                let area = rest.split(':').next().unwrap_or_default();
                checked.contains(&area)
            }) && !failed.iter().any(|f| f.id == *id)
        })
        .collect();
    Ok(Seen {
        failed,
        passed,
    })
}

#[cfg(test)]
#[path = "filing_tests.rs"]
mod tests;
