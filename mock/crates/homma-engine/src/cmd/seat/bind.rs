//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat bind`: the role a start binds, the seat it composes and the record it writes.

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::{Context, Result};
use homma_api::Workspace;
use homma_api::session::RoleName;
use homma_core::Config;
use homma_org::seats::RoleTarget;
use homma_org::surface_keys::{DenialRowForm, KeyRowForm, Said, Shown};

use super::compose::{of_role, tool_rows};
use super::lines::{self, Override};
use super::record::{Record, RecordedHook};
use super::source::{layer_lines, layers_checked, rows_at_head};
use super::{FORMED, digest, record_path, say};
use crate::cmd::Outcome;

/// The role a start binds: `--role`, else the variable where it is set, else
/// the key. A set and empty variable is refused, and so is one that is not
/// valid unicode, each named by the key that names it; a variable differing
/// from the key is handed back with the role, for the line that says both
/// once the rows are read.
fn role(
    cfg: &Config,
    key: Option<&str>,
    option: Option<&str>,
) -> Result<Option<(String, Option<Override>)>, Shown> {
    let var = match &cfg.session.role_var {
        None => None,
        Some(name) => {
            match std::env::var(name) {
                Ok(v) if v.is_empty() => {
                    return Err(Shown::line().said(Said::THE_ROLE_VARIABLE_IS_SET_AND_EMPTY));
                },
                Ok(v) => Some((name, v)),
                Err(std::env::VarError::NotPresent) => None,
                Err(std::env::VarError::NotUnicode(_)) => {
                    return Err(Shown::line().said(Said::THE_ROLE_VARIABLE_IS_NOT_VALID_UNICODE));
                },
            }
        },
    };
    let differing = match (&var, key) {
        (Some((_, v)), Some(k)) if v != k => {
            Some(Override {
                var:    v.clone(),
                key:    k.to_string(),
                option: option.map(str::to_string),
            })
        },
        _ => None,
    };
    Ok(option
        .map(str::to_string)
        .or(var.map(|(_, v)| v))
        .or(key.map(str::to_string))
        .map(|r| (r, differing)))
}

/// `homma seat bind`. A bind that is refused removes the record it would
/// have replaced, so no later verb answers from the seat of an earlier start.
pub fn bind(
    cfg: &Config,
    manifest: &Path,
    ws: &Workspace,
    option: Option<&str>,
) -> Result<Outcome> {
    let outcome = bind_or_refuse(cfg, manifest, ws, option)?;
    if matches!(outcome, Outcome::Exit(_)) {
        remove(&record_path(&cfg.workspace.path)?)?;
    }
    Ok(outcome)
}

/// The bind, or its refusal printed.
fn bind_or_refuse(
    cfg: &Config,
    manifest: &Path,
    ws: &Workspace,
    option: Option<&str>,
) -> Result<Outcome> {
    let root = &cfg.workspace.path;
    // A layer that fails to read is dropped whole, its role with it, so the
    // role taken would hide the broken layer.
    if !cfg.layer_errors.is_empty() {
        return Ok(say(&layer_lines(cfg)));
    }
    // An untracked layer's refusal is made as the layers are read, ahead of
    // the role; the rows and the head are read only for a role, so a start
    // that sets none goes on whatever the rows hold.
    let src = match layers_checked(cfg, manifest)? {
        Ok(src) => src,
        Err(refused) => return Ok(say(&refused)),
    };
    let files: Vec<String> = cfg.surface.lists.values().cloned().collect();
    let path = record_path(root)?;
    let key = cfg.session.role.as_ref().map(RoleName::as_str);
    let (role, differing) = match role(cfg, key, option) {
        Ok(Some(r)) => r,
        Ok(None) => {
            // A session with no binding: nothing is refused.
            remove(&path)?;
            println!("{}", Shown::line().said(Said::NO_ROLE_IS_SET));
            return Ok(Outcome::Ok);
        },
        Err(r) => return Ok(say(&[r])),
    };
    let rows = match rows_at_head(cfg, &src)? {
        Ok(rows) => rows,
        Err(refused) => return Ok(say(&refused)),
    };
    let owed = tool_rows(manifest, &rows, true);
    if !owed.is_empty() {
        return Ok(say(&owed));
    }
    // Said once the rows are read, so each role is named by the row it
    // answers.
    if let Some(o) = &differing {
        println!("{}", lines::overridden(&rows, o));
    }
    let Some(row) = RoleName::new(&role)
        .ok()
        .and_then(|r| rows.roles().get(r.as_str()))
    else {
        return Ok(say(&[lines::no_role(&rows)]));
    };
    let composed = match of_role(&rows, ws, &row.id) {
        Ok(c) => c,
        Err(refused) => return Ok(say(&refused)),
    };
    // The denials the seat's classes give, and no other row's.
    let denies: BTreeSet<&str> = composed
        .classes()
        .iter()
        .filter_map(|c| rows.classes().get(c.as_str()))
        .flat_map(|c| c.denies.iter().map(String::as_str))
        .collect();
    let record = Record {
        role:     row.id.clone(),
        seat:     match &row.target {
            RoleTarget::Seat(s) => s.clone(),
            RoleTarget::Classes(_) => FORMED.to_string(),
        },
        classes:  match &row.target {
            RoleTarget::Seat(_) => Vec::new(),
            RoleTarget::Classes(_) => composed.classes().to_vec(),
        },
        digest:   digest(root, &rows, &files)?,
        composed: toml::Value::try_from(&composed).context("the composed seat as a record")?,
        hooks:    RecordedHook::of_user_place(&cfg.agent.hooks),
        keys:     rows.keys().values().map(KeyRowForm::of).collect(),
        denials:  rows
            .denials()
            .values()
            .filter(|d| denies.contains(d.id.as_str()))
            .map(DenialRowForm::of)
            .collect(),
    };
    write(&path, &record)?;
    println!("{}", lines::bound(&rows, &record.role, &composed));
    Ok(Outcome::Ok)
}

fn remove(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e).with_context(|| format!("removing {}", path.display())),
    }
}

/// Write the record whole: a new file beside it, renamed over it.
fn write(path: &Path, record: &Record) -> Result<()> {
    let dir = path.parent().context("the record has a directory")?;
    std::fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
    let text = toml::to_string(record).context("the binding record")?;
    // One a process, so two binds at once never rename each other's half.
    let new = path.with_extension(format!("toml.{}.new", std::process::id()));
    std::fs::write(&new, text).with_context(|| format!("writing {}", new.display()))?;
    std::fs::rename(&new, path).with_context(|| format!("writing {}", path.display()))
}
