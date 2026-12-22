//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start held`: whether the session's calls are held until its start has passed, answered
//! from the start record, the digest of the binding record, whether the tree's three locks are
//! free, each tried once and let go at once, and the tree the clone's run lock's file names, and
//! nothing else. Silent with exit 0 where they pass, one line and exit 2 where they are held, the
//! line saying which and ending on exactly one repair, a command with every argument filled, or on
//! the words that no repair passes.

use std::path::Path;

use anyhow::Result;
use homma_core::Config;

use super::hand::same;
use super::locks::{Holder, Locks, Probe};
use super::pass;
use super::record::{self, Judged, Loaded, Outcome as Step, Record, State};
use crate::cmd::Outcome;

/// Whether the steps a record owes have a process, as the tree's locks and two reads of the record
/// around them answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Steps {
    /// A process runs them, waits to, or a start's own part runs.
    Live,
    /// Steps are owed, the tree's three locks were free and the record did not change while they
    /// were tried: no process will run them.
    Ended,
    /// They wait on the steps of another tree of the clone, named with the step it runs where its
    /// record names one.
    Behind(String),
}

/// What the tree's locks and its record answer at one moment, read in the order a run is handed
/// along: the record, the start lock, the queue lock, the run lock, the record again.
pub(crate) struct Read {
    /// The start lock was held: a start's own part runs, or a prompt binds or releases steps.
    pub(crate) own_part: bool,
    /// The record as read the second time.
    pub(crate) loaded:   Loaded,
    /// Whether the steps it owes have a process.
    pub(crate) steps:    Steps,
    /// A process of the tree's steps is there, running or waiting, which may still have the
    /// repositories no step names to clone and the closing lines to write once no step is owed.
    pub(crate) busy:     bool,
}

/// The record and the locks of `tree` read once. A start or a prompt hands its steps on along the
/// start lock, the queue lock and the run lock, each held until the next is, so locks tried in that
/// order meet a live run at one of them; a record that changed while they were tried was written by
/// a live process.
///
/// # Errors
/// The record cannot be read, or a lock file is there and cannot be locked.
pub(crate) fn read(tree: &Judged) -> Result<Read> {
    let path = tree.record();
    let locks = Locks::of(tree);
    let first = Record::load(&path)?;
    let probe: Probe = locks.probe()?;
    let loaded = Record::load(&path)?;
    let steps = match (&first, &loaded) {
        (Loaded::Record(a), Loaded::Record(b)) if b.unfinished() => {
            if probe.all_free() && a == b {
                Steps::Ended
            } else if !probe.start && b.running_step().is_none() && b.running_removal().is_none() {
                behind(tree, &locks).map_or(Steps::Live, Steps::Behind)
            } else {
                Steps::Live
            }
        },
        _ => Steps::Live,
    };
    Ok(Read {
        own_part: probe.start,
        loaded,
        steps,
        busy: probe.queue || probe.run,
    })
}

/// The tree and the step another tree's process of the steps runs, where the clone's run lock's
/// file names a tree that is not `tree` and the lock is held.
fn behind(tree: &Judged, locks: &Locks) -> Option<String> {
    if !locks.clone_run_held().ok()? {
        return None;
    }
    let holder = Holder::read(&locks.clone_run_path())?;
    if same(&holder.tree, tree.git_dir()) {
        return None;
    }
    let step = Record::read(&record::record_in(&holder.tree))
        .ok()
        .flatten()
        .and_then(|r| r.running_step().map(|s| format!(", at `{}`", s.id)))
        .unwrap_or_default();
    Some(format!("{}{step}", holder.tree.display()))
}

/// The seconds since the RFC 3339 time `began`, none where it does not read.
fn seconds_since(began: Option<&str>) -> Option<i64> {
    let began: jiff::Timestamp = began?.parse().ok()?;
    Some(jiff::Timestamp::now().duration_since(began).as_secs())
}

/// The two commands a line of `held` can name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Act {
    /// A start, which runs part 3 and the steps again.
    Start,
    /// A wait, which waits for the steps that have a process.
    Wait,
}

impl Act {
    /// The command's words, with no argument.
    const fn words(self) -> &'static str {
        match self {
            Act::Start => "homma start",
            Act::Wait => "homma start wait",
        }
    }
}

/// The workspace directory as it lies in the judged tree, which every repair a line names carries
/// as its `--dir`, written only where each of its characters is an ASCII letter, a digit, or one of
/// `/`, `.`, `_`, `-` and `+`, so the command needs no quoting and no character of it can be taken
/// for another word.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Root(Option<String>);

/// Whether `text` is a root that is written into a command.
fn writable(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '_' | '-' | '+'))
}

impl Root {
    /// The root of the repairs for `tree`, none where the directory is not known or cannot be
    /// written into a command.
    pub(crate) fn of(tree: &Judged) -> Root {
        Root(
            tree.workspace()
                .and_then(Path::to_str)
                .filter(|t| writable(t))
                .map(str::to_string),
        )
    }

    /// The repair of `act` with every argument filled, none where the root is not written.
    pub(crate) fn command(&self, act: Act) -> Option<String> {
        self.0
            .as_ref()
            .map(|root| format!("{} --dir {root}", act.words()))
    }

    /// The end of a line that names the repair of `act` after `then`; where there is no root, the
    /// act is named for a person to run in the tree, and no repair passes.
    fn repair(&self, then: &str, act: Act) -> End {
        match self.command(act) {
            Some(command) => {
                End {
                    text:   format!("{then} `{command}`"),
                    repair: Some(command),
                }
            },
            None => {
                End::none(format!(
                    "{then} `{}` in this tree; no repair passes",
                    act.words()
                ))
            },
        }
    }

    /// The end of a line that names the act of `act` after `then` and says no repair passes: the
    /// act is one a person makes, and a call of the session's own would loop.
    fn act(&self, then: &str, act: Act) -> End {
        match self.command(act) {
            Some(command) => End::none(format!("{then} `{command}`; no repair passes")),
            None => {
                End::none(format!(
                    "{then} `{}` in this tree; no repair passes",
                    act.words()
                ))
            },
        }
    }
}

/// How a line ends: its words, and the repair they name where one passes.
pub(crate) struct End {
    /// The words the line ends on.
    text:   String,
    /// The one repair they name, which is the call that passes, none where no repair passes.
    repair: Option<String>,
}

impl End {
    /// An end that names no repair that passes.
    fn none(text: impl Into<String>) -> End {
        End {
            text:   text.into(),
            repair: None,
        }
    }
}

/// A line of `held` and the one repair it names, made together in one place: the repair the line
/// ends on is the call that passes, so no list of passes kept apart can refuse the repair it names.
pub(crate) struct Said {
    /// The line.
    pub(crate) line:   String,
    /// The repair it names, none where no repair passes.
    pub(crate) repair: Option<String>,
}

/// A line that holds the calls: `what` holds them, and `end` is what repairs it or says none does.
fn held_line(what: &str, end: &End) -> Said {
    Said {
        line:   format!("the calls are held: {what}; {}", end.text),
        repair: end.repair.clone(),
    }
}

/// What a record that holds the calls says, one line, or none where they pass. `steps` says
/// whether the steps it owes have a process, and `root` is what a repair is written over.
pub(crate) fn line(record: Option<&Record>, steps: &Steps, root: &Root) -> Option<Said> {
    let Some(record) = record else {
        return Some(held_line("no start ran", &root.repair("run", Act::Start)));
    };
    match record.state() {
        State::Passed => None,
        State::Refused(place) => {
            let at = match place {
                record::Refused::Config => "config",
                record::Refused::Payload => "payload",
                record::Refused::Bind => "bind",
                record::Refused::Surface => {
                    return Some(surface_line(&record.causes, root));
                },
            };
            Some(held_line(
                &format!("the start was refused at the {at}"),
                &root.repair("fix what it says and run", Act::Start),
            ))
        },
        State::Stopped(stopped) => {
            Some(held_line(
                &format!(
                    "the start stopped{}: {}",
                    stopped
                        .step
                        .as_ref()
                        .map_or(String::new(), |s| format!(" at `{s}`")),
                    stopped.line
                ),
                &root.repair("fix what it says and run", Act::Start),
            ))
        },
        State::RemovalFailed(id) => {
            Some(held_line(
                &format!("the removal `{id}` failed"),
                &root.repair("fix what it says and run", Act::Start),
            ))
        },
        State::Failed(id, outcome) => {
            let what = if outcome == Step::NotRun { "was not run" } else { "failed" };
            Some(held_line(
                &format!("the step `{id}` {what}"),
                &root.repair("fix what it says and run", Act::Start),
            ))
        },
        State::Running => Some(running_line(record, steps, root)),
        State::Waits => {
            Some(held_line(
                "steps wait on a prompt",
                &End::none("send one with `homma start prompt --text`; no repair passes"),
            ))
        },
    }
}

/// The line of a record that owes steps: the process ended before them, naming the removal or the
/// step it was at; a removal or a step that runs, with its seconds so far; steps that wait on another
/// tree's; or steps that run.
fn running_line(record: &Record, steps: &Steps, root: &Root) -> Said {
    let at = record
        .owed_removal()
        .map(|r| r.id.as_str())
        .or_else(|| record.owed_at().map(|s| s.id.as_str()))
        .map_or_else(String::new, |id| format!(" at `{id}`"));
    match steps {
        Steps::Ended => {
            held_line(
                &format!("the process of the steps ended before them{at}"),
                &root.repair("run", Act::Start),
            )
        },
        Steps::Behind(tree) => {
            held_line(
                &format!("the steps of this tree wait on the steps of the tree {tree}"),
                &root.repair("wait for them with", Act::Wait),
            )
        },
        Steps::Live => {
            if let Some(removal) = record.running_removal() {
                let so_far = seconds_since(removal.began.as_deref())
                    .map_or_else(String::new, |s| format!(", {s} s so far"));
                return held_line(
                    &format!("the removal `{}` runs{so_far}", removal.id),
                    &root.repair("wait for it with", Act::Wait),
                );
            }
            match record.running_step() {
                Some(step) => {
                    let so_far = seconds_since(step.began.as_deref())
                        .map_or_else(String::new, |s| format!(", {s} s so far"));
                    held_line(
                        &format!("the step `{}` runs{so_far}", step.id),
                        &root.repair("wait for it with", Act::Wait),
                    )
                },
                None => steps_run(root),
            }
        },
    }
}

/// The line of a start refused at the surface: its first cause in the order of part 3, which names
/// the row, the path or the template, and the start that runs part 3 again once it is mended.
fn surface_line(causes: &[String], root: &Root) -> Said {
    let first = causes
        .first()
        .map_or("the surface was refused", String::as_str);
    held_line(
        &format!("the start was refused at the surface: {first}"),
        &root.repair("once that is mended, run", Act::Start),
    )
}

/// The line saying the clone was bound again from another tree since the start of `record`, where
/// the binding record's bytes are no longer the ones the record names the digest of. A repair passed
/// of itself would have two trees of one clone bind it back to each other with no end, so the line
/// names the act that binds it back and says that no repair passes.
fn bound_again(record: &Record, workspace: &Path, root: &Root) -> Option<Said> {
    // A binding record that is there and cannot be read holds the calls, whatever the reason.
    let now = match record::binding_digest(workspace) {
        Ok(now) => now,
        Err(why) => {
            return Some(held_line(
                &format!("the binding record does not read ({why:#})"),
                &root.act("the act that binds the clone again is", Act::Start),
            ));
        },
    };
    if now == record.binding {
        return None;
    }
    // A start record that names no binding is told from a clone bound again from another tree: it
    // is the record of a session with no binding, or one written before records named the binding,
    // and the clone has a binding record now that it does not name.
    Some(if record.binding.is_none() {
        held_line(
            "the clone has a binding record this tree's start record does not name",
            &root.act("the act that binds it here is", Act::Start),
        )
    } else {
        held_line(
            "the clone was bound again from another tree since this tree's start",
            &root.act("the act that binds it back here is", Act::Start),
        )
    })
}

/// The line of a record that does not read, which holds the calls as a missing one does.
pub(crate) fn unreadable(why: &str, root: &Root) -> Said {
    held_line(
        &format!("the start record does not read ({why})"),
        &root.repair("run", Act::Start),
    )
}

/// The line of steps that have a process and no step running.
fn steps_run(root: &Root) -> Said {
    held_line(
        "the steps of the start run",
        &root.repair("wait for them with", Act::Wait),
    )
}

/// The line of a start's own part that runs in the tree, or a prompt that binds or releases steps.
pub(crate) fn own_part(root: &Root) -> Said {
    held_line(
        "a start's own part runs in this tree",
        &root.repair("wait for it with", Act::Wait),
    )
}

/// The line of a tree git cannot say, which holds the calls with the cause and names no repair, since
/// none names a tree. The host sets the variable, so a start mends nothing of a directory it names
/// that is none; the line names what is waited for instead.
pub(crate) fn unjudged(why: &anyhow::Error) -> Said {
    if let Some(none) = why.downcast_ref::<record::NoProjectDirectory>() {
        let end =
            End::none("they are held until the host names a directory there is; no repair passes");
        held_line(&none.to_string(), &end)
    } else {
        held_line(&super::one_line(why), &End::none("no repair passes"))
    }
}

/// What `held`, `wait`, `show` and `rehearse` read of the record, the three locks and the binding
/// digest of the judged `tree`: the line that holds the calls and the repair it names, or none where
/// the start passed. Nothing of the call's input is read here.
///
/// # Errors
/// The record cannot be read, or a lock file is there and cannot be locked.
pub(crate) fn answer(cfg: &Config, tree: &Judged) -> Result<Option<Said>> {
    let root = Root::of(tree);
    let read = read(tree)?;
    Ok(if read.own_part {
        Some(own_part(&root))
    } else {
        match &read.loaded {
            Loaded::Missing => line(None, &read.steps, &root),
            Loaded::Unreadable(why) => Some(unreadable(why, &root)),
            Loaded::Record(record) => {
                line(Some(record.as_ref()), &read.steps, &root)
                    .or_else(|| read.busy.then(|| steps_run(&root)))
                    .or_else(|| bound_again(record, &cfg.workspace.path, &root))
            },
        }
    })
}

/// `homma start held`.
///
/// # Errors
/// The record cannot be read.
pub fn held(cfg: &Config, dir: Option<&Path>) -> Result<Outcome> {
    // A tree that is not the clone's has no start to wait for and no repair to name: nothing is held.
    // Where git cannot say which tree this is, no start can have passed in it, so the calls are held
    // with the cause, and no repair passes since none names a tree.
    let tree = match record::judged(cfg, dir) {
        Ok(Some(tree)) => tree,
        Ok(None) => return Ok(Outcome::Ok),
        Err(why) => {
            println!("{}", unjudged(&why).line);
            return Ok(Outcome::Exit(2));
        },
    };
    let said = answer(cfg, &tree)?;
    // A passed start passes every call and reads no input: the input is read only where the answer
    // holds the calls, and only for a state whose line names a repair that passes.
    let Some(said) = said else {
        return Ok(Outcome::Ok);
    };
    let mut line = said.line;
    if let Some(repair) = &said.repair {
        match pass::read(&cfg.start) {
            pass::Read::Call(call) if pass::is_the_repair(&cfg.start, &call, repair) => {
                return Ok(Outcome::Ok);
            },
            pass::Read::Cut => {
                line.push_str(&format!(
                    "; the call was not read whole within {} s, so no repair could pass",
                    cfg.start.call_seconds()
                ));
            },
            pass::Read::Call(_) | pass::Read::Nothing => {},
        }
    }
    println!("{line}");
    Ok(Outcome::Exit(2))
}
