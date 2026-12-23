//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The vocabulary every other homma crate speaks.
//!
//! Types and the traits over them. No I/O of any kind lives here, which is what
//! lets the store, the registry and the command surface all depend on it without
//! depending on each other.

pub mod agent_hooks;
pub mod agent_nudges;
pub mod argv;
pub mod catalogue;
pub mod composition;
pub mod config;
pub mod contained;
pub mod denied;
pub mod deny_entry;
pub mod effort;
pub mod frontmatter;
pub mod git;
pub mod hooks;
pub mod keys;
pub mod layers;
pub mod mode;
pub mod path;
pub mod poster;
pub mod record;
pub mod reference;
pub mod release;
pub mod rule;
pub mod session;
pub mod skill;
pub mod surface_keys;
pub mod version;
pub mod workspace_name;

pub use agent_hooks::{
    AGENT_EVENTS,
    AgentHook,
    AgentHooks,
    AgentTable,
    HANDLER_FIELDS,
    Handler,
    HandlerValue,
    HookPlace,
    InvalidAgentHooks,
};
pub use agent_nudges::{
    Fault,
    InvalidNudge,
    Nudge,
    NudgeRow,
    Nudges,
    STOPPING_EVENTS,
    StopShape,
    StoppingEvent,
    Strength,
    TURN_ENDS,
    Ttl,
    ends_turn,
};
pub use argv::Argv;
pub use catalogue::{LeaseConfig, Office};
pub use composition::{Answer, Family, Keyed, Union};
pub use config::Workspace;
pub use config::commit_texts::{CommitHolds, CommitId, CommitRow, CommitTexts, InvalidCommitTexts};
pub use config::first::{FirstCommand, NoProgram};
pub use config::identity::{Identity, Role, Staffing};
pub use config::paths::Paths;
pub use config::presets::Preset;
pub use config::session::SessionConfig;
pub use config::start::{StartConfig, Wrapper};
pub use config::surface::{AddedEntry, SurfaceConfig};
pub use config::tables::{
    AskConfig,
    CANNOT_SERVE,
    FetchConfig,
    MoreConfig,
    ONESHOT_KEY_VAR,
    ReadConfig,
    ReleaseConfig,
    ReplaceConfig,
    SUMMARY_LIMIT,
    SaveConfig,
    SearchConfig,
    SummaryConfig,
    WaitConfig,
    WhatConfig,
};
pub use config::unreadable::{UNREADABLE, Unreadable};
pub use contained::{ContainedPath, Escapes, Root};
pub use denied::{Denied, Forbidden, NoHome, Standing};
pub use deny_entry::DenyEntry;
pub use effort::{Effort, NotAnEffort};
pub use frontmatter::{Block, FrontmatterError};
pub use git::{CommitIdentity, EmptyPart, Git, Part};
pub use hooks::{HookEntry, Hooks, InvalidHooks};
pub use keys::{Keys, keys_of};
pub use layers::{DEFAULT_LAYER, InvalidLayers, Layers};
pub use mode::{ModeMeta, ParsedMode};
pub use path::{AbsPath, NotAbsolute};
pub use poster::{NotAGiveUp, POSTER_GAVE_UP_KIND, PosterGaveUp};
pub use record::{Attr, AttrType, Invalid, Kind, Mutability, Record};
pub use reference::{Namespace, NotAReference, Reference, Rung};
pub use release::{
    Badge,
    CheckSeverity,
    Finding,
    GATE_RUN_KIND,
    GateRun,
    Level,
    Markers,
    NotAGateRun,
    NotAVersion,
    RepoKind,
    Signal,
    Step,
    StepOutcome,
    Target,
    UnknownLevel,
    Verdict,
    Version,
};
pub use rule::{MetaError, Parsed, RuleKind, RuleMeta};
pub use session::{Audience, NotARoleName, Place, RoleName, Session};
pub use skill::{SkillError, SkillMeta};
pub use surface_keys::{ByHand, Form, KeyPlace, Miss, PlaceWriter, Reachable};
pub use workspace_name::{NotAWorkspaceName, WorkspaceName};
