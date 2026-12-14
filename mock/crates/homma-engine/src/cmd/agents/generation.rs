//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The generation of the agent files of a tree by class, run by `homma agents render` and, as one
//! step, by a start.
//!
//! Each file is written by the replacing write of a root under the lock of the agents directory,
//! only where its bytes differ. The tree's generation record holds what was seen and written, so a
//! run where every entry and listing is as recorded reads, renders and writes nothing, one where
//! a template or a file written changed makes that file again, and one where anything else moved,
//! the engine's revision, a row file, a layer or a listing, makes every file again and compares it.
//! A file the record holds as written by the generation, whose bytes are still the bytes recorded
//! and that no class names any more, is taken away; any other is reported and left. A record that
//! does not read is begun afresh as a removed one is, and said.

use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result};
use homma_api::{AbsPath, Denied, Root};
use homma_org::agents::{
    Digest,
    Facets,
    Persona,
    Personas,
    Record,
    Revision,
    Stat,
    Written,
    key,
    listing,
};
use homma_org::seats::Rows;

use crate::files::Lock;

/// How long a run waits for another to finish with the agents directory.
const WAIT: Duration = Duration::from_secs(60);

/// Where the generation reads, writes and records.
pub(crate) struct Where<'a> {
    /// The tree's root, which every file lies under.
    pub root:   &'a Path,
    /// The agent corpus's directory.
    pub corpus: &'a Path,
    /// The agents directory the files are written into.
    pub dst:    &'a Path,
    /// The generation record's file, in the tree's git directory; none where the tree is no git
    /// work tree, which keeps no record: every run makes every file again and takes none away.
    pub record: Option<&'a Path>,
    /// What a root refuses to write under.
    pub denied: &'a Denied,
    /// The files the run is given: the classes the bound seat may dispatch and its main thread's
    /// facet, none for a session with no binding.
    pub given:  &'a Facets,
}

/// What a full run reads first, given by the caller: the rows, which name every file before any
/// template is opened.
pub(crate) struct Loaded {
    /// The rows of the classes.
    pub rows: Rows,
    /// The files read to know which files there are: the manifest, its layers and the row files.
    pub read: Vec<PathBuf>,
}

/// What a full run reads once git has been asked of every path, given by the caller: the templates
/// and what the check of a persona against an identity reads.
pub(crate) struct Gathered {
    /// The templates of the corpus, none where its directory is absent.
    pub corpus:     Personas,
    /// The directories whose entries decide which files there are.
    pub dirs:       Vec<PathBuf>,
    /// The names of the identities, whose definitions share the agents directory.
    pub identities: Vec<String>,
}

/// What a run did.
#[derive(Debug, Default)]
pub(crate) struct Report {
    /// Whether every file was made again: no record, or one that something moved under.
    pub full:      bool,
    /// The files rendered, by name.
    pub made:      Vec<String>,
    /// The files written, which a render gave other bytes than the file held.
    pub written:   Vec<String>,
    /// The files taken away: the record held them, and no class names them any more.
    pub removed:   Vec<String>,
    /// Every file a class gives, by name.
    pub files:     Vec<String>,
    /// The templates no class names, not generated.
    pub unnamed:   Vec<String>,
    /// The files in the agents directory that no class gives and that were left.
    pub unclaimed: Vec<String>,
    /// The agents directory was made by this run, which a session's host lists only after a
    /// restart.
    pub created:   bool,
    /// The record did not read, by its path and cause: the run began it afresh.
    pub unread:    Option<String>,
}

/// The file of `name` in the agents directory.
fn file_of(dst: &Path, name: &str) -> PathBuf {
    dst.join(format!("{name}.md"))
}

/// Whether the file of `held` as it is now differs from the record: its entry, or the bytes
/// where it may have changed within the tick of the record's write.
fn moved(path: &Path, held: &Stat, at: &Stat, digest_held: Option<&Digest>) -> bool {
    let Some(now) = Stat::of(path) else {
        return true;
    };
    if now != *held {
        return true;
    }
    match digest_held {
        Some(want) if now.not_older_than(at) => {
            std::fs::read(path).map_or(true, |bytes| Digest::of(&bytes) != *want)
        },
        Some(_) => false,
        None => now.not_older_than(at),
    }
}

/// Whether anything every file rests on is not as the record holds it.
fn global_moved(at: &Where, record: &Record, written_at: &Stat) -> bool {
    if record.engine != Revision::of(crate::cli::VERSION) || record.given.as_ref() != Some(at.given)
    {
        return true;
    }
    let read_moved = record
        .read
        .iter()
        .any(|(k, held)| moved(&at.root.join(k), held, written_at, None));
    read_moved
        || record
            .listings
            .iter()
            .any(|(k, names)| listing(&at.root.join(k)) != *names)
}

/// Generate the agent files of the tree: only what moved, or every file where the record is not
/// there or something every file rests on moved. `load` reads the rows and `gather` the templates
/// and the identities; both are called only for a full run, `load` first, then git is asked of
/// every path the rows and the record name, then `gather`.
///
/// # Errors
/// A template or a row does not read, a template does not render, two classes name one template, a
/// class names one that is not authored, or a write is refused. A record that does not read is no
/// error: [`Report::unread`] says it.
pub(crate) fn generate(
    at: &Where,
    load: impl FnOnce() -> Result<Loaded>,
    gather: impl FnOnce() -> Result<Gathered>,
    write: bool,
) -> Result<Report> {
    // A record that does not read is taken as no record: the run begins it afresh, takes nothing
    // away and names each file it cannot tell is homma's, as after the record is removed.
    // One that cannot be read at all, a directory in its place among them, is an error, said as
    // what it is.
    let (old, unread) = match at.record.map(Record::read).transpose() {
        Ok(old) => (old.flatten(), None),
        Err(why) if why.is_text() => (None, Some(why.to_string())),
        Err(why) => return Err(why.into()),
    };
    let written_at = old.as_ref().and(at.record).and_then(Stat::of);
    let mut dirty: Vec<String> = Vec::new();
    let full = match (&old, &written_at) {
        (Some(record), Some(written_at)) => {
            if global_moved(at, record, written_at) {
                true
            } else {
                for (name, w) in &record.written {
                    let template = record.templates.get(&w.template);
                    let template_moved = template.is_none_or(|t| {
                        moved(
                            &Persona::path_of(at.corpus, &w.template),
                            t,
                            written_at,
                            None,
                        )
                    });
                    if template_moved
                        || moved(&file_of(at.dst, name), &w.stat, written_at, Some(&w.digest))
                    {
                        dirty.push(name.clone());
                    }
                }
                false
            }
        },
        _ => true,
    };
    if full {
        return full_run(at, old, load, gather, write).map(|report| {
            Report {
                unread,
                ..report
            }
        });
    }
    let Some(mut record) = old else {
        return full_run(at, None, load, gather, write);
    };
    ask(at, record.written.keys().map(String::as_str))?;
    let mut report = Report {
        files: record.written.keys().cloned().collect(),
        ..Report::default()
    };
    let mut changed = false;
    if dirty.is_empty() {
        // A stat that moved while its bytes did not is no reason to read more, only to record it.
        return Ok(report);
    }
    // A run that only asks has asked, and writes and renders nothing.
    if !write {
        return Ok(report);
    }
    let root = tree_root(at)?;
    let _held = lock(at, &root)?;
    for name in dirty {
        let template = record.written[&name].template.clone();
        let persona = Persona::read(&Persona::path_of(at.corpus, &template), &template)
            .with_context(|| format!("reading the template of {name}.md"))?;
        let text = persona.rendered()?;
        report.made.push(name.clone());
        let path = file_of(at.dst, &name);
        if std::fs::read(&path).ok().as_deref() != Some(text.as_bytes()) {
            put(&root, &path, &text)?;
            report.written.push(name.clone());
        }
        let Some(stat) = Stat::of(&path) else {
            continue;
        };
        record.written.insert(name, Written {
            template: template.clone(),
            stat,
            digest: Digest::of(text.as_bytes()),
        });
        if let Some(t) = Stat::of(&Persona::path_of(at.corpus, &template)) {
            record.templates.insert(template, t);
        }
        changed = true;
    }
    if let (true, Some(path)) = (changed, at.record) {
        record.write(path, at.denied)?;
    }
    Ok(report)
}

/// The run that makes every file again and compares it with what is there.
fn full_run(
    at: &Where,
    old: Option<Record>,
    load: impl FnOnce() -> Result<Loaded>,
    gather: impl FnOnce() -> Result<Gathered>,
    write: bool,
) -> Result<Report> {
    let Loaded {
        rows,
        read,
    } = load()?;
    // Git is asked of every file name the rows give and of every one the record holds before any
    // template is opened or any identity compared, so a template that does not read, or a class that
    // names none, leaves a path git does not ignore refused first: the names are known from the
    // rows alone.
    let recorded = old
        .iter()
        .flat_map(|r| r.written.keys().map(String::as_str));
    let named: Vec<&str> = at.given.templates(&rows).into_iter().collect();
    if !named.is_empty() || recorded.clone().next().is_some() {
        ask(at, named.iter().copied().chain(recorded))?;
    }
    // A tree with no corpus directory has no template, so a class naming one is refused below.
    let Gathered {
        corpus,
        dirs,
        identities,
    } = gather()?;
    let (files, unnamed) = corpus
        .files_of(&rows, at.given)
        .with_context(|| format!("generating the agent files into {}", at.dst.display()))?;
    let mut report = Report {
        full: true,
        made: files.iter().map(|(n, _)| n.clone()).collect(),
        files: files.iter().map(|(n, _)| n.clone()).collect(),
        unnamed,
        ..Report::default()
    };
    // A run that only asks has asked, and makes and writes nothing.
    if !write {
        return Ok(report);
    }
    let root = tree_root(at)?;
    report.created = !files.is_empty() && !at.dst.is_dir();
    let _held = (!files.is_empty() || at.dst.is_dir())
        .then(|| lock(at, &root))
        .transpose()?;
    let mut record = Record {
        engine: Revision::of(crate::cli::VERSION),
        given: Some(at.given.clone()),
        ..Record::default()
    };
    for (name, text) in &files {
        let path = file_of(at.dst, name);
        if std::fs::read(&path).ok().as_deref() != Some(text.as_bytes()) {
            put(&root, &path, text)?;
            report.written.push(name.clone());
        }
    }
    // What the record held as written by the generation and no class names any more is taken
    // away where its bytes are still the bytes recorded; any other is left, and reported below.
    for (name, w) in old.iter().flat_map(|r| r.written.iter()) {
        if files.iter().any(|(n, _)| n == name) {
            continue;
        }
        let path = file_of(at.dst, name);
        let same = std::fs::read(&path).is_ok_and(|b| Digest::of(&b) == w.digest);
        if same {
            let proven = root.contain(&AbsPath::new(&path)?)?;
            root.remove_file(&proven)
                .with_context(|| format!("taking away {}", path.display()))?;
            report.removed.push(name.clone());
        }
    }
    let mut unclaimed = corpus.unclaimed_of(&rows, at.dst, at.given)?;
    unclaimed.retain(|name| !identities.contains(name));
    report.unclaimed = unclaimed;
    for path in &read {
        if let Some(stat) = Stat::of(path) {
            record.read.insert(key(at.root, path), stat);
        }
    }
    for (name, text) in &files {
        let template = Persona::path_of(at.corpus, name);
        if let (Some(t), Some(stat)) = (Stat::of(&template), Stat::of(&file_of(at.dst, name))) {
            record.templates.insert(name.clone(), t);
            record.written.insert(name.clone(), Written {
                template: name.clone(),
                stat,
                digest: Digest::of(text.as_bytes()),
            });
        }
    }
    // The listings are taken last, so the agents directory's own lists the files just written.
    for dir in &dirs {
        record.listings.insert(key(at.root, dir), listing(dir));
    }
    // Written whether or not it differs from the one read: a file left in doubt by the tick of
    // the earlier write is settled by a write that is later than it.
    if let Some(path) = at.record {
        record.write(path, at.denied)?;
    }
    Ok(report)
}

/// Ask git of the agents directory and of each file `names` gives in it, which the generation
/// would create or change or holds as written, and refuse one git does not ignore. A directory
/// outside the tree is no path of it, and nothing is asked of it.
fn ask<'a>(at: &Where, names: impl Iterator<Item = &'a str>) -> Result<()> {
    let Ok(dir) = at.dst.strip_prefix(at.root) else {
        return Ok(());
    };
    let dir = dir.to_string_lossy();
    let mut paths = vec![format!("{dir}/")];
    paths.extend(names.map(|n| format!("{dir}/{n}.md")));
    let asked: Vec<&str> = paths.iter().map(String::as_str).collect();
    crate::cmd::ignored::require(at.root, &asked)
}

/// The root over the tree every write is proven under.
fn tree_root(at: &Where) -> Result<Root> {
    let tree = AbsPath::new(std::path::absolute(at.root)?)?;
    Ok(Root::new(&tree, at.denied.clone().permitting(&tree))?)
}

/// The lock of the agents directory, made where it is not there, held until it is dropped.
fn lock(at: &Where, root: &Root) -> Result<Lock> {
    Lock::on_dir(at.dst, WAIT, "agent file generation", || {
        let dir = AbsPath::new(std::path::absolute(at.dst)?)?;
        root.create_dir_all(&root.contain(&dir)?)?;
        Ok(())
    })
}

/// Replace the file at `path` by the replacing write of `root`.
fn put(root: &Root, path: &Path, text: &str) -> Result<()> {
    let proven = root.contain(&AbsPath::new(std::path::absolute(path)?)?)?;
    root.write(&proven, text)
        .with_context(|| format!("writing {}", path.display()))
}
