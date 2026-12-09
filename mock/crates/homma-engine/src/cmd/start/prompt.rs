//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start prompt`: the host's prompt event, or with `--text` a prompt handed in by hand. It
//! does its work for every prompt until one is accepted: a prompt is accepted where it binds the
//! session or finds it bound and carries every field the bound seat asks for, and a refused one
//! leaves the next to be read the same way. A session with no binding whose first prompt names no
//! role has that prompt let through, and no prompt of the start is read for a role after it.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;

use anyhow::Result;
use homma_api::Workspace;
use homma_core::Config;

use super::record::{self, Record, Refused};
use super::role::{self, Named};
use super::{checked_surface, field, spawn, steps};
use crate::cmd::seat::Composing;
use crate::cmd::{Outcome, seat};

/// The exit of a refused prompt, the code the host this was written against documents for it.
const REFUSED: u8 = 2;

/// The text of the prompt: the input as it is with `--text`, else the payload's field of it. A
/// line is what refuses the verb.
fn text(cfg: &Config, as_text: bool) -> Result<String, String> {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() {
        return Err("the input does not read, so the prompt is not found".to_string());
    }
    if as_text {
        return Ok(input);
    }
    let Some(name) = &cfg.start.prompt_field else {
        return Err(
            "`[start] prompt_field` is unset, so the payload's prompt is not found".to_string(),
        );
    };
    let refused = || format!("the payload is not a JSON object holding the text field `{name}`");
    let Ok(serde_json::Value::Object(object)) = serde_json::from_str(&input) else {
        return Err(refused());
    };
    match object.get(name) {
        Some(serde_json::Value::String(text)) => Ok(text.clone()),
        _ => Err(refused()),
    }
}

/// The fields a prompt is read for: the role's where the table names it, and `wanted`.
fn names<'a>(cfg: &'a Config, wanted: &'a [String]) -> Vec<&'a str> {
    wanted
        .iter()
        .map(String::as_str)
        .chain(cfg.start.role_field.as_deref())
        .collect()
}

/// The prompt refused with `line`, nothing of the record changed.
fn refused(line: &str) -> Outcome {
    println!("{line}");
    Outcome::Exit(REFUSED)
}

/// The fields of `text` for `names`, or the refusal of two lines of one name.
fn read(text: &str, names: &[&str]) -> Result<BTreeMap<String, String>, Outcome> {
    field::read(text, names).map_err(|name| {
        refused(&format!(
            "the prompt is refused: the field `{name}` is on two lines"
        ))
    })
}

/// The prompt refused for lacking a field, or none lacking.
fn complete(found: &BTreeMap<String, String>, wanted: &[String]) -> Option<Outcome> {
    let missing = field::missing(found, wanted);
    (!missing.is_empty()).then(|| refused(&field::lacking(&missing)))
}

/// The line saying a prompt's role is not taken where the key or the variable names another.
fn not_taken(prompt: &str, bound: &str) -> String {
    format!(
        "the prompt names the role `{prompt}` and the session is bound as `{bound}`, so the \
         prompt's role is not taken"
    )
}

/// `homma start prompt [--text]`.
///
/// # Errors
/// A file of the start, of the rows or of the clone cannot be read or written.
pub fn prompt(
    cfg: &Config,
    manifest: &Path,
    ws: &Workspace,
    as_text: bool,
    option: Option<&str>,
) -> Result<Outcome> {
    let path = record::path(&cfg.workspace.path)?;
    let rec = Record::read(&path)?.unwrap_or_default();
    // After a prompt that was accepted or let an unbound session through, the record alone says so.
    if rec.accepted || rec.let_through {
        return Ok(Outcome::Ok);
    }
    let text = match text(cfg, as_text) {
        Ok(text) => text,
        Err(line) => {
            println!("{line}");
            return Ok(Outcome::Exit(1));
        },
    };
    match seat::bound_record(&cfg.workspace.path)? {
        Some(bound) => {
            let wanted = bound.composed.prompt_fields.clone();
            let owes_clone = !bound.composed.reads.is_empty();
            bound_session(
                cfg,
                manifest,
                &path,
                &text,
                bound.role.as_str(),
                &wanted,
                owes_clone,
            )
        },
        None => unbound_session(cfg, manifest, ws, &path, &text, option),
    }
}

/// A prompt for a session that is bound: its fields checked, and where it carries them accepted,
/// which starts the steps that waited on it.
fn bound_session(
    cfg: &Config,
    manifest: &Path,
    path: &Path,
    text: &str,
    bound: &str,
    wanted: &[String],
    owes_clone: bool,
) -> Result<Outcome> {
    let found = match read(text, &names(cfg, wanted)) {
        Ok(found) => found,
        Err(refused) => return Ok(refused),
    };
    if let Some(refused) = complete(&found, wanted) {
        return Ok(refused);
    }
    let named = cfg.start.role_field.as_ref().and_then(|f| found.get(f));
    if let Some(named) = named.filter(|n| *n != bound) {
        println!("{}", not_taken(named, bound));
    }
    // Where the process of the steps still runs the first part it takes the second up itself.
    let (ids, spawns) = Record::update(path, |rec| {
        rec.accepted = true;
        rec.fields = found;
        let started = !rec.running;
        let ids = if rec.running { Vec::new() } else { rec.release() };
        // The seat's repositories no step names are had once the second part has run, which
        // the process of the steps does, so it is started where nothing else was.
        let spawns = started && (!ids.is_empty() || owes_clone);
        rec.running |= spawns;
        (ids, spawns)
    })?;
    if spawns {
        spawn(manifest, &ids)?;
        println!("the steps of the start run: wait for them with `homma start wait`");
    }
    Ok(Outcome::Ok)
}

/// A prompt for a session with no binding: the role found, its seat composed and its fields
/// checked first, and only where every field is there the session bound and the key written.
fn unbound_session(
    cfg: &Config,
    manifest: &Path,
    ws: &Workspace,
    path: &Path,
    text: &str,
    option: Option<&str>,
) -> Result<Outcome> {
    let refuse_bind = || -> Result<Outcome> {
        Record::update(path, |rec| rec.refused = Some(Refused::Bind))?;
        Ok(Outcome::Exit(REFUSED))
    };
    let role_field: Vec<&str> = cfg.start.role_field.as_deref().into_iter().collect();
    let prompt_role = match read(text, &role_field) {
        Ok(found) => {
            cfg.start
                .role_field
                .as_ref()
                .and_then(|f| found.get(f).cloned())
        },
        Err(refused) => return Ok(refused),
    };
    // The option, the variable and the key come first, and the prompt only where they name none.
    let (role, from_prompt) = match (role::named(cfg, option), prompt_role.clone()) {
        (Named::Unreadable, _) => {
            // The bind says why it refuses.
            seat::bind(cfg, manifest, ws, option)?;
            return refuse_bind();
        },
        (Named::Role(role), _) => (role, false),
        (Named::None, Some(role)) => (role, true),
        (Named::None, None) => {
            Record::update(path, |rec| rec.let_through = true)?;
            return Ok(Outcome::Ok);
        },
    };
    let composed = match seat::composing(cfg, manifest, ws, &role)? {
        Ok(composed) => composed,
        Err(Composing::NoRole(lines)) => {
            for line in &lines {
                println!("{line}");
            }
            // A role the prompt names that no row answers is a prompt refused; one the key or the
            // variable names is a bind refused.
            return if from_prompt { Ok(Outcome::Exit(REFUSED)) } else { refuse_bind() };
        },
        Err(Composing::Refused(lines)) => {
            for line in &lines {
                println!("{line}");
            }
            return refuse_bind();
        },
    };
    let wanted = composed.prompt_fields().to_vec();
    let found = match read(text, &names(cfg, &wanted)) {
        Ok(found) => found,
        Err(refused) => return Ok(refused),
    };
    if let Some(refused) = complete(&found, &wanted) {
        return Ok(refused);
    }
    let bound = if from_prompt {
        role::define(cfg, manifest, ws, &role)?
    } else {
        seat::bind(cfg, manifest, ws, option)?
    };
    if !matches!(bound, Outcome::Ok) {
        return refuse_bind();
    }
    if let Some(named) = prompt_role
        .as_deref()
        .filter(|n| !from_prompt && *n != role)
    {
        println!("{}", not_taken(named, &role));
    }
    // A bind at a prompt is a start's bind: the record, as it stands under the lock, begins
    // afresh, keeping its sources.
    let source = Record::update(path, |rec| {
        *rec = Record {
            running: true,
            sources: std::mem::take(&mut rec.sources),
            ..Record::default()
        };
        rec.sources.first().cloned()
    })?;
    if let Err(stopped) = checked_surface(cfg, manifest, path)? {
        return Ok(stopped);
    }
    steps(cfg, manifest, path, true, source.as_deref(), Some(found))
}
