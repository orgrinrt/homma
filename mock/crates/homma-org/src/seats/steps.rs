//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A start's rows past the load: the refusals the check makes of them, and the order of a seat's
//! steps.
//!
//! The order is a function of the composed steps alone and reads no file, so it is the same
//! whether a clone stands or not, and the same whenever a prompt comes. It is two parts: the steps
//! that do not wait on the prompt, then those that do; within each the next is the least id, as
//! bytes, among the steps not yet placed whose every `after` is placed.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use super::check::Refusal;
use super::rows::{ClassRow, Rows, StepRow};

/// How a seat needs a repository: it reads it, or it pushes to it, which reads it as well.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Access {
    /// The seat reads the repository.
    Read,
    /// The seat pushes to the repository.
    Push,
}

/// One step of a seat's plan, in the plan's order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlannedStep {
    /// The step row's id.
    pub id:              String,
    /// The program and its arguments; empty for a check row.
    pub run:             Vec<String>,
    /// The steps that must have passed before it.
    pub after:           Vec<String>,
    /// The sources it runs at; none says every start that binds.
    pub when:            Vec<String>,
    /// The repositories it needs cloned before it runs.
    pub repositories:    Vec<String>,
    /// It is marked to wait for the first accepted prompt.
    pub prompt:          bool,
    /// The program that shows whether what it puts in place is there and current; none for a step
    /// that runs at every start that selects it.
    pub check:           Vec<String>,
    /// The repository whose clone it runs from, which is cloned before it runs.
    pub within:          Option<String>,
    /// The seconds each program of it may run, none for a step whose programs have no limit.
    pub limit:           Option<u64>,
    /// What a failure of it does.
    pub miss:            super::rows::StepMiss,
    /// The paths its check reads; none for a step whose check runs at every start.
    pub inputs:          Vec<String>,
    /// It lies in the second part of the plan: it is marked, it clones in a seat whose
    /// classes give a prompt field, or it comes after one that waits.
    pub waits_on_prompt: bool,
    /// The classes of the seat that give it, sorted.
    pub given_by:        Vec<String>,
}

/// Whether `word` is one plain name: not empty, no separator, not `.` or `..`.
fn is_plain_name(word: &str) -> bool {
    !word.is_empty() && word != "." && word != ".." && !word.contains(['/', '\\', '\0'])
}

/// The refusals over the rows of a start alone, whichever seat holds them: a `when` word
/// `[start] sources` does not list, a cycle of `after`, a directory that is no plain name, and
/// two repositories of one directory.
pub(crate) fn rows_refusals(rows: &Rows) -> Vec<Refusal> {
    let mut refused = Vec::new();
    for step in rows.steps.values() {
        for word in &step.when {
            let line = match rows.sources.as_deref() {
                None => {
                    format!(
                        "the start_step `{}` in {} runs at `{word}`, and `[start] sources` is \
                         unset, so no step names a source",
                        step.id, step.file
                    )
                },
                Some(listed) if !listed.contains(word) => {
                    format!(
                        "the start_step `{}` in {} runs at `{word}`, which `[start] sources` \
                         does not list",
                        step.id, step.file
                    )
                },
                Some(_) => continue,
            };
            refused.push(Refusal::new(line));
        }
    }
    for step in rows.steps.values() {
        if step.run.is_empty() && step.check.is_empty() {
            refused.push(Refusal::new(format!(
                "the start_step `{}` in {} has neither a `run` nor a `check`, and a step is a \
                 program or a check",
                step.id, step.file
            )));
        }
        if step.limit.is_some_and(|n| n <= 0) {
            refused.push(Refusal::new(format!(
                "the start_step `{}` in {} has a `limit` that is no whole number above zero",
                step.id, step.file
            )));
        }
    }
    for cycle in cycles(rows) {
        let named: Vec<String> = cycle.iter().map(|s| format!("`{s}`")).collect();
        refused.push(Refusal::new(format!(
            "the steps {} wait on one another by `after`, a cycle",
            named.join(", ")
        )));
    }
    let mut by_directory: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for repo in rows.repositories.values() {
        if !is_plain_name(&repo.directory) {
            refused.push(Refusal::new(format!(
                "the repository `{}` in {} lies in a directory that is no plain name, and a \
                 directory is one name with no separator, `.` or `..`",
                repo.id, repo.file
            )));
            continue;
        }
        by_directory
            .entry(&repo.directory)
            .or_default()
            .push(&repo.id);
    }
    for (_, ids) in by_directory.into_iter().filter(|(_, ids)| ids.len() > 1) {
        let named: Vec<String> = ids.iter().map(|i| format!("`{i}`")).collect();
        refused.push(Refusal::new(format!(
            "the repositories {} would lie in one directory",
            named.join(", ")
        )));
    }
    refused
}

/// The strongly connected parts of the `after` edges that are cycles, each its step ids sorted:
/// a part of two or more steps, or one step after itself.
fn cycles(rows: &Rows) -> Vec<Vec<String>> {
    struct Walk<'r> {
        rows:  &'r Rows,
        index: BTreeMap<&'r str, usize>,
        low:   BTreeMap<&'r str, usize>,
        on:    BTreeSet<&'r str>,
        stack: Vec<&'r str>,
        next:  usize,
        found: Vec<Vec<String>>,
    }

    impl<'r> Walk<'r> {
        fn visit(&mut self, id: &'r str) {
            self.index.insert(id, self.next);
            self.low.insert(id, self.next);
            self.next += 1;
            self.stack.push(id);
            self.on.insert(id);
            let after: Vec<&'r str> = self.rows.steps[id]
                .after
                .iter()
                .filter(|a| self.rows.steps.contains_key(a.as_str()))
                .map(String::as_str)
                .collect();
            for to in after {
                if !self.index.contains_key(to) {
                    self.visit(to);
                    let low = self.low[id].min(self.low[to]);
                    self.low.insert(id, low);
                } else if self.on.contains(to) {
                    let low = self.low[id].min(self.index[to]);
                    self.low.insert(id, low);
                }
            }
            if self.low[id] == self.index[id] {
                let mut part = Vec::new();
                while let Some(top) = self.stack.pop() {
                    self.on.remove(top);
                    part.push(top.to_string());
                    if top == id {
                        break;
                    }
                }
                let alone = part.len() == 1;
                if !alone || self.rows.steps[id].after.iter().any(|a| a == id) {
                    part.sort();
                    self.found.push(part);
                }
            }
        }
    }

    let mut walk = Walk {
        rows,
        index: BTreeMap::new(),
        low: BTreeMap::new(),
        on: BTreeSet::new(),
        stack: Vec::new(),
        next: 0,
        found: Vec::new(),
    };
    for id in rows.steps.keys() {
        if !walk.index.contains_key(id.as_str()) {
            walk.visit(id);
        }
    }
    walk.found.sort();
    walk.found
}

/// What a seat holding `held` is refused for of a start, one line each, `who` naming the seat or
/// the role that forms it: a step marked `every_seat` the seat does not run, a step whose `after`
/// names a step the seat does not run, and a step's repository the seat neither reads nor pushes
/// to.
pub(crate) fn seat_refusals(rows: &Rows, who: &str, held: &[&ClassRow]) -> Vec<Refusal> {
    let run: BTreeSet<&str> = held
        .iter()
        .flat_map(|c| c.steps.iter().map(String::as_str))
        .collect();
    let mut refused = Vec::new();
    // A step marked for every seat is one every seat's plan holds; with none marked, nothing is
    // required.
    for step in rows
        .steps
        .values()
        .filter(|s| s.every_seat && !run.contains(s.id.as_str()))
    {
        refused.push(Refusal::new(format!(
            "{who} does not run the step `{}`, which every seat runs",
            step.id
        )));
    }
    let needed: BTreeSet<&str> = held
        .iter()
        .flat_map(|c| c.reads.iter().chain(&c.pushes).map(String::as_str))
        .collect();
    for id in &run {
        let Some(step) = rows.steps.get(*id) else { continue };
        for after in step.after.iter().filter(|a| !run.contains(a.as_str())) {
            refused.push(Refusal::new(format!(
                "{who} runs the step `{id}`, which waits on `{after}`, and does not run `{after}`"
            )));
        }
        for repo in step
            .clones()
            .iter()
            .filter(|r| !needed.contains(r.as_str()))
        {
            refused.push(Refusal::new(format!(
                "{who} runs the step `{id}`, which needs the repository `{repo}`, and neither \
                 reads nor pushes to it"
            )));
        }
    }
    refused
}

/// The plan of a seat from the steps it is given, each with the classes that give it: the order,
/// or none where a cycle of `after` stops it, which the check has already said.
///
/// `prompt_fields` is whether the seat's classes give a prompt field; a step that clones, one whose
/// `repositories` is not empty, then waits on the prompt, whether or not a clone stands.
pub(crate) fn plan(
    rows: &Rows,
    given: &BTreeMap<String, Vec<String>>,
    prompt_fields: bool,
) -> Vec<PlannedStep> {
    let steps: BTreeMap<&str, &StepRow> = given
        .keys()
        .filter_map(|id| rows.steps.get(id).map(|s| (id.as_str(), s)))
        .collect();
    let mut waits: BTreeSet<&str> = steps
        .iter()
        .filter(|(_, s)| s.prompt || (prompt_fields && !s.clones().is_empty()))
        .map(|(id, _)| *id)
        .collect();
    loop {
        let before = waits.len();
        for (id, step) in &steps {
            if step.after.iter().any(|a| waits.contains(a.as_str())) {
                waits.insert(*id);
            }
        }
        if waits.len() == before {
            break;
        }
    }
    let mut placed: BTreeSet<&str> = BTreeSet::new();
    let mut order: Vec<PlannedStep> = Vec::new();
    for second in [false, true] {
        let mut left: BTreeSet<&str> = steps
            .keys()
            .copied()
            .filter(|id| waits.contains(id) == second)
            .collect();
        while !left.is_empty() {
            let next = left.iter().copied().find(|id| {
                steps[id]
                    .after
                    .iter()
                    .filter(|a| steps.contains_key(a.as_str()))
                    .all(|a| placed.contains(a.as_str()))
            });
            let Some(id) = next else { return Vec::new() };
            left.remove(id);
            placed.insert(id);
            let step = steps[id];
            order.push(PlannedStep {
                id:              step.id.clone(),
                run:             step.run.clone(),
                after:           step.after.clone(),
                when:            step.when.clone(),
                repositories:    step.repositories.clone(),
                prompt:          step.prompt,
                check:           step.check.clone(),
                within:          step.within.clone(),
                // The check has refused a limit that is no whole number above zero.
                limit:           step.limit.and_then(|n| u64::try_from(n).ok()),
                miss:            step.miss,
                inputs:          step.inputs.clone(),
                waits_on_prompt: second,
                given_by:        given[id].clone(),
            });
        }
    }
    order
}
