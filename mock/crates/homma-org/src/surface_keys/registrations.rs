//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The read of the wrappers homma wrote under a clone's `.claude/hooks/`, and
//! the regen's registrations built from it.
//!
//! What is homma's is decided by what homma wrote: every file it writes under
//! `.claude/hooks/` carries [`MANAGED_MARK`], and a registration of a wrapper
//! is a writable key of the wrapper's route only where it is read from such a
//! file, one of the lines of [`REGISTERED`] the wrapper carries for each way
//! it is registered; no registration is built from a text a caller hands in. A registration is in homma's namespace by its name, a hook
//! under `.claude/hooks/` named `<repo>--<rest>` with something on both sides,
//! whether or not its file is there. The regen gives the local file its
//! registrations and takes away each of homma's it wrote again or whose file
//! is gone; the sweep of the shared file takes away every one of homma's,
//! whichever member it names, and sets nothing there.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use homma_api::{ContainedPath, Handler};
use serde_json::{Map, Value};

use super::given::PlaceGiven;
use super::registered::{Registration, held_otherwise, take_then_add};
use super::route::Wrapper;
use super::{Guarded, Registered, Word, Writable};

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

/// The words that start each line a wrapper homma writes carries for one way
/// it is registered, followed by the registration's event, matcher, arguments
/// and handler fields as one JSON object.
pub const REGISTERED: &str = "# registered by homma: ";

/// One way a wrapper is registered, as its line carries it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Carried {
    event:   String,
    #[serde(default)]
    matcher: String,
    #[serde(default)]
    args:    String,
    #[serde(default)]
    handler: Handler,
}

/// The line a wrapper homma writes carries for one way it is registered: on
/// `event`, under `matcher`, none where it is empty, with `args`, whatever
/// followed the hook's path on the command it wraps, after the wrapper's own,
/// and the host's handler fields `handler`, of which a wrapper given none says
/// nothing.
pub fn registered_line(event: &str, matcher: &str, args: &str, handler: &Handler) -> String {
    let mut carried = serde_json::json!({ "event": event, "matcher": matcher, "args": args });
    if !handler.is_empty() {
        carried["handler"] = serde_json::json!(handler);
    }
    format!("{REGISTERED}{carried}")
}

/// The command that runs the wrapper `name` under the clone's
/// `.claude/hooks/`, through the host's project-root placeholder, so a
/// registration stays right where the clone is moved or copied. `variable` is the host's variable
/// of the project directory, `[start] project_variable`, which is written here and nowhere else.
pub fn wrapper_command(variable: &str, name: &str) -> String {
    format!("\"${{{variable}}}\"/.claude/hooks/{name}")
}

/// The directory of a project's hooks, under its root.
const HOOKS_DIR: &str = ".claude/hooks/";

/// The file name `command` runs under `.claude/hooks/`, where it runs one.
fn wrapper_named(command: &str) -> Option<&str> {
    let at = command.find(HOOKS_DIR)? + HOOKS_DIR.len();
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
    dir:      PathBuf,
    variable: String,
}

impl Wrappers {
    /// The wrappers in `dir`, a clone's `.claude/hooks/` proven under its root, whose commands
    /// name the host's project variable `variable`.
    pub fn read(dir: &ContainedPath, variable: &str) -> Self {
        Self {
            dir:      dir.as_path().to_path_buf(),
            variable: variable.to_string(),
        }
    }

    /// The registrations the wrappers of each `<repo>` side `of` takes carry,
    /// in the order of their names, each as a writable key of the wrapper's
    /// route: only a file in homma's namespace that carries the mark is read,
    /// and each of its lines of [`REGISTERED`] gives one registration, its
    /// command the wrapper's with the line's arguments after it, and its
    /// handler fields the line's.
    fn carried(&self, of: impl Fn(&str) -> bool) -> Vec<Writable<Wrapper>> {
        let Ok(dir) = fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut names: Vec<String> = dir
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| namespace_of(n).is_some_and(&of))
            .collect();
        names.sort();
        let mut given = Vec::new();
        for name in names {
            let file = self.dir.join(&name);
            if !file.is_file() || !carries_the_mark(&file) {
                continue;
            }
            let Ok(text) = fs::read_to_string(&file) else {
                continue;
            };
            for line in text.lines() {
                let Some(carried) = line
                    .strip_prefix(REGISTERED)
                    .and_then(|json| serde_json::from_str::<Carried>(json).ok())
                else {
                    continue;
                };
                let base = wrapper_command(&self.variable, &name);
                let command =
                    if carried.args.is_empty() { base } else { format!("{base} {}", carried.args) };
                let matcher = Some(carried.matcher).filter(|m| !m.is_empty());
                given.push(Guarded::pass_registration(Registered::new(
                    Registration::new(carried.event, matcher, command),
                    &carried.handler,
                )));
            }
        }
        given
    }

    /// What the regen gives the local file: the registrations the wrappers
    /// of each `<repo>` side in `rewritten` carry, each of homma's whose
    /// wrapper is gone or of such a side taken away first, and nothing else
    /// of the file touched. The record of the file is no part of it.
    pub fn local(&self, rewritten: Vec<String>) -> PlaceGiven {
        PlaceGiven::of_regen(WrapperSet {
            given:    self.carried(|side| rewritten.iter().any(|s| s == side)),
            wrappers: self.clone(),
            ours:     Ours::Rewritten(rewritten),
        })
    }

    /// How the local file's hooks `map` hold the registrations every wrapper
    /// carries otherwise than its lines give them, each word once: `missing`
    /// where one is not there, `differs` where its handler is not the line's
    /// in every field, and `stale` where one of homma's stands that no wrapper
    /// carries, its wrapper gone or registered another way.
    pub fn held_otherwise(&self, map: &Map<String, Value>) -> BTreeSet<Word> {
        let given = self.carried(|_| true);
        let given: Vec<&Registered> = given.iter().map(Writable::key).collect();
        let mut otherwise = held_otherwise(map, &given);
        let carried = |r: &Registration| given.iter().any(|g| g.registration() == r);
        if !self.ours_in(map).iter().all(carried) {
            otherwise.insert(Word::Stale);
        }
        otherwise
    }

    /// Every registration of homma's in `map`, which is left as it is.
    fn ours_in(&self, map: &Map<String, Value>) -> Vec<Registration> {
        let found = std::cell::RefCell::new(Vec::new());
        let mut held = map.clone();
        take_then_add(
            &mut held,
            |event, matcher, command| {
                if self.claims(&Ours::Every, command) {
                    found.borrow_mut().push(Registration::new(
                        event.to_string(),
                        matcher.map(str::to_string),
                        command.to_string(),
                    ));
                }
                // Nothing is taken: the copy is dropped, and only what was found is kept.
                false
            },
            &[],
        );
        found.into_inner()
    }

    /// What the sweep of the shared file takes away: every registration of
    /// homma's, whichever member it names.
    pub fn shared(&self) -> SharedSweep {
        SharedSweep {
            wrappers: self.clone(),
        }
    }

    /// The shared `.claude/settings.json` of the clone the wrappers were read
    /// in, which the writer takes only for the sweep.
    pub const fn shared_file(&self) -> SharedFile {
        SharedFile(())
    }

    /// Whether `command` names its file in this clone's hooks and in no other
    /// directory of that name, a person's own home among them: by the host's
    /// variable of the project, by the clone's own path, or from the directory
    /// the host runs a hook in.
    fn of_this_clone(&self, command: &str) -> bool {
        let command = command.replace(['"', '\''], "");
        let Some((before, _)) = command.split_once(HOOKS_DIR) else {
            return false;
        };
        let from_here = before.strip_suffix("./").unwrap_or(before);
        let clone = self.dir.parent().and_then(Path::parent);
        let named = [
            Some(format!("${{{}}}/", self.variable)),
            Some(format!("${}/", self.variable)),
            clone.map(|clone| format!("{}/", clone.display())),
        ];
        from_here.is_empty()
            || from_here.ends_with(char::is_whitespace)
            || named.into_iter().flatten().any(|to| before.ends_with(&to))
    }

    /// Whether the handler running `command` is homma's for `ours` to take
    /// away.
    fn claims(&self, ours: &Ours, command: &str) -> bool {
        if !self.of_this_clone(command) {
            return false;
        }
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

/// The shared `.claude/settings.json` a clone tracks, written by hand. It is no
/// place of a surface key, and nothing outside this crate builds it but the read
/// of the wrappers the regen makes: the writer takes it only for the sweep,
/// which takes homma's registrations out of it and sets nothing there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SharedFile(());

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
    /// The event and the command of each registration of homma's in `map`, which the sweep takes
    /// out: what a run that does not sweep names. `map` is left as it is.
    pub fn found(&self, map: &Map<String, Value>) -> Vec<(String, String)> {
        self.wrappers
            .ours_in(map)
            .into_iter()
            .map(|r| (r.event().to_string(), r.command().to_string()))
            .collect()
    }

    /// Take each registration of homma's out of `map`, and set nothing.
    pub fn apply(&self, map: &mut Map<String, Value>) {
        take_then_add(
            map,
            |_, _, command| self.wrappers.claims(&Ours::Every, command),
            &[],
        );
    }
}
