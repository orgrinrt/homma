//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma capture --title <title> [--session <id|path>] [--since <instant>]
//! [--bears-on <path>]... [--into <dir>]`.
//!
//! Copies what the person said to an agent session, and every question put to
//! them with its options and their answer, out of the session's transcript and
//! into one capture file in the workspace's store. The words come out of the
//! transcript's structured fields as they are; the command writes the file and
//! leaves committing it to the caller.

use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use homma_core::Config;
use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde::Serialize;

use self::transcript::Transcript;
use crate::cli::OutputFormat;
use crate::output::{HumanRender, emit};

pub mod ask;
pub mod copy;
pub mod cut;
pub mod render;
pub mod store;
pub mod transcript;
pub mod typed;

#[cfg(test)]
mod tests;

/// What a run was asked for.
pub struct Ask<'a> {
    pub title:    &'a str,
    pub session:  Option<&'a str>,
    pub since:    Option<Timestamp>,
    pub bears_on: &'a [String],
    pub into:     Option<&'a Path>,
    /// The store from the manifest's `[paths]`, relative to the workspace root.
    pub store:    &'a Path,
    /// Where the capture keeps its copies of the transcripts, from the
    /// manifest's `[paths]`, relative to the workspace root.
    pub copies:   &'a Path,
    /// The session the command runs inside, as the harness names it.
    pub running:  Option<&'a str>,
}

/// What a run did.
#[derive(Debug, Serialize)]
pub struct CaptureReport {
    pub session: String,
    /// The file written, or none when the session held nothing new.
    pub written: Option<PathBuf>,
    pub said:    usize,
    pub asked:   usize,
    /// Where the run started from, when anything set a floor: the `uuid` of
    /// the last capture's final line, or else the `--since` instant.
    pub after:   Option<String>,
}

impl HumanRender for CaptureReport {
    fn render_human(&self, out: &mut dyn Write) -> std::io::Result<()> {
        match &self.written {
            Some(p) => {
                write!(
                    out,
                    "wrote {} ({} said, {} asked)",
                    p.display(),
                    self.said,
                    self.asked
                )
            },
            None => {
                match &self.after {
                    Some(a) => write!(out, "nothing in {} after {a}", self.session),
                    None => write!(out, "nothing in {}", self.session),
                }
            },
        }
    }
}

/// A capture made and not yet written.
#[derive(Debug)]
pub struct Made {
    pub name:  String,
    pub body:  String,
    pub said:  usize,
    pub asked: usize,
}

/// Where the harness keeps its project directories.
fn projects() -> Result<PathBuf> {
    let home = std::env::var_os("HOME")
        .ok_or_else(|| anyhow!("no HOME to find the transcripts under; name one with --session"))?;
    Ok(PathBuf::from(home).join(".claude/projects"))
}

/// The capture a run makes, before anything touches the disk.
///
/// Split from [`run`] so the whole path from transcript to file text is
/// tested without a home directory or a clock. Takes the events after `mark`
/// in the file, then those stamped after `ask.since`.
pub fn make(
    root: &Path,
    read: &Transcript,
    session: &str,
    mark: Option<&store::Mark>,
    ask: &Ask<'_>,
    zone: &TimeZone,
) -> Result<Option<Made>> {
    let slug = store::slug(ask.title)?;
    if let Some(b) = ask.bears_on.iter().find(|b| b.contains(['\n', '\r'])) {
        bail!("--bears-on {b:?} holds a line break, which would write a key of its own");
    }
    let events: Vec<_> = read
        .events
        .iter()
        .filter(|e| mark.is_none_or(|m| e.line > m.line))
        .filter(|e| ask.since.is_none_or(|s| e.at > s))
        .cloned()
        .collect();
    let Some(first) = events.first() else {
        return Ok(None);
    };
    let through = read.last.as_deref().ok_or_else(|| {
        anyhow!("no line of the transcript carries a `uuid` to mark where this capture ends")
    })?;
    let mut bears_on: Vec<String> = ask.bears_on.to_vec();
    let words: Vec<&str> = events.iter().flat_map(|e| e.words()).collect();
    for p in store::mentioned(root, &words) {
        if !bears_on.contains(&p) {
            bears_on.push(p);
        }
    }
    let name = render::file_name(first.at, zone, &slug);
    let body = render::render(&render::Capture {
        title: ask.title,
        session,
        through,
        events: &events,
        bears_on: &bears_on,
        zone,
    });
    let said = events
        .iter()
        .filter(|e| matches!(e.what, transcript::Happened::Said(_)))
        .count();
    Ok(Some(Made {
        name,
        body,
        said,
        asked: events.len() - said,
    }))
}

/// Say on stderr the warnings of `these` this session's runs have not said.
fn say(kept: &copy::Kept, these: Vec<String>) -> Result<()> {
    for w in kept.unsaid(these)? {
        eprintln!("warning: {w}");
    }
    Ok(())
}

/// One run. `denied` is where homma never writes, which the store is checked
/// against before anything is written.
pub fn run(
    cfg: &Config,
    ask: &Ask<'_>,
    denied: &homma_api::Denied,
    format: OutputFormat,
) -> Result<()> {
    let root = cfg.workspace.path.as_path();
    // A transcript named by path needs no home to be found under.
    let path = match ask.session {
        Some(s) if Path::new(s).is_file() => PathBuf::from(s),
        _ => {
            let real = root
                .canonicalize()
                .with_context(|| format!("resolving {}", root.display()))?;
            store::transcript(&projects()?, &store::escaped(&real), store::Which {
                named:   ask.session,
                running: ask.running,
            })?
        },
    };
    let session = store::session_of(&path)?;
    let dir = ask
        .into
        .map(Path::to_path_buf)
        .unwrap_or_else(|| root.join(ask.store));
    let at = homma_api::AbsPath::new(std::path::absolute(&dir).unwrap_or_else(|_| dir.clone()))
        .map_err(|e| anyhow!("{e}"))?;
    denied.check(&at, "the capture store")?;
    let copies = root.join(ask.copies);
    let kept =
        homma_api::AbsPath::new(std::path::absolute(&copies).unwrap_or_else(|_| copies.clone()))
            .map_err(|e| anyhow!("{e}"))?;
    denied.check(&kept, "the capture's copies of the transcripts")?;
    // The copy is taken under its lock, held to the end of the run, and
    // brought current before anything is decided from the transcript; it is
    // what is read.
    let kept = copy::Kept::take(&copies, &session, copy::LOCK_WAIT)?;
    let live =
        std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let healed = kept.heal(&live)?;
    let the_copy = copy::path_of(&copies, &session);
    let mut warnings = Vec::new();
    if healed.restored > 0 {
        let lines = if healed.restored == 1 { "line" } else { "lines" };
        warnings.push(format!(
            "the transcript lacks {} {lines} its copy holds, at {}; read from the copy",
            healed.restored,
            the_copy.display()
        ));
    }
    let mut read = transcript::read(&healed.text)?;
    // A line read as the object that ends it lost the bytes before it, a line
    // with nothing to read was dropped whole, and a tool result's question is
    // nowhere. Each is a line of the copy, named by the copy's path, and is
    // said before anything else can stop the run.
    let at_line = |w: String| format!("{}: {w}", the_copy.display());
    warnings.extend(read.recovered.iter().map(|r| at_line(r.to_string())));
    warnings.extend(read.dropped.iter().map(|d| at_line(d.to_string())));
    warnings.extend(read.unasked.iter().map(|u| at_line(u.to_string())));
    say(&kept, warnings)?;
    // What a tool typed into the terminal is the tool's, not the person's.
    read.events = typed::without(std::mem::take(&mut read.events), &typed::read(&path)?);
    let store::Scan {
        mark,
        passed,
    } = store::scan(&dir, &session, &read)?;
    // Captures of this session the cut file lacks the end of are passed over,
    // and a message the harness wrote twice across the cut can come out again.
    if passed > 0 {
        say(&kept, vec![format!(
            "{passed} earlier capture(s) of this session end before the transcript's cut and \
             were passed over; a message written twice across the cut may have been taken again"
        )])?;
    }
    let made = make(
        root,
        &read,
        &session,
        mark.as_ref(),
        ask,
        &TimeZone::system(),
    )?;
    let after = match (&mark, ask.since) {
        (Some(m), _) => Some(m.uuid.clone()),
        (None, Some(s)) => Some(s.to_string()),
        (None, None) => None,
    };
    let report = match made {
        None => {
            CaptureReport {
                session,
                written: None,
                said: 0,
                asked: 0,
                after,
            }
        },
        Some(Made {
            name,
            body,
            said,
            asked,
        }) => {
            std::fs::create_dir_all(&dir).with_context(|| format!("making {}", dir.display()))?;
            let file = dir.join(name);
            let mut f = match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&file)
            {
                Ok(f) => f,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    bail!(
                        "{} is already there, and a capture is never written over",
                        file.display()
                    )
                },
                Err(e) => return Err(e).with_context(|| format!("writing {}", file.display())),
            };
            f.write_all(body.as_bytes())
                .with_context(|| format!("writing {}", file.display()))?;
            CaptureReport {
                session,
                written: Some(file),
                said,
                asked,
                after,
            }
        },
    };
    emit(&report, format)?;
    Ok(())
}
