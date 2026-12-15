//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What the nudges remember of a session, and the log of what they did.
//!
//! Both sit under `homma/` in the workspace's git directory, or for a workspace
//! in no repository under a key of it in homma's state root: one record per
//! agent of a session at `nudges/<session>.json` or `nudges/<session>.<agent>.json`,
//! and one log at `nudges.log`. Neither is
//! tracked. A record that cannot be read is a log line and an empty record, so
//! the call goes on as if nothing were remembered.

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};

/// The record a session's id does not name, for a payload carrying none.
const NO_SESSION: &str = "no-session";

/// A call a row stopped.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Stopped {
    pub at:      u64,
    pub tool:    String,
    pub text:    String,
    pub payload: serde_json::Value,
}

/// A stop answered, and the call it lets through.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Answered {
    pub at:   u64,
    pub text: String,
}

/// What one row remembers of the session.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct RowState {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub said:     Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stopped:  Option<Stopped>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answered: Option<Answered>,
}

/// What every row remembers of one session, by row name.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Record {
    #[serde(default)]
    pub rows: BTreeMap<String, RowState>,
}

/// Where the records and the log are.
#[derive(Debug, Clone)]
pub(crate) struct Store {
    dir: PathBuf,
}

/// One line of the log.
#[derive(Debug, serde::Serialize)]
pub(crate) struct Entry<'a> {
    pub at:      u64,
    pub session: &'a str,
    pub row:     &'a str,
    pub what:    &'a str,
    pub call:    &'a str,
    #[serde(skip_serializing_if = "str::is_empty")]
    pub reason:  &'a str,
}

impl Store {
    /// The store at `dir`, which is `homma/nudges` in the workspace's git
    /// directory or `nudges/<key>` in the state root; the log is `dir` with
    /// `.log` beside it.
    pub(crate) const fn at(dir: PathBuf) -> Store {
        Store {
            dir,
        }
    }

    /// The store of the workspace at `root`: `homma/nudges` in its git
    /// directory, else, where git answers that the root is in no repository,
    /// `nudges/<key>` under homma's state root, the key the digest of the
    /// root's path, since every workspace on the machine shares that root.
    ///
    /// # Errors
    /// git's words where it fails otherwise, and both reasons where the state
    /// root cannot be had either.
    pub(crate) fn of_workspace(root: &Path) -> Result<Store, String> {
        let git = match crate::cmd::util::homma_dir(root, "nudges") {
            Ok(d) => return Ok(Store::at(d)),
            Err(why) if crate::cmd::util::no_repository(&why) => why,
            Err(why) => return Err(format!("git did not answer for the workspace: {why}")),
        };
        let path = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
        let key = blake3::hash(path.as_os_str().as_encoded_bytes()).to_hex();
        state_root()
            .map(|state| Store::at(state.join("nudges").join(key.as_str())))
            .map_err(|state| format!("no git directory ({git}), and no state directory ({state})"))
    }

    /// The record of one agent of a session: `<session>.json` for the agent the
    /// session started with, `<session>.<agent>.json` for one working within it.
    /// A `.` is never left in either part, so no two pairs share a file.
    fn record_path(&self, session: &str, agent: &str) -> PathBuf {
        let name = plain(session);
        let name = if name.is_empty() { NO_SESSION.to_string() } else { name };
        if agent.is_empty() {
            return self.dir.join(format!("{name}.json"));
        }
        self.dir.join(format!("{name}.{}.json", plain(agent)))
    }

    pub(crate) fn log_path(&self) -> PathBuf {
        self.dir.with_extension("log")
    }

    /// The session's record; an absent one is empty, and one that does not
    /// read is empty with the reason.
    pub(crate) fn load(&self, session: &str, agent: &str) -> (Record, Option<String>) {
        let path = self.record_path(session, agent);
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                match serde_json::from_str(&text) {
                    Ok(r) => (r, None),
                    Err(e) => (Record::default(), Some(format!("{}: {e}", path.display()))),
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Record::default(), None),
            Err(e) => (Record::default(), Some(format!("{}: {e}", path.display()))),
        }
    }

    /// Keep the session's record.
    pub(crate) fn keep(&self, session: &str, agent: &str, record: &Record) -> Result<(), String> {
        let path = self.record_path(session, agent);
        let text = serde_json::to_string(record).map_err(|e| e.to_string())?;
        write_whole(&path, &text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// Add one line to the log. A log that cannot be written loses the line.
    pub(crate) fn log(&self, entry: &Entry<'_>) {
        let Ok(line) = serde_json::to_string(entry) else {
            return;
        };
        let path = self.log_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            let _ = writeln!(f, "{line}");
        }
    }
}

#[cfg(unix)]
fn state_root() -> Result<PathBuf, String> {
    crate::cmd::dirs::root::<renki_dirs::State>()
}

#[cfg(not(unix))]
fn state_root() -> Result<PathBuf, String> {
    Err("homma resolves no state root on this platform".to_string())
}

/// Write `text` to `path` through a file beside it, so a reader never sees half.
fn write_whole(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(format!(".{}.tmp", std::process::id()));
    let tmp = PathBuf::from(tmp);
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)
}

/// `text` with every character but ASCII letters, digits, `-` and `_` made `_`.
fn plain(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect()
}
