//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The read of the wrappers homma wrote under a clone's `.claude/hooks/`, and
//! the regen's registrations built from it.
//!
//! What is homma's is decided by what homma wrote: every file it writes under
//! `.claude/hooks/` carries [`MANAGED_MARK`], and a registration of a wrapper
//! is a writable key of the wrapper's route only where the file it runs
//! carries it. A registration is in homma's namespace by its name, a hook
//! under `.claude/hooks/` named `<repo>--<rest>` with something on both sides,
//! whether or not its file is there. The regen gives the local file its
//! registrations and takes away each of homma's it wrote again or whose file
//! is gone; the sweep of the shared file takes away every one of homma's,
//! whichever member it names, and sets nothing there.

use std::fs;
use std::path::{Path, PathBuf};

use homma_api::ContainedPath;
use serde_json::{Map, Value};

use super::given::PlaceGiven;
use super::record::{Registration, take_then_add};
use super::route::Wrapper;
use super::{Registered, Writable};

/// The words every file homma writes under `.claude/hooks/` carries in a
/// comment near its top, and the only thing that makes such a file homma's. A
/// name decides nothing, since a hand-written hook can carry any name.
pub const MANAGED_MARK: &str = "by `homma agent regen`";

/// Whether the file at `path` carries [`MANAGED_MARK`] in a comment within its
/// first five lines. A file that cannot be read as text does not.
pub fn carries_the_mark(path: &Path) -> bool {
    fs::read_to_string(path).is_ok_and(|s| {
        s.lines()
            .take(5)
            .any(|l| l.starts_with('#') && l.contains(MANAGED_MARK))
    })
}

/// The file name `command` runs under `.claude/hooks/`, where it runs one.
fn wrapper_named(command: &str) -> Option<&str> {
    const DIR: &str = ".claude/hooks/";
    let at = command.find(DIR)? + DIR.len();
    let rest = &command[at ..];
    let end = rest
        .find(|c: char| c.is_whitespace() || c == '"' || c == '\'')
        .unwrap_or(rest.len());
    Some(&rest[.. end]).filter(|n| !n.is_empty() && !n.contains('/'))
}

/// The `<repo>` side of a name in homma's namespace, `<repo>--<rest>` with
/// something on both sides, where `name` is one.
fn namespace_of(name: &str) -> Option<&str> {
    let (repo, rest) = name.split_once("--")?;
    (!repo.is_empty() && !rest.is_empty()).then_some(repo)
}

/// Which registrations of homma's a run takes away.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Ours {
    /// At the local file: one whose wrapper is gone, or whose wrapper carries
    /// the mark and is of a `<repo>` side this run wrote again, so a
    /// registration of a wrapper that is still there and that this run did not
    /// write keeps running.
    Rewritten(Vec<String>),
    /// At the shared file: every one whose wrapper is gone or carries the
    /// mark, whichever member it names.
    Every,
}

/// The wrappers homma wrote, as read from a clone's `.claude/hooks/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wrappers {
    dir: PathBuf,
}

impl Wrappers {
    /// The wrappers in `dir`, a clone's `.claude/hooks/` proven under its root.
    pub fn read(dir: &ContainedPath) -> Self {
        Self {
            dir: dir.as_path().to_path_buf(),
        }
    }

    /// The registration of `command` on `event` under `matcher`, none where
    /// it is empty, as a writable key of the wrapper's route: only where the
    /// command runs a wrapper in homma's namespace whose file carries the
    /// mark, and none for any other.
    pub fn registration(
        &self,
        event: &str,
        matcher: &str,
        command: &str,
    ) -> Option<Writable<Wrapper>> {
        let name = wrapper_named(command)?;
        namespace_of(name)?;
        if !carries_the_mark(&self.dir.join(name)) {
            return None;
        }
        let matcher = Some(matcher.to_string()).filter(|m| !m.is_empty());
        let handler = serde_json::json!({ "type": "command", "command": command });
        let mut group = Map::new();
        if let Some(m) = &matcher {
            group.insert("matcher".into(), m.clone().into());
        }
        group.insert("hooks".into(), Value::Array(vec![handler]));
        Some(Writable::passed(Registered::new(
            Registration::new(event.to_string(), matcher, command.to_string()),
            Value::Object(group),
        )))
    }

    /// What the regen gives the local file: the registrations `given`, each
    /// of homma's whose wrapper is gone or of a `<repo>` side in `rewritten`
    /// taken away first, and nothing else of the file touched. The record of
    /// the file is no part of it.
    pub fn local(&self, given: Vec<Writable<Wrapper>>, rewritten: Vec<String>) -> PlaceGiven {
        PlaceGiven::of_regen(WrapperSet {
            wrappers: self.clone(),
            ours: Ours::Rewritten(rewritten),
            given,
        })
    }

    /// What the sweep of the shared file takes away: every registration of
    /// homma's, whichever member it names.
    pub fn shared(&self) -> SharedSweep {
        SharedSweep {
            wrappers: self.clone(),
        }
    }

    /// Whether the handler running `command` is homma's for `ours` to take
    /// away.
    fn claims(&self, ours: &Ours, command: &str) -> bool {
        let Some(name) = wrapper_named(command) else {
            return false;
        };
        let Some(repo) = namespace_of(name) else {
            return false;
        };
        let file = self.dir.join(name);
        if !file.exists() {
            return true;
        }
        carries_the_mark(&file)
            && match ours {
                Ours::Rewritten(rewritten) => rewritten.iter().any(|r| r == repo),
                Ours::Every => true,
            }
    }
}

/// The regen's registrations of the local file, and which of homma's it takes
/// away first.
#[derive(Debug, Clone, PartialEq)]
pub struct WrapperSet {
    wrappers: Wrappers,
    ours:     Ours,
    given:    Vec<Writable<Wrapper>>,
}

impl WrapperSet {
    /// Take each registration of homma's the set takes away out of `map`,
    /// then add each it gives.
    pub fn apply(&self, map: &mut Map<String, Value>) {
        let given: Vec<&Registered> = self.given.iter().map(Writable::key).collect();
        take_then_add(
            map,
            |_, _, command| self.wrappers.claims(&self.ours, command),
            &given,
        );
    }
}

/// What the sweep of the shared file takes away: every registration of
/// homma's. It sets nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedSweep {
    wrappers: Wrappers,
}

impl SharedSweep {
    /// Take each registration of homma's out of `map`, and set nothing.
    pub fn apply(&self, map: &mut Map<String, Value>) {
        take_then_add(
            map,
            |_, _, command| self.wrappers.claims(&Ours::Every, command),
            &[],
        );
    }
}
