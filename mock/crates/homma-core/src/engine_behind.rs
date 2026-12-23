//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! An engine whose pin has moved on: the lock holds one commit, and the launcher's last ask found
//! something newer of the pin.
//!
//! The launcher asks a remote once a day and keeps what it found in a record of its own, so it is
//! asked for it by `homma pin`, whose `key=value` lines are what it publishes. With the lock of
//! the pin there, that query is answered from the lock and the record and asks no remote, so the
//! lock is held against the pin, and against what the launcher told this engine, before the
//! launcher is started at all.
//!
//! The launcher library builds on unix only, so this module is built there alone.

use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;

use homma_api::layers::MANIFEST;
use renki::{Header, Locked, Reference};
use serde::Serialize;

use crate::config::pin::KEYS;

/// The lock's file, beside the manifest.
const LOCK: &str = "homma.lock";
/// The url an engine is of where the manifest names none. It is the launcher's to say, and a test holds
/// this equal to its own.
pub const DEFAULT_URL: &str = "https://github.com/orgrinrt/homma.git";
/// The launcher, as a shell finds it, and its query on the pin.
const PIN_QUERY: [&str; 2] = ["homma", "pin"];
/// The variable the launcher reads the workspace root in.
const ROOT: &str = "HOMMA_ROOT";

/// The variable rustup reads whether to fetch a toolchain that is asked for and not there. The query
/// asks the workspace's `rustc` for its version, and the workspace may name one.
const FETCHES: &str = "RUSTUP_AUTO_INSTALL";

/// What the launcher tells an engine of itself: the commit it runs and the url the commit is of.
/// An engine it did not start for a pin is told neither.
#[derive(Debug, Clone, Copy)]
pub struct Told<'a> {
    /// The commit.
    pub commit: &'a str,
    /// The url the pin resolved it against.
    pub url:    &'a str,
}

/// A pin with something newer than its lock holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Behind {
    /// The pin's form, in the launcher's word.
    pub form:   String,
    /// The pin's value.
    pub value:  String,
    /// The newest of the pin the launcher knows of: a branch's head, or a version.
    pub newest: String,
    /// What the lock holds in its place: a commit, or a version.
    pub holds:  String,
    /// When the launcher asked, in unix seconds.
    pub asked:  u64,
}

impl Behind {
    /// What the lines of the launcher's query say, for the engine at `commit`. `None` where nothing
    /// newer of the pin is known, or the answer is of another commit.
    fn of_answer(answer: &str, commit: &str) -> Option<Behind> {
        let field = |name: &str| {
            answer
                .lines()
                .filter_map(|line| line.split_once('='))
                .find_map(|(key, value)| (key == name && !value.is_empty()).then_some(value))
        };
        if field("commit") != Some(commit) {
            return None;
        }
        let (newest, holds) = match field("newer_head") {
            Some(head) => (head, commit),
            None => (field("newer_inside")?, field("version")?),
        };
        Some(Behind {
            form:   field("form")?.to_owned(),
            value:  field("value")?.to_owned(),
            newest: newest.to_owned(),
            holds:  holds.to_owned(),
            asked:  field("asked")?.parse().ok()?,
        })
    }

    /// The line on it.
    #[must_use]
    pub fn line(&self) -> String {
        format!(
            "this engine is behind its pin: the {} {} is at {}, {LOCK} holds {}; `homma pin \
             update` moves it",
            self.form,
            self.value,
            short(&self.newest),
            short(&self.holds)
        )
    }
}

/// A full commit by its first twelve digits, and any other text whole.
fn short(text: &str) -> &str {
    let commit = text.len() == 40 && text.bytes().all(|b| b.is_ascii_hexdigit());
    if commit { &text[.. 12] } else { text }
}

/// The pin the launcher runs and its url, where a layer that git tracks holds them: one of any other
/// layer follows its remote on every run and has no lock.
fn tracked_pin(manifest: &Path) -> Option<(Reference, String)> {
    let header = renki::with_manifest(manifest, |stack| Ok(Header::of_keys(&KEYS, &stack)))
        .ok()
        .filter(|header| !header.untracked)?;
    Some((
        header.pin?,
        header.url.unwrap_or_else(|| DEFAULT_URL.to_owned()),
    ))
}

/// Whether the lock beside `manifest` is of its pin and of the engine that was `told` its commit,
/// so that the launcher answers from it. The launcher reads one file of the directory, so a
/// manifest of another name says nothing of what it finds.
fn runs_from_its_lock(manifest: &Path, told: Told<'_>) -> bool {
    if manifest.file_name() != Some(OsStr::new(MANIFEST)) {
        return false;
    }
    let read = std::fs::read_to_string(manifest.with_file_name(LOCK));
    let Some(lock) = read.ok().and_then(|text| Locked::parse(&text).ok()) else {
        return false;
    };
    lock.commit == told.commit
        && lock.url == told.url
        && tracked_pin(manifest).is_some_and(|pin| pin == (lock.reference, lock.url))
}

/// What is newer of the pin of `manifest` than the engine that was `told` its commit, by the
/// launcher's last ask of the remote. Nothing here asks one. `answer` runs the launcher's query and
/// gives what it printed, or `None` where the launcher is not there, fails, or takes longer than the
/// caller waits, and nothing is known of the pin then. The query writes nothing, so it may be ended
/// at any moment.
#[must_use]
pub fn behind(
    manifest: &Path,
    told: Told<'_>,
    answer: impl FnOnce(&mut Command) -> Option<String>,
) -> Option<Behind> {
    if !runs_from_its_lock(manifest, told) {
        return None;
    }
    let root = std::path::absolute(manifest).ok()?;
    let root = root.parent()?;
    let [launcher, query] = PIN_QUERY;
    let mut asked = Command::new(launcher);
    asked
        .arg(query)
        .current_dir(root)
        .env(ROOT, root)
        .env(FETCHES, "0");
    Behind::of_answer(&answer(&mut asked)?, told.commit)
}
