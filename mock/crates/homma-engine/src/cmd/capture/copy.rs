//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The capture's own copy of a session's transcript.
//!
//! The harness's file can lose lines, its start most often, inside one
//! machine's life. So every run first brings a copy of its own current from
//! the live file and reads that: the copy's lines in their order, then each
//! complete line of the live file the copy does not hold yet. What the live
//! file lost is then read from the copy as if it had never been lost. The
//! harness's file is never written.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Deserialize;

use super::cut;

/// A transcript read through its copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Healed {
    /// The copy brought current: what a run reads.
    pub text:     String,
    /// The lines the copy holds that the live file lacks.
    pub restored: usize,
}

/// The one field two lines are told apart by.
#[derive(Deserialize)]
struct Id {
    uuid: Option<String>,
}

/// What makes two lines the same line: the `uuid` a line carries, read
/// through a cut write to the object that ends it, and else its text.
fn key(line: &str) -> String {
    let uuid = serde_json::from_str::<Id>(line)
        .ok()
        .and_then(|i| i.uuid)
        .or_else(|| {
            cut::ending(line).and_then(|e| e.object.get("uuid")?.as_str().map(str::to_string))
        });
    match uuid {
        Some(u) => format!("uuid {u}"),
        None => format!("text {line}"),
    }
}

/// The complete lines of `text`: a last line with no newline is still being
/// written.
fn complete(text: &str) -> impl Iterator<Item = &str> {
    text.rfind('\n')
        .map_or("", |i| &text[.. i])
        .split('\n')
        .filter(|l| !l.is_empty())
}

/// `copy` brought current from `live`.
///
/// The copy's lines first, in their order, then every complete line of `live`
/// the copy does not hold. Lines with the same key are counted, so a line
/// written twice stays twice.
pub fn heal(copy: &str, live: &str) -> Healed {
    let mut held: HashMap<String, usize> = HashMap::new();
    let mut text = String::new();
    for l in complete(copy) {
        *held.entry(key(l)).or_default() += 1;
        text.push_str(l);
        text.push('\n');
    }
    let mut lacked = held.clone();
    for l in complete(live) {
        let k = key(l);
        match lacked.get_mut(&k) {
            Some(n) if *n > 0 => *n -= 1,
            _ => {
                text.push_str(l);
                text.push('\n');
            },
        }
    }
    Healed {
        text,
        restored: lacked.values().sum(),
    }
}

/// Where the copy of `session` sits in `dir`.
pub fn path_of(dir: &Path, session: &str) -> PathBuf {
    dir.join(format!("{session}.jsonl"))
}

/// The copy of `session` in `dir`, brought current from `live` and written
/// back when it moved: whole, to a file beside it, renamed over it, so a run
/// that dies leaves the old copy.
pub fn keep(dir: &Path, session: &str, live: &str) -> Result<Healed> {
    let at = path_of(dir, session);
    let copy = match std::fs::read_to_string(&at) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e).with_context(|| format!("reading {}", at.display())),
    };
    let healed = heal(&copy, live);
    if healed.text != copy {
        std::fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
        let next = dir.join(format!("{session}.jsonl.next"));
        std::fs::write(&next, &healed.text)
            .with_context(|| format!("writing {}", next.display()))?;
        std::fs::rename(&next, &at).with_context(|| format!("writing {}", at.display()))?;
    }
    Ok(healed)
}
