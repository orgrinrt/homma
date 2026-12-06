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

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use homma_api::Workspace;
use homma_api::session::RoleName;
use homma_core::Config;
use homma_core::release::git;
use homma_org::seats::{self, ComposedSeat, Content, RoleTarget, Rows, SeatOf};
use serde::{Deserialize, Serialize};

use crate::cmd::Outcome;

/// Where the binding record lies under the common git directory.
const RECORD: &str = "homma/seat.toml";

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
    let mut files = vec![manifest.to_path_buf()];
    files.extend(
        cfg.layers
            .names()
            .iter()
            .map(|n| cfg.layers_dir.join(n))
            .filter(|p| p.is_file()),
    );
    let mut layers = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(&file)
            .with_context(|| format!("reading {}", file.display()))?;
        let label = file
            .strip_prefix(root)
            .unwrap_or(&file)
            .to_string_lossy()
            .into_owned();
        layers.push((label, text));
    }
    Ok(Content::new(root, layers).named(cfg.workspace.name.as_str()))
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

/// Print each refusal, one a line.
fn say<R: std::fmt::Display>(refused: &[R]) -> Outcome {
    for r in refused {
        println!("{r}");
    }
    Outcome::Exit(1)
}

/// The binding record: the role, the seat or the word `formed` with the
/// role's classes, the composed seat whole and a digest of the bytes of every
/// row file it was composed from.
#[derive(Debug, Clone, PartialEq, Serialize)]
struct Record {
    role:     String,
    seat:     String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    classes:  Vec<String>,
    digest:   String,
    composed: toml::Value,
}

/// The binding record as a later verb reads it back: a typed, read-only form of
/// what `bind` wrote, never made but by reading one. A record of another shape
/// is refused by name rather than read as a seat that may dispatch nothing.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Recorded {
    pub(crate) role: RoleName,
    seat:            String,
    #[serde(default)]
    classes:         Vec<String>,
    /// Written for a reader the design has not named yet; nothing reads it.
    #[serde(rename = "digest")]
    _digest:         String,
    composed:        RecordedSeat,
}

/// The composed seat as the record holds it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RecordedSeat {
    of:         RecordedOf,
    classes:    Vec<String>,
    #[serde(default)]
    identity:   Option<String>,
    #[serde(default)]
    agent:      Option<RecordedGiven>,
    dispatches: RecordedItems,
}

/// Which seat the record holds: a seat row's, or one formed by a role.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum RecordedOf {
    Seat(String),
    Formed(String),
}

/// A composed value as the record holds it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RecordedGiven {
    value:    String,
    from:     Vec<String>,
    answered: bool,
}

/// A set family as the record holds it, each item with the classes that gave
/// it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RecordedItems {
    allowed: BTreeMap<String, Vec<String>>,
    denied:  BTreeMap<String, Vec<String>>,
}

impl RecordedSeat {
    /// The composed seat `seat` in the record's form.
    fn of_seat(seat: &ComposedSeat) -> Result<Self> {
        toml::Value::try_from(seat)
            .context("the composed seat as a record")?
            .try_into()
            .context("the composed seat read back as a record")
    }

    /// Whether the two hold the same seat, value by value.
    fn same_as(&self, other: &Self) -> bool {
        let given = |a: &Option<RecordedGiven>, b: &Option<RecordedGiven>| {
            match (a, b) {
                (None, None) => true,
                (Some(a), Some(b)) => {
                    a.value == b.value && a.from == b.from && a.answered == b.answered
                },
                _ => false,
            }
        };
        self.of == other.of
            && self.classes == other.classes
            && self.identity == other.identity
            && given(&self.agent, &other.agent)
            && self.dispatches.allowed == other.dispatches.allowed
            && self.dispatches.denied == other.dispatches.denied
    }
}

/// Where the binding record of the clone at `root` lies.
pub(crate) fn record_path(root: &Path) -> Result<PathBuf> {
    Ok(git::common_dir(root)?.join(RECORD))
}

/// A digest of the bytes of every row file the rows were read from, each
/// with its path, in the order of their paths.
fn digest(root: &Path, rows: &Rows) -> Result<String> {
    let files: BTreeSet<&str> = rows
        .seats()
        .values()
        .map(|r| r.file.as_str())
        .chain(rows.classes().values().map(|r| r.file.as_str()))
        .chain(rows.roles().values().map(|r| r.file.as_str()))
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
/// valid unicode; a variable differing from the key is said, with which of the
/// three is taken.
fn role(cfg: &Config, key: Option<&str>, option: Option<&str>) -> Result<Option<String>, String> {
    let var = match &cfg.session.role_var {
        None => None,
        Some(name) => {
            match std::env::var(name) {
                Ok(v) if v.is_empty() => {
                    return Err(format!(
                        "the variable `{name}` that `[session] role_var` names is set and empty; \
                         unset it or give it a role"
                    ));
                },
                Ok(v) => Some((name, v)),
                Err(std::env::VarError::NotPresent) => None,
                Err(std::env::VarError::NotUnicode(_)) => {
                    return Err(format!(
                        "the variable `{name}` that `[session] role_var` names is set and is not \
                         valid unicode, so it names no role; unset it or give it a role"
                    ));
                },
            }
        },
    };
    let differing = match (&var, key) {
        (Some((name, v)), Some(k)) if v != k => Some((name, v, k)),
        _ => None,
    };
    if let Some((name, v, k)) = differing {
        match option {
            Some(o) => {
                println!(
                    "the variable `{name}` names the role `{v}` and `[session] role` names \
                     `{k}`; `--role` names `{o}`, and it is taken over both"
                );
            },
            None => {
                println!(
                    "the variable `{name}` names the role `{v}` and `[session] role` names \
                     `{k}`; the variable's is taken"
                );
            },
        }
    }
    Ok(option
        .map(str::to_string)
        .or(var.map(|(_, v)| v))
        .or(key.map(str::to_string)))
}

/// `homma seat bind`.
pub fn bind(
    cfg: &Config,
    manifest: &Path,
    ws: &Workspace,
    option: Option<&str>,
) -> Result<Outcome> {
    let root = &cfg.workspace.path;
    // A layer that fails to read is dropped whole, its role with it, so the
    // role taken would hide the broken layer.
    if !cfg.layer_errors.is_empty() {
        let mut refused = vec![
            "a layer of the config does not read, so the role a start takes is not known: fix \
             it and bind again"
                .to_string(),
        ];
        refused.extend(cfg.layer_errors.iter().cloned());
        return Ok(say(&refused));
    }
    let src = source(cfg, manifest)?;
    let refused = seats::overlay_check(&src.content, &src.untracked);
    if !refused.is_empty() {
        return Ok(say(&refused));
    }
    let rows = match seats::load(&src.content) {
        Ok(rows) => rows,
        Err(refused) => return Ok(say(&refused)),
    };
    let refused = head_check(&src.content, &[])?;
    if !refused.is_empty() {
        return Ok(say(&refused));
    }
    let path = record_path(root)?;
    let key = cfg.session.role.as_ref().map(RoleName::as_str);
    let role = match role(cfg, key, option) {
        Ok(Some(r)) => r,
        Ok(None) => {
            remove(&path)?;
            return Ok(say(&[
                "no role is set, so no seat is bound: set `[session] role`, the variable \
                 `[session] role_var` names, or `--role`",
            ]));
        },
        Err(r) => return Ok(say(&[r])),
    };
    let Some(row) = RoleName::new(&role)
        .ok()
        .and_then(|r| rows.roles().get(r.as_str()))
    else {
        let there: Vec<String> = rows.roles().keys().map(|k| format!("`{k}`")).collect();
        return Ok(say(&[format!(
            "no role row is `{role}`; the roles there are: {}",
            if there.is_empty() { "none".to_string() } else { there.join(", ") }
        )]));
    };
    let composed = match of_role(&rows, ws, &row.id) {
        Ok(c) => c,
        Err(refused) => return Ok(say(&refused)),
    };
    let record = Record {
        role:     row.id.clone(),
        seat:     match &row.target {
            RoleTarget::Seat(s) => s.clone(),
            RoleTarget::Classes(_) => "formed".to_string(),
        },
        classes:  match &row.target {
            RoleTarget::Seat(_) => Vec::new(),
            RoleTarget::Classes(_) => composed.classes().to_vec(),
        },
        digest:   digest(root, &rows)?,
        composed: toml::Value::try_from(&composed).context("the composed seat as a record")?,
    };
    write(&path, &record)?;
    println!("{}", bound(&record, &composed));
    Ok(Outcome::Ok)
}

/// `homma seat check [<seat or role>...]`: compose every seat and every role
/// naming classes, or those named, and write nothing. One line a refusal and
/// exit 1, or nothing and exit 0.
pub fn check(cfg: &Config, manifest: &Path, ws: &Workspace, names: &[String]) -> Result<Outcome> {
    let src = source(cfg, manifest)?;
    let rows = match seats::load(&src.content) {
        Ok(rows) => rows,
        Err(refused) => return Ok(say(&refused)),
    };
    match seats::check(&rows, ws, names) {
        Ok(_) => Ok(Outcome::Ok),
        Err(refused) => Ok(say(&refused)),
    }
}

/// The seat the role `role` gives, composed by the check, or the check's
/// lines.
fn of_role(rows: &Rows, ws: &Workspace, role: &str) -> Result<ComposedSeat, Vec<String>> {
    let Some(row) = rows.roles().get(role) else {
        return Err(vec![format!("no role row is `{role}`")]);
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
                .ok_or_else(|| vec![format!("the role `{role}` composes no seat")])
        },
        Err(refused) => Err(refused.iter().map(ToString::to_string).collect()),
    }
}

/// The binding record of the clone at `root`, where a start wrote one.
pub(crate) fn bound_record(root: &Path) -> Result<Option<Recorded>> {
    let path = record_path(root)?;
    match std::fs::read_to_string(&path) {
        Ok(text) => {
            toml::from_str(&text)
                .map(Some)
                .with_context(|| format!("reading the binding record {}", path.display()))
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}

/// Whether the rows at the head now compose the bound seat as the record
/// holds it. Rows that do not load or do not compose are otherwise too.
fn composes_as_recorded(cfg: &Config, manifest: &Path, ws: &Workspace, record: &Recorded) -> bool {
    source(cfg, manifest)
        .ok()
        .and_then(|src| seats::load(&src.content).ok())
        .and_then(|rows| of_role(&rows, ws, record.role.as_str()).ok())
        .and_then(|now| RecordedSeat::of_seat(&now).ok())
        .is_some_and(|now| now.same_as(&record.composed))
}

/// The line a verb answering from the record prints where the rows now
/// compose its seat otherwise.
const OTHERWISE: &str = "the rows now compose this seat otherwise, and a new start takes it";

/// The line a verb prints for a session no start bound.
const UNBOUND: &str = "no seat is bound, so no class may be dispatched: a start binds one with \
                       `homma seat bind`";

/// How the record names the seat a session runs on.
fn who(record: &Recorded) -> String {
    match &record.composed.of {
        RecordedOf::Seat(_) => format!("the seat `{}`", record.seat),
        RecordedOf::Formed(role) => {
            let classes: Vec<String> = record.classes.iter().map(|c| format!("`{c}`")).collect();
            format!("the role `{role}`, formed of {}", classes.join(", "))
        },
    }
}

/// `homma seat may-dispatch <class>`: answered from the binding record alone.
pub fn may_dispatch(cfg: &Config, manifest: &Path, ws: &Workspace, class: &str) -> Result<Outcome> {
    let Some(record) = bound_record(&cfg.workspace.path)? else {
        return Ok(say(&[UNBOUND]));
    };
    if !composes_as_recorded(cfg, manifest, ws, &record) {
        println!("{OTHERWISE}");
    }
    let may: Vec<&str> = record
        .composed
        .dispatches
        .allowed
        .keys()
        .map(String::as_str)
        .collect();
    if may.contains(&class) {
        println!(
            "`{class}` may be dispatched, and runs under {}",
            who(&record)
        );
        return Ok(Outcome::Ok);
    }
    let listed: Vec<String> = may.iter().map(|c| format!("`{c}`")).collect();
    Ok(say(&[format!(
        "{} may not dispatch `{class}`; it may dispatch {}",
        who(&record),
        if listed.is_empty() { "nothing".to_string() } else { listed.join(", ") }
    )]))
}

/// The line a binding prints.
fn bound(record: &Record, composed: &ComposedSeat) -> String {
    match composed.of() {
        SeatOf::Seat(s) => format!("bound the role `{}` to the seat `{s}`", record.role),
        SeatOf::Formed(_) => {
            let classes: Vec<String> = record.classes.iter().map(|c| format!("`{c}`")).collect();
            format!(
                "bound the role `{}` to a seat formed of {}",
                record.role,
                classes.join(", ")
            )
        },
    }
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
