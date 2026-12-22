//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! `homma agent nudge <event>`: the rows under `[agent.nudges]` run on one
//! host event, against the payload the host hands a hook on stdin.
//!
//! It prints nothing where nothing applies, the host's stop in the event's
//! shape where a row stops the call, and added context where a reminder is
//! due, or on a turn's end a message to the person. It never fails the call:
//! what it cannot read or keep is a line of the log.

mod brief;
pub(crate) mod guards;
mod marker;
mod program;
pub(crate) mod record;
mod replay;
mod wrapper;

use std::io::Read as _;
use std::path::Path;

use homma_api::{Nudge, Nudges, StopShape, Strength, ends_turn};
pub(crate) use wrapper::{NUDGES_PREFIX, install_wrappers};

use self::guards::Settings;
use self::marker::{Marked, SHELL_TOOL, kept_out, marked, same};
use self::program::{Ran, run_program};
use self::record::{Answered, Entry, Record, Stopped, Store};
use self::replay::replay;

/// The environment variable an evidence program reads the answer's reason in.
pub(crate) const REASON_VAR: &str = "HOMMA_NUDGE_REASON";

/// What the verb runs against: the workspace its programs are under, where it
pub(crate) struct Ctx<'a> {
    pub root:     &'a Path,
    pub store:    Store,
    pub now:      u64,
    /// The brief of a text, or none where nothing bears on it.
    pub brief:    &'a dyn Fn(&str) -> Option<String>,
    /// The host's settings, whose hooks a swapped call meets.
    pub settings: &'a Settings,
}

/// The call as the payload gives it.
#[derive(Clone)]
struct Call {
    session: String,
    /// The agent working within the session, empty for the one it started with.
    agent:   String,
    tool:    String,
    text:    String,
    payload: serde_json::Value,
}

impl Call {
    fn read(payload: &str) -> Option<Call> {
        let payload: serde_json::Value = serde_json::from_str(payload).ok()?;
        let field = |k: &str| {
            payload
                .get(k)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        };
        let text = match payload.get("tool_input") {
            None => field("prompt"),
            Some(i) => text_of(i),
        };
        Some(Call {
            session: field("session_id"),
            agent: field("agent_id"),
            tool: field("tool_name"),
            text,
            payload,
        })
    }

    /// The same call with `input` in place of its own.
    fn with_input(&self, input: &serde_json::Value) -> Call {
        let mut payload = self.payload.clone();
        payload["tool_input"] = input.clone();
        Call {
            text: text_of(input),
            payload,
            ..self.clone()
        }
    }

    fn input(&self) -> Option<&serde_json::Value> {
        self.payload.get("tool_input")
    }
}

/// The text of a call's input: its `command` where it carries one, else the
/// input written as JSON.
fn text_of(input: &serde_json::Value) -> String {
    match input.get("command").and_then(|c| c.as_str()) {
        Some(c) => c.to_string(),
        None => input.to_string(),
    }
}

fn within(at: u64, now: u64, row: &Nudge) -> bool {
    now.saturating_sub(at) < row.ttl().seconds()
}

/// The verb's decision on one payload, as the text to print, or nothing.
pub(crate) fn answer(ctx: &Ctx<'_>, nudges: &Nudges, event: &str, payload: &str) -> Option<String> {
    let rows: Vec<&Nudge> = nudges.of_event(event).collect();
    if rows.is_empty() {
        return None;
    }
    let Some(call) = Call::read(payload) else {
        log(
            ctx,
            "",
            "",
            "payload-unreadable",
            "",
            "the payload is not JSON",
        );
        return None;
    };
    let (mut record, broken) = ctx.store.load(&call.session, &call.agent);
    if let Some(why) = broken {
        log(ctx, &call.session, "", "record-unreadable", "", &why);
    }
    let before = record.clone();
    let said = decide(ctx, &rows, event, &call, &mut record);
    if record != before {
        if let Err(why) = ctx.store.keep(&call.session, &call.agent, &record) {
            log(ctx, &call.session, "", "record-not-kept", "", &why);
        }
    }
    said
}

fn decide(
    ctx: &Ctx<'_>,
    rows: &[&Nudge],
    event: &str,
    call: &Call,
    record: &mut Record,
) -> Option<String> {
    // the call that is the answer is taken first, so the stopped call it may be passes below
    let mut bare = call.text.clone();
    // the stopped input a marker call of its tool runs in its place
    let mut swap: Option<(&str, serde_json::Value)> = None;
    for row in rows.iter().filter(|r| r.strength() == Strength::Once) {
        let Some(marked) = marked(row, &call.tool, &call.text, call.input()) else {
            continue;
        };
        let (restated, reason) = match marked {
            Marked::Restated {
                call,
                reason,
            } => (Some(call), reason),
            Marked::Alone {
                reason,
            } => (None, reason),
        };
        bare = restated.unwrap_or_default().to_string();
        let state = record.rows.entry(row.name().to_string()).or_default();
        let mut answered_why = reason.to_string();
        let Some(stopped) = state
            .stopped
            .clone()
            .filter(|s| within(s.at, ctx.now, row) && restated.is_none_or(|c| same(c, &s.text)))
        else {
            continue;
        };
        {
            if let Some(evidence) = row.evidence() {
                let (refused, found) = match run_program(
                    ctx.root,
                    evidence,
                    &stopped.payload.to_string(),
                    Some(reason),
                ) {
                    Ran::Yes(found) => (None, found),
                    Ran::No(said) | Ran::Failed(said) => (Some(said), String::new()),
                };
                // what the evidence found is kept with the answer, after the agent's reason
                answered_why = joined(reason, &found);
                if let Some(why) = refused {
                    log(
                        ctx,
                        &call.session,
                        row.name(),
                        "evidence-refused",
                        &stopped.text,
                        &why,
                    );
                    let mut said = format!("{}\nThe answer was not taken.", row.says());
                    if !why.is_empty() {
                        said.push_str(&format!(" {why}"));
                    }
                    return Some(stop(row, event, &said));
                }
            }
            log(
                ctx,
                &call.session,
                row.name(),
                "answered",
                &stopped.text,
                &answered_why,
            );
            state.stopped = None;
            state.answered = Some(Answered {
                at:   ctx.now,
                text: stopped.text.clone(),
            });
        }
        if restated.is_some() {
            continue;
        }
        if stopped.tool == call.tool {
            // the stopped call is made in the marker's place, and meets the rows below as itself
            swap = stopped
                .payload
                .get("tool_input")
                .map(|i| (row.name(), i.clone()));
            bare = stopped.text;
            break;
        }
        if call.tool != SHELL_TOOL {
            return Some(stop(
                row,
                event,
                &format!(
                    "The answer was taken. The stopped call is a `{}` call, so it is not made in \
                     the place of this one: make it again, and it passes.",
                    stopped.tool
                ),
            ));
        }
    }
    let swapped;
    let call = match &swap {
        Some((_, input)) => {
            swapped = call.with_input(input);
            &swapped
        },
        None => call,
    };

    let mut informs: Vec<(&Nudge, String)> = Vec::new();
    for row in rows {
        if !row.takes_tool(&call.tool) || !row.takes_text(&bare) {
            continue;
        }
        let state = record.rows.entry(row.name().to_string()).or_default();
        match row.strength() {
            Strength::Inform => {
                let work = bare.trim();
                if row.brief() && work.is_empty() {
                    continue;
                }
                if state.said.is_some_and(|at| within(at, ctx.now, row)) {
                    continue;
                }
                let Some(out) = applies(ctx, row, call) else {
                    continue;
                };
                if !row.brief() {
                    informs.push((row, joined(row.says(), &out)));
                    continue;
                }
                // nothing bearing on the work says nothing and is not said, so a later prompt
                // something bears on is still briefed
                if let Some(b) = (ctx.brief)(work) {
                    informs.push((row, format!("{}\n{b}", joined(row.says(), &out))));
                }
            },
            Strength::Once => {
                if state
                    .answered
                    .as_ref()
                    .is_some_and(|a| same(&a.text, &bare) && within(a.at, ctx.now, row))
                {
                    continue;
                }
                let again = state.stopped.as_ref().is_some_and(|s| {
                    same(&s.text, &bare) && s.tool == call.tool && within(s.at, ctx.now, row)
                });
                if row.answer().is_none() && again {
                    log(
                        ctx,
                        &call.session,
                        row.name(),
                        "answered",
                        &bare,
                        "made again",
                    );
                    state.stopped = None;
                    state.answered = Some(Answered {
                        at:   ctx.now,
                        text: bare.clone(),
                    });
                    continue;
                }
                let Some(out) = applies(ctx, row, call) else {
                    continue;
                };
                let state = record.rows.entry(row.name().to_string()).or_default();
                state.stopped = Some(Stopped {
                    at:      ctx.now,
                    tool:    call.tool.clone(),
                    text:    bare.clone(),
                    payload: call.payload.clone(),
                });
                log(ctx, &call.session, row.name(), "stopped", &bare, "");
                return Some(stop(row, event, &stop_text(row, &out, &call.tool)));
            },
            Strength::Refuse => {
                if let Some(out) = applies(ctx, row, call) {
                    log(ctx, &call.session, row.name(), "refused", &bare, "");
                    return Some(stop(row, event, &joined(row.says(), &out)));
                }
            },
        }
    }
    let mut text = Vec::new();
    for (row, said) in informs {
        let state = record.rows.entry(row.name().to_string()).or_default();
        state.said = Some(ctx.now);
        text.push(said);
    }
    if let Some((row, input)) = swap {
        return Some(replay(ctx, event, row, call, input, text));
    }
    if text.is_empty() {
        return None;
    }
    Some(context(event, &text.join("\n")))
}

/// Whether the row's predicate says it applies, with what it printed. A row
/// with none applies.
fn applies(ctx: &Ctx<'_>, row: &Nudge, call: &Call) -> Option<String> {
    let Some(when) = row.when() else {
        return Some(String::new());
    };
    match run_program(ctx.root, when, &call.payload.to_string(), None) {
        Ran::Yes(out) => Some(out),
        Ran::No(_) => None,
        Ran::Failed(why) => {
            log(
                ctx,
                &call.session,
                row.name(),
                "predicate-failed",
                &call.text,
                &why,
            );
            None
        },
    }
}

fn joined(says: &str, out: &str) -> String {
    if out.is_empty() { says.to_string() } else { format!("{says}\n{out}") }
}

fn stop_text(row: &Nudge, out: &str, tool: &str) -> String {
    let mut said = joined(row.says(), out);
    match row.answer() {
        None if row.stop_shape() == Some(StopShape::Block) => {
            said.push_str("\nTo end the turn all the same, end it again.");
        },
        None => said.push_str("\nTo go on, make the same call again."),
        Some(marker) if tool == SHELL_TOOL => {
            said.push_str(&format!(
                "\nTo go on, run `: {marker} <why>`, which makes the stopped command in its \
                 place, or run the same command with `# {marker} <why>` after it. The reason is \
                 one line in both, and in the first it holds none of {}, any of which makes the \
                 call another command that answers nothing.",
                kept_out()
            ));
        },
        Some(marker) => {
            said.push_str(&format!(
                "\nTo go on, make a `{tool}` call with `: {marker} <why>` as one of its texts, \
                 on one line, which makes the stopped call in its place."
            ));
        },
    }
    said
}

/// The row's stop on `event`, in the shape the host reads there.
fn stop(row: &Nudge, event: &str, reason: &str) -> String {
    match row.stop_shape() {
        Some(StopShape::Block) => {
            serde_json::json!({
                "decision": "block",
                "reason": reason,
            })
        },
        Some(StopShape::Deny) | None => {
            serde_json::json!({
                "hookSpecificOutput": {
                    "hookEventName": event,
                    "permissionDecision": "deny",
                    "permissionDecisionReason": reason,
                }
            })
        },
    }
    .to_string()
}

/// What the verb says on `event` without stopping: added context, or on a
/// turn's end, where the host keeps the turn going for added context, a
/// message to the person.
fn context(event: &str, text: &str) -> String {
    if ends_turn(event) {
        return serde_json::json!({ "systemMessage": text }).to_string();
    }
    serde_json::json!({
        "hookSpecificOutput": {
            "hookEventName": event,
            "additionalContext": text,
        }
    })
    .to_string()
}

fn log(ctx: &Ctx<'_>, session: &str, row: &str, what: &str, call: &str, reason: &str) {
    ctx.store.log(&Entry {
        at: ctx.now,
        session,
        row,
        what,
        call,
        reason,
    });
}

/// The verb: the payload from stdin, the rows from the loaded manifest, the
/// decision on stdout. A manifest that does not load is said as added context,
/// since every row it would have run is missing and only a person can fix it.
pub(crate) fn run(cfg: Result<homma_core::Config, String>, event: &str) {
    let mut payload = String::new();
    if std::io::stdin().read_to_string(&mut payload).is_err() {
        return;
    }
    let cfg = match cfg {
        Ok(c) => c,
        Err(why) => {
            println!(
                "{}",
                context(
                    event,
                    &format!("The nudges were not read, so none of them ran: {why}")
                )
            );
            return;
        },
    };
    let root = cfg.workspace.path.clone();
    let store = match Store::of_workspace(&root) {
        Ok(s) => s,
        Err(why) => {
            println!(
                "{}",
                context(
                    event,
                    &format!("The nudges keep no record here, so none of them ran: {why}")
                )
            );
            return;
        },
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let brief = |work: &str| {
        use crate::cmd::what::brief as made;
        brief::said_of(made::of_workspace(&root, Some(&cfg), work, made::LIMIT, &[]))
    };
    let settings = Settings::of_host(&root, cfg.start.project_variable());
    let ctx = Ctx {
        root: &root,
        store,
        now,
        brief: &brief,
        settings: &settings,
    };
    if let Some(out) = answer(&ctx, &cfg.agent.nudges, event, &payload) {
        println!("{out}");
    }
}

#[cfg(test)]
mod tests;
