//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat ...`: the seat a session runs on.
//!
//! `bind` reads the role, composes the seat from the checked-out head and
//! writes the binding record, `homma/seat.toml` under the clone's common git
//! directory, so a sub-agent working in a worktree of the same clone finds its
//! session's record. Every verb that answers for a session after its start
//! answers from that record.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use homma_api::Workspace;
use homma_api::session::RoleName;
use homma_core::Config;
use homma_core::release::git;
use homma_org::seats::{self, ComposedSeat, Content, RoleTarget, Rows, SeatOf};
use homma_org::surface_keys::{DenialRowForm, KeyRowForm, Said, Shown};

use crate::cmd::{Outcome, tools};

mod lines;
mod record;

use lines::Override;
use record::{Record, RecordedSeat};
pub(crate) use record::{Recorded, RecordedHook, RecordedRepository, RecordedStep};

/// Where the binding record lies under the common git directory.
const RECORD: &str = "homma/seat.toml";

/// The word the record holds for a seat a role's classes form.
pub(crate) const FORMED: &str = "formed";

/// The content repository as the registry reads it, with what git says of its
/// layers.
pub(crate) struct Source {
    pub(crate) content: Content,
    untracked:          Vec<String>,
}

/// The content repository with the manifest at `manifest` and every layer of
/// it that is there, lowest first, each labelled by its path under the
/// workspace's root, without asking git anything of them.
pub(crate) fn content(cfg: &Config, manifest: &Path) -> Result<Content> {
    let root = &cfg.workspace.path;
    let mut layers = Vec::new();
    for (file, label) in layer_files(cfg, manifest) {
        if file != manifest && !file.is_file() {
            continue;
        }
        let text = std::fs::read_to_string(&file)
            .with_context(|| format!("reading {}", file.display()))?;
        layers.push((label, text));
    }
    Ok(content_at(cfg, root, layers))
}

/// The manifest at `manifest` and every layer it may have, lowest first, each
/// with its label, its path under the workspace's root.
pub(crate) fn layer_files(cfg: &Config, manifest: &Path) -> Vec<(PathBuf, String)> {
    let root = &cfg.workspace.path;
    std::iter::once(manifest.to_path_buf())
        .chain(cfg.layers.names().iter().map(|n| cfg.layers_dir.join(n)))
        .map(|file| {
            let label = file
                .strip_prefix(root)
                .unwrap_or(&file)
                .to_string_lossy()
                .into_owned();
            (file, label)
        })
        .collect()
}

/// The content repository read from `root` with `layers`, under the config's
/// name, lists and guard.
pub(crate) fn content_at(cfg: &Config, root: &Path, layers: Vec<(String, String)>) -> Content {
    Content::new(root, layers)
        .named(cfg.workspace.name.as_str())
        .lists(cfg.surface.lists.clone())
        .sources(cfg.start.sources.clone())
        .shell_tool(cfg.start.shell_tool.clone())
        .guarded(crate::cmd::surface::guard(cfg))
}

/// The manifest at `manifest` and every layer of it that is there, lowest
/// first, each labelled by its path under the workspace's root.
pub(crate) fn source(cfg: &Config, manifest: &Path) -> Result<Source> {
    let root = &cfg.workspace.path;
    let content = content(cfg, manifest)?;
    let labels: Vec<&str> = content.layers().iter().map(|(l, _)| l.as_str()).collect();
    let tracked = git::tracked(root, &labels)?;
    let untracked = labels
        .iter()
        .filter(|l| !tracked.iter().any(|t| t == *l))
        .map(|l| (*l).to_string())
        .collect();
    Ok(Source {
        content,
        untracked,
    })
}

/// The head check over the content repository, git read through its one
/// reader in `homma-core`.
fn head_check(content: &Content, lists: &[String]) -> Result<Vec<seats::Refusal>> {
    let root = content.root();
    let args = seats::head_status_args(content, lists);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let status = git::status_entries(root, &args)?;
    Ok(seats::head_check(
        content,
        lists,
        status
            .iter()
            .map(|e| (e.xy.as_str(), e.path.as_str(), e.from.as_deref())),
        |path| git::show(root, "HEAD", path),
    )?)
}

/// The content repository as the layers are read, or the refusal of an
/// untracked layer carrying what only a tracked one may.
fn layers_checked(cfg: &Config, manifest: &Path) -> Result<Result<Source, Vec<seats::Refusal>>> {
    let src = source(cfg, manifest)?;
    let refused = seats::overlay_check(&src.content, &src.untracked);
    Ok(if refused.is_empty() { Ok(src) } else { Err(refused) })
}

/// The rows read, or the refusals of the read and of a row or list file
/// differing from the checked-out head.
fn rows_at_head(cfg: &Config, src: &Source) -> Result<Result<Rows, Vec<seats::Refusal>>> {
    let rows = match seats::load(&src.content) {
        Ok(rows) => rows,
        Err(refused) => return Ok(Err(refused)),
    };
    let files: Vec<String> = cfg.surface.lists.values().cloned().collect();
    let refused = head_check(&src.content, &files)?;
    if !refused.is_empty() {
        return Ok(Err(refused));
    }
    Ok(Ok(rows))
}

/// Print each refusal, one a line.
fn say<R: std::fmt::Display>(refused: &[R]) -> Outcome {
    for r in refused {
        println!("{r}");
    }
    Outcome::Exit(1)
}

/// Where the binding record of the clone at `root` lies.
pub(crate) fn record_path(root: &Path) -> Result<PathBuf> {
    Ok(git::common_dir(root)?.join(RECORD))
}

/// A digest of the bytes of every row file of homma's kinds the rows were
/// read from and of every list file `[surface] lists` names, each with its
/// path, in the order of their paths.
fn digest(root: &Path, rows: &Rows, lists: &[String]) -> Result<String> {
    let files: BTreeSet<&str> = rows
        .seats()
        .values()
        .map(|r| r.file.as_str())
        .chain(rows.classes().values().map(|r| r.file.as_str()))
        .chain(rows.roles().values().map(|r| r.file.as_str()))
        .chain(rows.keys().values().map(|r| r.place().file()))
        .chain(rows.values().values().map(|r| r.place().file()))
        .chain(lists.iter().map(String::as_str))
        .collect();
    let mut hash = blake3::Hasher::new();
    for f in files {
        let bytes = std::fs::read(root.join(f)).with_context(|| format!("reading {f}"))?;
        hash.update(f.as_bytes());
        hash.update(&[0]);
        hash.update(&bytes);
        hash.update(&[0]);
    }
    Ok(hash.finalize().to_hex().to_string())
}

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
        denials:  rows.denials().values().map(DenialRowForm::of).collect(),
    };
    write(&path, &record)?;
    println!("{}", lines::bound(&rows, &record.role, &composed));
    Ok(Outcome::Ok)
}

/// The lines a bind refuses with where a layer of the config does not read.
fn layer_lines(cfg: &Config) -> Vec<String> {
    let mut refused = vec![
        "a layer of the config does not read, so the role a start takes is not known: fix it and \
         bind again"
            .to_string(),
    ];
    refused.extend(cfg.layer_errors.iter().cloned());
    refused
}

/// Why the seat of a role was not composed.
pub(crate) enum Composing {
    /// No role row answers the name, the lines naming the roles there are.
    NoRole(Vec<String>),
    /// A bind of it would be refused, with these lines.
    Refused(Vec<String>),
}

/// The seat the role `role` gives, composed as a bind composes it and nothing written: the
/// layers, the rows at the head and the check.
///
/// # Errors
/// A file cannot be read or git cannot be asked.
pub(crate) fn composing(
    cfg: &Config,
    manifest: &Path,
    ws: &Workspace,
    role: &str,
) -> Result<Result<ComposedSeat, Composing>> {
    let strings = |lines: Vec<seats::Refusal>| lines.iter().map(ToString::to_string).collect();
    if !cfg.layer_errors.is_empty() {
        return Ok(Err(Composing::Refused(layer_lines(cfg))));
    }
    let src = match layers_checked(cfg, manifest)? {
        Ok(src) => src,
        Err(refused) => return Ok(Err(Composing::Refused(strings(refused)))),
    };
    let rows = match rows_at_head(cfg, &src)? {
        Ok(rows) => rows,
        Err(refused) => return Ok(Err(Composing::Refused(strings(refused)))),
    };
    if RoleName::new(role)
        .ok()
        .and_then(|r| rows.roles().get(r.as_str()))
        .is_none()
    {
        return Ok(Err(Composing::NoRole(vec![
            lines::no_role(&rows).to_string(),
        ])));
    }
    let owed = tool_rows(manifest, &rows, false);
    if !owed.is_empty() {
        return Ok(Err(Composing::Refused(owed)));
    }
    Ok(of_role(&rows, ws, role).map_err(Composing::Refused))
}

/// The ids of the role rows at the head, none where the layers or the rows do not read.
///
/// # Errors
/// A file cannot be read or git cannot be asked.
pub(crate) fn role_ids(cfg: &Config, manifest: &Path) -> Result<Option<Vec<String>>> {
    let Ok(src) = layers_checked(cfg, manifest)? else {
        return Ok(None);
    };
    Ok(rows_at_head(cfg, &src)?
        .ok()
        .map(|rows| rows.roles().keys().cloned().collect()))
}

/// `homma seat check [<seat or role>...]`: compose every seat and every role
/// naming classes, or those named, and write nothing. One line a refusal and
/// exit 1, or nothing and exit 0.
pub fn check(cfg: &Config, manifest: &Path, ws: &Workspace, names: &[String]) -> Result<Outcome> {
    Ok(match composed(cfg, manifest, ws, names)? {
        Ok(_) => Outcome::Ok,
        Err(lines) => say(&lines),
    })
}

/// The seats and roles `check` composes, or those `names`, with the rows they were composed from;
/// otherwise every line refusing the rows, the tool rows or the composing.
pub(crate) fn composed(
    cfg: &Config,
    manifest: &Path,
    ws: &Workspace,
    names: &[String],
) -> Result<Result<(Rows, Vec<ComposedSeat>), Vec<String>>> {
    let src = source(cfg, manifest)?;
    let rows = match seats::load(&src.content) {
        Ok(rows) => rows,
        Err(refused) => return Ok(Err(refused.iter().map(ToString::to_string).collect())),
    };
    let mut lines = tool_rows(manifest, &rows, true);
    match seats::check(&rows, ws, names) {
        Ok(seats) if lines.is_empty() => return Ok(Ok((rows, seats))),
        Ok(_) => {},
        Err(refused) => lines.extend(refused.iter().map(ToString::to_string)),
    }
    Ok(Err(lines))
}

/// The lines refusing the tool rows that name no command that runs, the workspace's tools read from
/// the root of `manifest`; where something was not checked, `said` has the note printed once.
fn tool_rows(manifest: &Path, rows: &Rows, said: bool) -> Vec<String> {
    let checked = tools::rows::check(&tools::root(manifest), rows);
    if let Some(note) = checked.note.filter(|_| said) {
        println!("{note}");
    }
    checked.refused
}

/// The seat the role `role` gives, composed by the check, or the check's
/// lines.
pub(crate) fn of_role(
    rows: &Rows,
    ws: &Workspace,
    role: &str,
) -> Result<ComposedSeat, Vec<String>> {
    let Some(row) = rows.roles().get(role) else {
        return Err(vec![lines::no_role(rows).to_string()]);
    };
    let mut only = vec![row.id.clone()];
    let wanted = match &row.target {
        RoleTarget::Seat(s) => {
            only.push(s.clone());
            SeatOf::Seat(s.clone())
        },
        RoleTarget::Classes(_) => SeatOf::Formed(row.id.clone()),
    };
    match seats::check(rows, ws, &only) {
        Ok(seats) => {
            seats
                .into_iter()
                .find(|s| *s.of() == wanted)
                .ok_or_else(|| vec![lines::composes_no_seat(rows, role).to_string()])
        },
        Err(refused) => Err(refused.iter().map(ToString::to_string).collect()),
    }
}

/// The binding record of the clone at `root`, where a start wrote one.
pub(crate) fn bound_record(root: &Path) -> Result<Option<Recorded>> {
    let path = record_path(root)?;
    match std::fs::read_to_string(&path) {
        // Refused by its path and the line and column of the first fault, never
        // by the reader's message, which quotes the record's text.
        Ok(text) => {
            toml::from_str(&text).map(Some).map_err(|fault| {
                match seats::fault_in(&text, &fault) {
                    Some((line, column)) => {
                        anyhow::anyhow!(
                            "the binding record {}:{line}:{column} does not read; a start that \
                             binds writes it again",
                            path.display()
                        )
                    },
                    None => {
                        anyhow::anyhow!(
                            "the binding record {} does not read; a start that binds writes it \
                             again",
                            path.display()
                        )
                    },
                }
            })
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}

/// Whether the rows at the head now compose the bound seat as the record
/// holds it. The digest of the files is taken first: where it equals the
/// record's, nothing is composed. Rows that do not load or do not compose
/// are otherwise.
fn composes_as_recorded(
    cfg: &Config,
    rows: Option<&Rows>,
    ws: &Workspace,
    record: &Recorded,
) -> bool {
    let lists: Vec<String> = cfg.surface.lists.values().cloned().collect();
    if rows
        .and_then(|rows| digest(&cfg.workspace.path, rows, &lists).ok())
        .is_some_and(|now| now == record.digest)
    {
        return true;
    }
    rows.and_then(|rows| of_role(rows, ws, record.role.as_str()).ok())
        .and_then(|now| RecordedSeat::of_seat(&now).ok())
        .is_some_and(|now| now.same_as(&record.composed))
}

/// The rows as they now are, where they load.
fn rows_now(cfg: &Config, manifest: &Path) -> Option<Rows> {
    source(cfg, manifest)
        .ok()
        .and_then(|src| seats::load(&src.content).ok())
}

/// Whether a verb answering from `record` prints its one line: the digest of
/// the files as they now are taken first, and the seat composed again only
/// where it differs, so the line is printed only where the rows now compose
/// the bound seat otherwise.
///
/// # Errors
/// The manifest's catalogue does not read.
pub(crate) fn otherwise(cfg: &Config, manifest: &Path, record: &Recorded) -> Result<bool> {
    let ws = crate::cmd::org::load(manifest)?;
    let rows = rows_now(cfg, manifest);
    Ok(!composes_as_recorded(cfg, rows.as_ref(), &ws, record))
}

/// The line a verb answering from the record prints where the rows now
/// compose its seat otherwise.
pub(crate) const OTHERWISE: &str = homma_org::surface_keys::Said::ROWS_COMPOSE_OTHERWISE.as_str();

/// `homma seat may-dispatch <class>`: answered from the binding record alone,
/// each seat, role and class named by the row it answers in the rows as they
/// now are.
pub fn may_dispatch(cfg: &Config, manifest: &Path, ws: &Workspace, class: &str) -> Result<Outcome> {
    let Some(record) = bound_record(&cfg.workspace.path)? else {
        return Ok(say(&[
            Shown::line().said(Said::NO_SEAT_IS_BOUND_SO_NO_CLASS_MAY_BE_DISPATCHED)
        ]));
    };
    let rows = rows_now(cfg, manifest);
    if !composes_as_recorded(cfg, rows.as_ref(), ws, &record) {
        println!("{OTHERWISE}");
    }
    let rows = rows.unwrap_or_default();
    if crate::cmd::surface::home_moved(cfg)? {
        println!(
            "{}",
            homma_org::surface_keys::Said::HOME_IS_ANOTHER_SEAT_S.as_str()
        );
    }
    let may: Vec<&str> = record
        .composed
        .dispatches
        .allowed
        .keys()
        .map(String::as_str)
        .collect();
    if may.contains(&class) {
        println!("{}", lines::may(&rows, &record, class));
        return Ok(Outcome::Ok);
    }
    Ok(say(&[lines::may_not(&rows, &record, class, &may)]))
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
