//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start prompt`: the host's prompt event, or with `--text` a prompt handed in by hand. It
//! does its work for every prompt until one is accepted: a prompt is accepted where it binds the
//! session or finds it bound and carries every field the bound seat asks for, and a refused one
//! leaves the next to be read the same way. A session with no binding whose first prompt names no
//! role has that prompt let through, and no prompt of the start is read for a role after it. It
//! holds the tree's start lock while it binds or releases steps, and hands them on as a start does.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;

use anyhow::Result;
use homma_api::Workspace;
use homma_core::Config;

use super::record::{self, Record, Refused};
use super::role::{self, Named};
use super::{Owed, checked_surface, field, hand, locks, steps};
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
    super::payload::text_at(&input, std::slice::from_ref(name))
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

/// What a prompt exits with where its part 3 ended as `stopped`: exit 1 is a start refused at the
/// surface, which the prompt does not pass on, exit 0 with the lines printed; a stopping miss keeps
/// its exit 2.
/// A prompt accepted where its part 3 was refused at the surface is recorded as accepted with its
/// fields, so every later prompt of the start exits 0 at once; one a stopping miss refused is not.
fn accepted_where_refused(
    path: &Path,
    fields: BTreeMap<String, String>,
    stopped: Outcome,
) -> Result<Outcome> {
    match stopped {
        Outcome::Exit(1) => {
            Record::update(path, |rec| {
                rec.accepted = true;
                rec.fields = fields;
            })?;
            Ok(Outcome::Ok)
        },
        other => Ok(other),
    }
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
    dir: Option<&Path>,
    ws: &Workspace,
    as_text: bool,
    option: Option<&str>,
) -> Result<Outcome> {
    // A prompt in a tree that is not the clone's is accepted and does nothing there.
    // A prompt the host's event refuses never reaches the session's agent, so where the directory the
    // host named for the session is no directory, which nothing inside the session mends, the prompt
    // is let through with the line and the calls stay held by `held`.
    let tree = match record::judged(cfg, dir) {
        Ok(tree) => tree,
        Err(failure) => {
            let Some(none) = failure.downcast_ref::<record::NoProjectDirectory>() else {
                return Err(failure);
            };
            println!(
                "{none}: the prompt is let through, and the session's calls are held until the \
                 host names a directory there is"
            );
            return Ok(Outcome::Ok);
        },
    };
    let Some(tree) = tree else {
        return Ok(Outcome::Ok);
    };
    // A prompt from inside the steps of its own tree is refused before it takes any lock.
    if let Some(refused) = super::inside::refused(&tree) {
        return Ok(refused);
    }
    let outcome = in_tree(cfg, manifest, &tree, ws, as_text, option)?;
    // A prompt the verb exits 0 on prints each reported line no earlier prompt printed, once, and
    // marks it printed; a prompt it refuses prints and marks none.
    if matches!(outcome, Outcome::Ok) {
        for line in super::reported::take(&tree.record())? {
            println!("{line}");
        }
    }
    Ok(outcome)
}

/// The prompt over the tree `tree` judged: the start lock held while it binds or releases steps.
fn in_tree(
    cfg: &Config,
    manifest: &Path,
    tree: &record::Judged,
    ws: &Workspace,
    as_text: bool,
    option: Option<&str>,
) -> Result<Outcome> {
    // The input read to its end before any lock is taken, so a prompt whose input is still being
    // written holds no start of the tree.
    let text = text(cfg, as_text);
    // The tree's start lock, held while the prompt binds or releases steps and until it has handed
    // them on, as a start holds it, so no moment shows the steps owed with the tree's locks free;
    // a prompt made while a start's own part runs reads the record that start leaves.
    let mut held = Some(locks::Locks::of(tree).start()?);
    let rec = Record::read(&tree.record())?.unwrap_or_default();
    // After a prompt that was accepted or let an unbound session through, the record alone says so.
    if rec.accepted || rec.let_through {
        return Ok(Outcome::Ok);
    }
    let text = match text {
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
            // The start was refused at the surface before any prompt: part 3 runs again first.
            let again =
                (rec.refused == Some(Refused::Surface)).then(|| rec.sources.first().cloned());
            bound_session(
                cfg,
                manifest,
                tree,
                &text,
                BoundSeat {
                    role: bound.role.as_str(),
                    wanted: &wanted,
                    owes_clone,
                    again,
                },
                &mut held,
            )
        },
        None => unbound_session(cfg, manifest, ws, tree, &text, option, &mut held),
    }
}

/// What a prompt of a bound session is checked against: the role it is bound as, the fields its
/// seat wants, whether its seat owes a clone, and, where the start was refused at the surface, the
/// source of the start whose part 3 runs again.
struct BoundSeat<'a> {
    role:       &'a str,
    wanted:     &'a [String],
    owes_clone: bool,
    again:      Option<Option<String>>,
}

/// A prompt for a session that is bound: its fields checked, and where it carries them accepted,
/// which starts the steps that waited on it.
fn bound_session(
    cfg: &Config,
    manifest: &Path,
    tree: &record::Judged,
    text: &str,
    seat: BoundSeat<'_>,
    held: &mut Option<crate::files::Lock>,
) -> Result<Outcome> {
    let BoundSeat {
        role: bound,
        wanted,
        owes_clone,
        again,
    } = seat;
    let path = &tree.record();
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
    // A session whose start was refused at the surface has its part 3 run again: where it is
    // refused again the prompt is accepted with the part's lines and no step is started; where it
    // passes, the steps the start would have started are started with the prompt's fields.
    if let Some(source) = again {
        if let Err(stopped) = checked_surface(cfg, manifest, tree)? {
            return accepted_where_refused(path, found, stopped);
        }
        let binds = super::payload::binds(&cfg.start, source.as_deref());
        return steps(
            cfg,
            manifest,
            &Owed {
                tree,
                binds,
                source: source.as_deref(),
                prompt: Some(found),
                before: None,
            },
            held,
        );
    }
    // The steps that waited on the prompt released as pending, and handed on as a start's are: a
    // process of the steps that still runs takes them from the record, and one waits for them
    // where it does not.
    let hands = Record::update(path, |rec| {
        rec.accepted = true;
        rec.fields = found;
        let released = !rec.release().is_empty();
        // The seat's repositories no step names are had once the second part has run, which the
        // process of the steps does, so it is handed on where it owes them.
        released || owes_clone
    })?;
    if hands {
        let locks = locks::Locks::of(tree);
        hand::on(manifest, tree, &locks)?;
        // Handed on, the start lock may go, as a start's does.
        *held = None;
        println!("{}", hand::line(tree, &locks, None));
    }
    Ok(Outcome::Ok)
}

/// A prompt for a session with no binding: the role found, its seat composed and its fields
/// checked first, and only where every field is there the session bound and the key written.
fn unbound_session(
    cfg: &Config,
    manifest: &Path,
    ws: &Workspace,
    tree: &record::Judged,
    text: &str,
    option: Option<&str>,
    held: &mut Option<crate::files::Lock>,
) -> Result<Outcome> {
    let path = &tree.record();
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
    let (bound, digest) = if from_prompt {
        role::define(cfg, manifest, ws, &role)?
    } else {
        seat::bind_written(cfg, manifest, ws, option)?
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
    // afresh, keeping its sources and the entries of the starts that wait on the lock, so a start
    // that binds after it keeps their sources still, and names the binding by the bytes its own
    // bind wrote.
    let source = Record::update(path, |rec| {
        *rec = Record {
            run: rec.run + 1,
            binding: digest,
            session: rec.session.take(),
            sources: std::mem::take(&mut rec.sources),
            waiting: std::mem::take(&mut rec.waiting),
            ..Record::default()
        };
        rec.sources.first().cloned()
    })?;
    // A prompt that binds an unbound session wrote the record itself.
    // A prompt that binds and whose part 3 is refused is accepted all the same, since a prompt
    // refused never reaches the session's agent: its lines are printed, no step is started and the
    // record holds the refusal, so the calls stay held until a prompt or a start finds it repaired.
    if let Err(stopped) = checked_surface(cfg, manifest, tree)? {
        return accepted_where_refused(path, found, stopped);
    }
    steps(
        cfg,
        manifest,
        &Owed {
            tree,
            binds: true,
            source: source.as_deref(),
            prompt: Some(found),
            before: None,
        },
        held,
    )
}
