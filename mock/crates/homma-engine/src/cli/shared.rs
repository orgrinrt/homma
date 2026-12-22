//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What more than one top-level command declares: a group's handed tail, and the flags that choose a
//! session, say where the principles are and say where the modes are.

use kolli::{Handed, Switch, Text, Value, flag, operand};

use crate::cli::values::{FilePath, PlaceName, RoleId, Size};

operand! {
    /// A word the group has no command for, and everything after it, handed to the tool of the
    /// group's name as written.
    pub ToolVerb: Handed = "verb", "a verb of the tool of the group's name, and what it is given"
}

flag! {
    pub Role: Value<RoleId> = "role",
    "A role row's id, over the role the binding record names, for this command"
}

flag! {
    /// Without it the variable `[session] cloud_var` names being `1` says cloud, and anything else
    /// local.
    pub At: Value<PlaceName> = "place", "Where the session runs, `cloud` or `local`"
}

flag! { pub Principles: Value<FilePath> = "principles", "The directory the principles are authored in" }

flag! {
    pub PrinciplePrefix: Value<Text> = "principle-prefix",
    "What a principle's card is named: this, then the principle's name"
}

flag! {
    pub PrincipleTitle: Value<Text> = "principle-title",
    "What a principle's first heading opens with, before its name"
}

flag! { pub Modes: Value<FilePath> = "modes", "The directory the modes are authored in" }

flag! {
    pub ModePrefix: Value<Text> = "mode-prefix",
    "What a mode's skill is named: this, then the mode's type"
}

flag! {
    pub ModeBodyMax: Value<Size> = "mode-body-max",
    "The most characters a mode's body may hold"
}

flag! { pub NoEffort: Switch = "no-effort", "Take every `effort` key out and leave no mode skill" }

/// The session a set of cards is chosen for, where the binding is not to say.
#[derive(Debug)]
pub struct SessionArgs {
    /// A role row's id, over the role the binding record names, for this
    /// command.
    pub role: Option<homma_api::session::RoleName>,

    /// Where the session runs, `cloud` or `local`. Without it the variable
    /// `[session] cloud_var` names being `1` says cloud, and anything else local.
    pub place: Option<homma_api::session::Place>,
}

/// Where the principles are and how their cards are named, all three or none.
#[derive(Debug)]
pub struct PrinciplesArgs {
    /// The directory the principles are authored in.
    pub principles: Option<std::path::PathBuf>,

    /// What a principle's card is named: this, then the principle's name.
    pub principle_prefix: Option<String>,

    /// What a principle's first heading opens with, before its name.
    pub principle_title: Option<String>,
}

/// Where the modes are and how their skills are named and bounded, all three or none.
#[derive(Debug)]
pub struct ModesArgs {
    /// The directory the modes are authored in.
    pub modes: Option<std::path::PathBuf>,

    /// What a mode's skill is named: this, then the mode's type.
    pub mode_prefix: Option<String>,

    /// The most characters a mode's body may hold.
    pub mode_body_max: Option<usize>,

    /// Take every `effort` key out and leave no mode skill.
    pub no_effort: bool,
}
