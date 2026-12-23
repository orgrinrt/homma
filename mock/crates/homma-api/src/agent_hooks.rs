//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The agent hooks table: what a workspace declares for the agent host, one
//! array per host event, under `[agent.hooks]` in `homma.toml`. No I/O;
//! `homma-engine` writes a wrapper per row and registers it.
//!
//! The git hooks table in [`crate::hooks`] is the other kind of hook and
//! shares nothing with this one but the manifest.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Component, Path};

use crate::agent_nudges::Nudges;

/// The events the agent host runs a hook for, by the names it gives them. A
/// table naming anything else is refused when it loads.
pub const AGENT_EVENTS: &[&str] = &[
    "SessionStart",
    "Setup",
    "UserPromptSubmit",
    "UserPromptExpansion",
    "PreToolUse",
    "PermissionRequest",
    "PermissionDenied",
    "PostToolUse",
    "PostToolUseFailure",
    "PostToolBatch",
    "Notification",
    "MessageDisplay",
    "SubagentStart",
    "SubagentStop",
    "TaskCreated",
    "TaskCompleted",
    "Stop",
    "StopFailure",
    "TeammateIdle",
    "InstructionsLoaded",
    "ConfigChange",
    "CwdChanged",
    "DirectoryAdded",
    "FileChanged",
    "WorktreeCreate",
    "WorktreeRemove",
    "PreCompact",
    "PostCompact",
    "PreModelSwitch",
    "PostModelSwitch",
    "Elicitation",
    "ElicitationResult",
    "SessionEnd",
];

/// The matcher a row gets when it names none, which the host reads as every
/// tool, and ignores on an event that has no tools to match.
pub const EVERY_TOOL: &str = "*";

/// Where a row is registered.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    serde::Serialize,
    serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum HookPlace {
    /// The local settings of the clone, through a wrapper narrowed by
    /// `repos`.
    #[default]
    Project,
    /// The user settings, with no wrapper, for a hook every session of the
    /// seat runs whichever repository it opens in.
    User,
}

impl HookPlace {
    /// The place's word.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::User => "user",
        }
    }
}

/// The host's own fields of a handler a row of the user place carries onto
/// its registration as they are.
pub const HANDLER_FIELDS: &[&str] =
    &["async", "timeout", "asyncRewake", "rewakeSummary", FAILURE_RULE];

/// The field that says what the host makes of a call whose hook failed.
pub const FAILURE_RULE: &str = "onFailure";

/// The two words the host takes for it: the call goes on, or it is refused.
pub const FAILURE_WORDS: [&str; 2] = ["continue", BLOCKS];

/// The word under which a hook that fails refuses the call.
const BLOCKS: &str = "block";

/// The fields that have the host start a hook and not wait for it, under which it reads no failure.
const UNWAITED: [&str; 2] = ["async", "asyncRewake"];

/// The events on which the host refuses what a hook was run for where the hook fails under
/// [`BLOCKS`], by its own documentation. On every other the call has run, nothing waits for an
/// answer, or the host does not read the rule, so an event added to [`AGENT_EVENTS`] and not here
/// takes no such row.
pub const REFUSABLE_EVENTS: &[&str] = &[
    "UserPromptSubmit",
    "UserPromptExpansion",
    "PreToolUse",
    "PermissionRequest",
    "PostToolBatch",
    "TaskCreated",
    "ConfigChange",
    "WorktreeCreate",
    "WorktreeRemove",
    "PreCompact",
    "PreModelSwitch",
    "Elicitation",
    "ElicitationResult",
];

/// The value of one handler field, as the row wrote it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum HandlerValue {
    /// A flag.
    Flag(bool),
    /// An integer.
    Number(i64),
    /// A text.
    Text(String),
}

/// Whether the handler fields `handler` say that a hook that fails refuses the call.
fn blocks(handler: &BTreeMap<String, HandlerValue>) -> bool {
    matches!(handler.get(FAILURE_RULE), Some(HandlerValue::Text(word)) if word == BLOCKS)
}

/// One row: where it is registered, which tools it fires for, the script it
/// runs, and the repositories it is narrowed to, or the arguments and handler
/// fields of a row of the user place. Built through [`AgentHook::new`] and
/// [`AgentHook::user`] and nowhere else, so a row running nothing, or running
/// something outside the workspace, does not exist.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct AgentHook {
    place:   HookPlace,
    matcher: String,
    run:     String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    repos:   Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    args:    Vec<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    handler: BTreeMap<String, HandlerValue>,
}

impl AgentHook {
    /// A row of the user place, or why it cannot be one: `run` as for
    /// [`AgentHook::new`], `args` the arguments after it, and `handler` only
    /// the host's own fields of a handler. A row naming no matcher has none,
    /// and is registered with none, which the host reads as every call.
    pub fn user(
        matcher: impl Into<String>,
        run: impl Into<String>,
        args: Vec<String>,
        handler: BTreeMap<String, HandlerValue>,
    ) -> Result<Self, InvalidAgentHooks> {
        if let Some(f) = handler
            .keys()
            .find(|f| !HANDLER_FIELDS.contains(&f.as_str()))
        {
            return Err(InvalidAgentHooks::HandlerField(f.clone()));
        }
        if let Some(rule) = handler.get(FAILURE_RULE) {
            if !matches!(rule, HandlerValue::Text(word) if FAILURE_WORDS.contains(&word.as_str())) {
                return Err(InvalidAgentHooks::FailureWord);
            }
        }
        if blocks(&handler) {
            if let Some(field) = UNWAITED.into_iter().find(|f| {
                handler
                    .get(*f)
                    .is_some_and(|v| *v != HandlerValue::Flag(false))
            }) {
                return Err(InvalidAgentHooks::BlocksUnwaited(field));
            }
        }
        let matcher = matcher.into();
        let named = !matcher.trim().is_empty();
        let mut row = Self::new(matcher, run, Vec::new())?;
        if !named {
            row.matcher = String::new();
        }
        row.place = HookPlace::User;
        row.args = args;
        row.handler = handler;
        Ok(row)
    }

    /// A row, or why it cannot be one.
    ///
    /// `run` is a path under the workspace and not a command line: the host
    /// hands a hook its input on stdin, so a hook wanting arguments ships a
    /// script that supplies them, and a path is all a row needs to say. An
    /// absolute path, one climbing out with `..`, or one carrying whitespace is
    /// refused rather than read as something it might have meant.
    pub fn new(
        matcher: impl Into<String>,
        run: impl Into<String>,
        repos: Vec<String>,
    ) -> Result<Self, InvalidAgentHooks> {
        let run = run.into();
        if run.trim().is_empty() {
            return Err(InvalidAgentHooks::Empty);
        }
        if run.chars().any(char::is_whitespace) {
            return Err(InvalidAgentHooks::NotAPath(run));
        }
        let p = Path::new(&run);
        if p.is_absolute() || p.components().any(|c| matches!(c, Component::ParentDir)) {
            return Err(InvalidAgentHooks::Escapes(run));
        }
        for r in &repos {
            if r.trim().is_empty() || r.contains('/') || r.chars().any(char::is_whitespace) {
                return Err(InvalidAgentHooks::Repo(r.clone()));
            }
        }
        let matcher = matcher.into();
        let matcher = if matcher.trim().is_empty() { EVERY_TOOL.to_string() } else { matcher };
        Ok(Self {
            place: HookPlace::Project,
            matcher,
            run,
            repos,
            args: Vec::new(),
            handler: BTreeMap::new(),
        })
    }

    /// Where the row is registered.
    pub const fn place(&self) -> HookPlace {
        self.place
    }

    /// The arguments after the script, on a row of the user place.
    pub fn args(&self) -> &[String] {
        &self.args
    }

    /// The command a row of the user place is registered with: its script
    /// made absolute under the workspace root `root`, followed by its
    /// arguments, each quoted for the shell.
    pub fn command(&self, root: &Path) -> String {
        let mut command = root.join(&self.run).display().to_string();
        for a in &self.args {
            command.push(' ');
            command.push_str(&crate::hooks::quote(a));
        }
        command
    }

    /// The handler fields carried onto the registration, on a row of the user
    /// place.
    pub const fn handler(&self) -> &BTreeMap<String, HandlerValue> {
        &self.handler
    }

    /// Which tools the row fires for: [`EVERY_TOOL`] on a row of the project
    /// naming none, and empty on a row of the user place naming none.
    pub fn matcher(&self) -> &str {
        &self.matcher
    }

    /// The script, as a path under the workspace.
    pub fn run(&self) -> &str {
        &self.run
    }

    /// The repositories the row is narrowed to, by name; none means every call.
    pub fn repos(&self) -> &[String] {
        &self.repos
    }
}

/// A row as written, before it is checked.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    #[serde(default)]
    place:   HookPlace,
    #[serde(default)]
    matcher: String,
    run:     String,
    repos:   Option<Vec<String>>,
    args:    Option<Vec<String>>,
    handler: Option<BTreeMap<String, HandlerValue>>,
}

impl<'de> serde::Deserialize<'de> for AgentHook {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let row = Row::deserialize(d)?;
        let made = match row.place {
            HookPlace::Project => {
                if row.args.is_some() {
                    Err(InvalidAgentHooks::NotOnThePlace("args", HookPlace::Project))
                } else if row.handler.is_some() {
                    Err(InvalidAgentHooks::NotOnThePlace(
                        "handler",
                        HookPlace::Project,
                    ))
                } else {
                    Self::new(row.matcher, row.run, row.repos.unwrap_or_default())
                }
            },
            HookPlace::User => {
                if row.repos.is_some() {
                    Err(InvalidAgentHooks::NotOnThePlace("repos", HookPlace::User))
                } else {
                    Self::user(
                        row.matcher,
                        row.run,
                        row.args.unwrap_or_default(),
                        row.handler.unwrap_or_default(),
                    )
                }
            },
        };
        made.map_err(serde::de::Error::custom)
    }
}

/// The rows per event, in the order written. `[agent.hooks]` in `homma.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct AgentHooks(BTreeMap<String, Vec<AgentHook>>);

impl AgentHooks {
    /// The declared rows, or the reason they are refused: an event the host
    /// has no hook for, or one on which a failure refuses nothing and a row says that its own
    /// does. What a row says alone was checked when it was made.
    pub fn new(declared: BTreeMap<String, Vec<AgentHook>>) -> Result<Self, InvalidAgentHooks> {
        for (event, rows) in &declared {
            if !AGENT_EVENTS.contains(&event.as_str()) {
                return Err(InvalidAgentHooks::Event(event.clone()));
            }
            if !REFUSABLE_EVENTS.contains(&event.as_str())
                && rows.iter().any(|row| blocks(&row.handler))
            {
                return Err(InvalidAgentHooks::BlocksNothing(event.clone()));
            }
        }
        Ok(Self(declared))
    }

    /// Every row with its event, events in name order and rows in the order
    /// written under each.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &AgentHook)> {
        self.0
            .iter()
            .flat_map(|(e, rows)| rows.iter().map(move |r| (e.as_str(), r)))
    }

    /// Add another layer's rows after the ones already here, event by event,
    /// in the order that layer wrote them. Nothing is replaced.
    pub fn append(&mut self, layer: &AgentHooks) {
        for (event, rows) in &layer.0 {
            self.0
                .entry(event.clone())
                .or_default()
                .extend(rows.iter().cloned());
        }
    }

    /// Whether the table declares nothing.
    pub fn is_empty(&self) -> bool {
        self.0.values().all(Vec::is_empty)
    }
}

impl<'de> serde::Deserialize<'de> for AgentHooks {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let declared = BTreeMap::<String, Vec<AgentHook>>::deserialize(d)?;
        Self::new(declared).map_err(serde::de::Error::custom)
    }
}

/// `[agent]` in `homma.toml`, which holds the hooks table and the nudges, and
/// nothing else.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentTable {
    #[serde(default)]
    pub hooks:  AgentHooks,
    #[serde(default, skip_serializing_if = "Nudges::is_empty")]
    pub nudges: Nudges,
}

/// Why an `[agent.hooks]` table, or one row of it, is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvalidAgentHooks {
    /// A key that is not the name of a host event.
    Event(String),
    /// A row with nothing to run.
    Empty,
    /// A `run` carrying whitespace, which is a command line rather than a path.
    NotAPath(String),
    /// A `run` that is absolute or climbs out of the workspace.
    Escapes(String),
    /// A `repos` name that is blank or is a path rather than a name.
    Repo(String),
    /// A field a row of that place does not take.
    NotOnThePlace(&'static str, HookPlace),
    /// A handler field the host does not have.
    HandlerField(String),
    /// A failure rule that is neither of the host's two words.
    FailureWord,
    /// A row that refuses where it fails and carries this field, under which the host waits for no
    /// answer.
    BlocksUnwaited(&'static str),
    /// A row that refuses where it fails, on an event on which a failure refuses nothing.
    BlocksNothing(String),
}

impl fmt::Display for InvalidAgentHooks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InvalidAgentHooks::Event(e) => {
                write!(
                    f,
                    "`[agent.hooks.{e}]` names no event the agent host has; the events are {}",
                    AGENT_EVENTS.join(", ")
                )
            },
            InvalidAgentHooks::Empty => write!(f, "an agent hook row has nothing to run"),
            InvalidAgentHooks::NotAPath(r) => {
                write!(
                    f,
                    "an agent hook row runs `{r}`, which is a command line; `run` is a path to a \
                     script under the workspace, and a hook wanting arguments ships one"
                )
            },
            InvalidAgentHooks::Escapes(r) => {
                write!(
                    f,
                    "an agent hook row runs `{r}`, which is not under the workspace; `run` is a \
                     relative path that stays inside it"
                )
            },
            InvalidAgentHooks::Repo(r) => {
                write!(
                    f,
                    "an agent hook row is narrowed to `{r}`, which is not a repository name"
                )
            },
            InvalidAgentHooks::NotOnThePlace(field, place) => {
                write!(
                    f,
                    "an agent hook row of the {} place carries `{field}`, which a row of that \
                     place does not take",
                    place.as_str()
                )
            },
            InvalidAgentHooks::HandlerField(field) => {
                write!(
                    f,
                    "an agent hook row's handler carries `{field}`, which is no field of a \
                     handler the host has; the fields are {}",
                    HANDLER_FIELDS.join(", ")
                )
            },
            InvalidAgentHooks::FailureWord => {
                write!(
                    f,
                    "an agent hook row's `{FAILURE_RULE}` is no word the host has for it; the words \
                     are {}",
                    FAILURE_WORDS.join(", ")
                )
            },
            InvalidAgentHooks::BlocksUnwaited(field) => {
                write!(
                    f,
                    "an agent hook row says `{FAILURE_RULE} = \"{BLOCKS}\"` beside a `{field}` that is not false, under \
                     which the host waits for no answer and refuses nothing"
                )
            },
            InvalidAgentHooks::BlocksNothing(event) => {
                write!(
                    f,
                    "an agent hook row under `[agent.hooks.{event}]` says `{FAILURE_RULE} = \
                     \"{BLOCKS}\"`, and the host refuses nothing on that event; the events it does \
                     are {}",
                    REFUSABLE_EVENTS.join(", ")
                )
            },
        }
    }
}

impl std::error::Error for InvalidAgentHooks {}
