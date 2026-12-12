//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The repositories a seat needs. Each one a step names has a clone at its directory under the
//! content repository's root, with `origin` the row's remote, before the step runs; where none is
//! there the start clones it through homma's reader of git, on the remote's default branch with its
//! whole history. A directory that holds a clone of another remote, and a clone that fails, are
//! one line for the repository, and the steps that need it do not run.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use homma_core::Config;
use homma_core::local::Local;
use homma_core::release::git;

use super::role;
use crate::cmd::seat::RecordedRepository;

/// What a seat needs of repositories, and what of it the start has had so far.
pub(crate) struct Needs {
    /// The content repository's root, where the clones lie.
    root:     PathBuf,
    /// The rows the binding record holds, by id.
    rows:     BTreeMap<String, RecordedRepository>,
    /// The ids the seat reads, a pushed one among them.
    reads:    Vec<String>,
    /// The ids the seat pushes to.
    pushes:   Vec<String>,
    /// How a host attaches a repository, where `[start] attach` says.
    attach:   Option<String>,
    /// The names `[instance] repos` lists in the clone's own file.
    instance: Vec<String>,
    /// The ids whose clone stands.
    had:      BTreeSet<String>,
    /// The line of each id that could not be had.
    failed:   BTreeMap<String, String>,
    /// How long a remote has to answer before a clone from it, `[start] reach_seconds`.
    reach:    std::time::Duration,
}

/// The last line of `text` that holds something.
fn last_line(text: &str) -> String {
    text.lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .map_or_else(|| "git said nothing".to_string(), |l| l.trim().to_string())
}

/// The address `origin` of the clone at `dir` as the clone's own configuration writes it, none
/// where it has none. The address git resolves after the rewrites of the machine's configuration
/// is not asked for, since a rewrite would make homma's own clone another remote's.
fn origin(dir: &Path) -> Option<String> {
    let out = git::named(
        dir,
        &["config", "--local", "--get", "remote.origin.url"],
        &[],
        None,
    )
    .ok()?;
    out.ok().then(|| out.stdout.trim().to_string())
}

impl Needs {
    /// What the bound seat needs, `reads`, `pushes` and the repositories' `rows` as the binding
    /// record holds them, so a row changed after the start changes nothing.
    pub(crate) fn of(
        cfg: &Config,
        manifest: &Path,
        reads: &[String],
        pushes: &[String],
        rows: &[RecordedRepository],
    ) -> Self {
        let instance = Local::load(role::manifest_dir(manifest))
            .ok()
            .flatten()
            .map(|l| l.instance.repos)
            .unwrap_or_default();
        Self {
            root: cfg.workspace.path.clone(),
            rows: rows.iter().map(|r| (r.id.clone(), r.clone())).collect(),
            reads: reads.to_vec(),
            pushes: pushes.to_vec(),
            attach: cfg.start.attach.clone(),
            instance,
            had: BTreeSet::new(),
            failed: BTreeMap::new(),
            reach: super::reach::limit(cfg.start.reach_seconds),
        }
    }

    /// Where the clone of the repository `id` lies, none where the binding record holds no row of
    /// that id.
    pub(crate) fn directory(&self, id: &str) -> Option<PathBuf> {
        self.rows.get(id).map(|row| self.root.join(&row.directory))
    }

    /// The ids the seat needs, a pushed one once.
    fn needed(&self) -> BTreeSet<&str> {
        self.reads
            .iter()
            .chain(&self.pushes)
            .map(String::as_str)
            .collect()
    }

    /// The line for the repository `id`: its id, its remote, whether the seat reads or pushes, why
    /// it is not there, and the text of `[start] attach`.
    fn line(&self, id: &str, why: &str) -> String {
        let access = if self.pushes.iter().any(|p| p == id) { "pushes" } else { "reads" };
        let remote = self.rows.get(id).map_or("no row", |r| r.remote.as_str());
        let attach = self
            .attach
            .as_deref()
            .map_or_else(String::new, |a| format!(" {a}"));
        format!("the repository `{id}` ({remote}, {access}) has no clone: {why}.{attach}")
    }

    /// The repository `id` had, a clone made where none stands, or the line saying why it is not;
    /// what git said of a clone is written to `out`. Asked again, it answers the same without
    /// another clone.
    pub(crate) fn have(&mut self, id: &str, out: &mut dyn std::io::Write) -> Result<(), String> {
        if self.had.contains(id) {
            return Ok(());
        }
        if let Some(line) = self.failed.get(id) {
            return Err(line.clone());
        }
        match self.attempt(id, out) {
            Ok(()) => {
                self.had.insert(id.to_string());
                Ok(())
            },
            Err(line) => {
                self.failed.insert(id.to_string(), line.clone());
                Err(line)
            },
        }
    }

    /// One try at having the repository `id`, what git said of a clone written to `out`.
    fn attempt(&self, id: &str, out: &mut dyn std::io::Write) -> Result<(), String> {
        let Some(row) = self.rows.get(id) else {
            return Err(self.line(
                id,
                "the binding record holds no row of a repository of this id",
            ));
        };
        let dir = self.root.join(&row.directory);
        if dir.join(".git").exists() {
            return match origin(&dir) {
                Some(found) if found == row.remote => Ok(()),
                Some(found) => {
                    Err(self.line(id, &format!("`{}` holds a clone of {found}", row.directory)))
                },
                None => {
                    Err(self.line(
                        id,
                        &format!("`{}` holds a repository with no origin", row.directory),
                    ))
                },
            };
        }
        // The remote is first asked for its references under the reach; one that does not answer
        // fails the repository with the line saying so, and no clone is made.
        if let Err(why) = super::reach::ask(&self.root, &row.remote, self.reach) {
            let _ = writeln!(out, "{why}");
            return Err(self.line(id, &why));
        }
        let said = git::named(
            &self.root,
            &["clone", "--quiet", "--", &row.remote, &row.directory],
            &[("GIT_TERMINAL_PROMPT", "0")],
            None,
        );
        // The file of a step's output is a record for a person to read; a write to it that fails
        // changes nothing of the clone.
        match said {
            Ok(said) => {
                let _ = out.write_all(said.stdout.as_bytes());
                let _ = out.write_all(said.stderr.as_bytes());
                if said.ok() { Ok(()) } else { Err(self.line(id, &last_line(&said.stderr))) }
            },
            Err(e) => {
                let _ = writeln!(out, "{e}");
                Err(self.line(id, &e.to_string()))
            },
        }
    }

    /// The ids that are needed and whose clone stands now, read off the tree.
    fn standing(&self, id: &str) -> bool {
        self.rows.get(id).is_some_and(|row| {
            let dir = self.root.join(&row.directory);
            dir.join(".git").exists() && origin(&dir).as_deref() == Some(row.remote.as_str())
        })
    }

    /// Every repository the seat needs that no step names, had after the steps; the line of each
    /// that could not be had, with its id.
    pub(crate) fn rest(&mut self, named: &BTreeSet<String>) -> Vec<(String, String)> {
        let ids: Vec<String> = self
            .needed()
            .into_iter()
            .filter(|id| !named.contains(*id))
            .map(str::to_string)
            .collect();
        // A repository no step names has no step's file, so what git says of its clone goes
        // nowhere but its line.
        ids.iter()
            .filter_map(|id| {
                self.have(id, &mut std::io::sink())
                    .err()
                    .map(|line| (id.clone(), line))
            })
            .collect()
    }

    /// The two lines a start prints after its steps, each once and each only where it has
    /// something to say: the repositories the seat needs that still have no clone, and the clones
    /// under the root that neither the seat's repositories nor `[instance] repos` names.
    pub(crate) fn closing(&self) -> Vec<String> {
        let mut lines = Vec::new();
        let missing: Vec<&str> = self
            .needed()
            .into_iter()
            .filter(|id| !self.standing(id))
            .collect();
        if !missing.is_empty() {
            lines.push(format!(
                "the repositories the seat needs that still have no clone: {}",
                missing.join(", ")
            ));
        }
        let known: BTreeSet<&str> = self
            .needed()
            .into_iter()
            .filter_map(|id| self.rows.get(id).map(|r| r.directory.as_str()))
            .chain(self.instance.iter().map(String::as_str))
            .collect();
        let mut others: Vec<String> = std::fs::read_dir(&self.root)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().join(".git").exists())
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|name| !name.starts_with('.') && !known.contains(name.as_str()))
            .collect();
        others.sort();
        if !others.is_empty() {
            lines.push(format!(
                "the clones under the root that neither the seat's repositories nor `[instance] \
                 repos` names: {}",
                others.join(", ")
            ));
        }
        lines
    }
}
