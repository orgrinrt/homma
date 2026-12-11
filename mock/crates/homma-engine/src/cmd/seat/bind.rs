//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat bind`: the role a start binds, the seat it composes and the record it writes.

use std::path::Path;

use anyhow::{Context, Result};
use homma_api::Workspace;
use homma_api::session::RoleName;
use homma_core::Config;
use homma_org::agents::Digest;
use homma_org::seats::{RecordedRows, RoleTarget};
use homma_org::surface_keys::{KeyRowForm, Said, Shown};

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
    Ok(bind_written(cfg, manifest, ws, option)?.0)
}

/// [`bind`], and with it the digest of the bytes the bind wrote into the binding record, none
/// where it wrote none: a start takes the digest of its binding from here, at the bind, and never
/// from a later read of the file, which another tree's bind may have changed since.
pub(crate) fn bind_written(
    cfg: &Config,
    manifest: &Path,
    ws: &Workspace,
    option: Option<&str>,
) -> Result<(Outcome, Option<Digest>)> {
    let mut written = None;
    let outcome = bind_or_refuse(cfg, manifest, ws, option, &mut written)?;
    if matches!(outcome, Outcome::Exit(_)) {
        remove(&record_path(&cfg.workspace.path)?)?;
        written = None;
    }
    Ok((outcome, written))
}

/// The bind, or its refusal printed. The digest of the bytes of the record it wrote is set in
/// `written`.
fn bind_or_refuse(
    cfg: &Config,
    manifest: &Path,
    ws: &Workspace,
    option: Option<&str>,
    written: &mut Option<Digest>,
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
    };
    // The denial rows the seat's classes give, and no other row's, are written with the record by
    // the read's own write, the only writer of a denial row's text.
    let text = RecordedRows::write(&path, &record, &rows, &composed).map_err(anyhow::Error::msg)?;
    *written = Some(Digest::of(text.as_bytes()));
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
