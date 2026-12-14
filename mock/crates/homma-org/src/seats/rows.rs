//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The rows of homma's kinds, as read: a seat, a class and a role, each with the
//! file it was read from, so a refusal names where to look.

use std::collections::BTreeMap;
use std::ops::Deref;

use serde::Serialize;

/// A list of class ids that is never empty, made by the load alone.
///
/// Its constructor is not public and it has no `Default`, no `Deserialize` and
/// no `From` of anything, so nothing past the load holds an empty list of
/// classes. It reads as a slice of the ids.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct ClassList(Vec<String>);

impl ClassList {
    /// The list of `ids`, sorted and without repeats, so a seat is the same
    /// for every order of its classes; nothing where it is empty.
    pub(crate) fn new(mut ids: Vec<String>) -> Option<Self> {
        ids.sort();
        ids.dedup();
        if ids.is_empty() { None } else { Some(Self(ids)) }
    }

    /// The ids, as a slice.
    pub fn as_slice(&self) -> &[String] {
        &self.0
    }
}

impl Deref for ClassList {
    type Target = [String];

    fn deref(&self) -> &[String] {
        &self.0
    }
}

/// What a role names past the load: a seat's id, or a non-empty list of class
/// ids. A role naming both, neither or an empty list is refused by the load
/// and never becomes one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoleTarget {
    /// The seat row of this id.
    Seat(String),
    /// The classes a seat is formed from.
    Classes(ClassList),
}

/// A `seat` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeatRow {
    /// The row's id.
    pub id:          String,
    /// The classes it holds.
    pub classes:     ClassList,
    /// The identity its sessions work under, a handle or an alias.
    pub identity:    Option<String>,
    /// The class whose agent facet its main thread runs.
    pub agent:       Option<String>,
    /// Its answers to clashes of surface values, ids of `surface_value` rows.
    pub answers:     Vec<String>,
    /// What it is.
    pub description: String,
    /// The file the row was read from.
    pub file:        String,
}

/// A `seat_class` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassRow {
    /// The row's id.
    pub id:            String,
    /// The persona template its agent file is generated from, its agent facet.
    pub agent:         Option<String>,
    /// The classes a seat holding it may dispatch.
    pub dispatches:    Vec<String>,
    /// The surface values it gives, ids of `surface_value` rows.
    pub values:        Vec<String>,
    /// The guarded lists it gives, names under `[surface] lists`.
    pub lists:         Vec<String>,
    /// The steps a start runs for a seat holding it, ids of `start_step` rows.
    pub steps:         Vec<String>,
    /// The repositories a session of such a seat reads, ids of `repository` rows.
    pub reads:         Vec<String>,
    /// The repositories it pushes to, each read as well.
    pub pushes:        Vec<String>,
    /// The fields a start prompt of such a seat must carry.
    pub prompt_fields: Vec<String>,
    /// The verbs it offers, ids of `tool` rows.
    pub tools:         Vec<String>,
    /// The denials it gives, ids of `denial` rows.
    pub denies:        Vec<String>,
    /// What a start of a seat holding it takes away, ids of `removal` rows.
    pub removes:       Vec<String>,
    /// The removals a seat holding it needs left undone, ids of `removal` rows.
    pub keeps:         Vec<String>,
    /// What it gives.
    pub description:   String,
    /// The file the row was read from.
    pub file:          String,
}

/// What a failure of a step does: the two words a row's `miss` holds, `stop` where it is absent.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StepMiss {
    /// The failure holds the session's calls.
    #[default]
    Stop,
    /// The failure is reported and lets the session's calls pass.
    Report,
}

impl StepMiss {
    /// The miss a row's word names, none for any other word.
    pub fn read(word: &str) -> Option<Self> {
        match word {
            "stop" => Some(Self::Stop),
            "report" => Some(Self::Report),
            _ => None,
        }
    }
}

/// A `start_step` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepRow {
    /// The row's id.
    pub id:           String,
    /// The program and its arguments; empty in a check row, a step with a `check` and no `run`,
    /// which the check refuses where `check` is empty as well.
    pub run:          Vec<String>,
    /// The steps that must have passed before it, ids of `start_step` rows.
    pub after:        Vec<String>,
    /// The sources of a start it runs at; none says every start that binds.
    pub when:         Vec<String>,
    /// The repositories it needs cloned, ids of `repository` rows.
    pub repositories: Vec<String>,
    /// It waits for the session's first accepted prompt.
    pub prompt:       bool,
    /// The program that shows whether what the step puts in place is there and current; none says
    /// the step runs at every start that selects it.
    pub check:        Vec<String>,
    /// The repository whose clone it runs from, none for a step that runs from the content
    /// repository's root.
    pub within:       Option<String>,
    /// The seconds each program of the step may run, as the row wrote them: the check refuses one
    /// that is not above zero. None says no program of the step has a limit.
    pub limit:        Option<i64>,
    /// Every seat runs it: the check refuses a seat whose plan lacks it.
    pub every_seat:   bool,
    /// What a failure of it does.
    pub miss:         StepMiss,
    /// The paths its check reads, each a file or a directory, from the directory the step runs
    /// from or absolute; none says the check runs at every start that selects the step.
    pub inputs:       Vec<String>,
    /// What it does.
    pub description:  String,
    /// The file the row was read from.
    pub file:         String,
}

impl StepRow {
    /// The repositories the step needs cloned before it runs: those it names and the one it runs
    /// within, each once.
    #[must_use]
    pub fn clones(&self) -> Vec<String> {
        let mut all = self.repositories.clone();
        if let Some(within) = &self.within {
            if !all.contains(within) {
                all.push(within.clone());
            }
        }
        all
    }
}

/// A `repository` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepositoryRow {
    /// The row's id.
    pub id:          String,
    /// The address git clones it from.
    pub remote:      String,
    /// The directory under the content repository's root its clone lies in:
    /// the one written, or the remote's last segment without `.git`. Whether it
    /// is one plain name is the check's to say.
    pub directory:   String,
    /// What it is.
    pub description: String,
    /// The file the row was read from.
    pub file:        String,
}

/// A `removal` row: paths a start takes away, as the row wrote them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemovalRow {
    /// The row's id.
    pub id:          String,
    /// The paths, each beginning `~/` or absolute as the row wrote it: the check refuses one that
    /// does not, one with a wildcard and one with a `..` among its levels.
    pub paths:       Vec<String>,
    /// The seconds it may take, as the row wrote them: the check refuses one that is not above zero.
    pub limit:       i64,
    /// What it is.
    pub description: String,
    /// The file the row was read from.
    pub file:        String,
}

/// Where a tool row's verb comes from: a built-in command of homma, or a tool
/// of the content repository. The two values a row's `reach` holds, read once
/// at the read of the row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    /// A built-in command of homma.
    Host,
    /// A tool of the content repository.
    Workspace,
}

impl Reach {
    /// The reach a row's word names, none for any other word.
    pub fn read(word: &str) -> Option<Self> {
        match word {
            "host" => Some(Self::Host),
            "workspace" => Some(Self::Workspace),
            _ => None,
        }
    }

    /// The word a row spells it by.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Host => "host",
            Self::Workspace => "workspace",
        }
    }
}

/// A `tool` row: one verb of homma.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolRow {
    /// The row's id.
    pub id:          String,
    /// The words after `homma` that run it, as written.
    pub verb:        Vec<String>,
    /// Where the verb comes from, as the read of the row gave it.
    pub reach:       Reach,
    /// The host's tools or programs it stands in for.
    pub stands_for:  Vec<String>,
    /// What it is.
    pub description: String,
    /// The file the row was read from.
    pub file:        String,
}

impl ToolRow {
    /// The words of the row's command: `homma` and then its verb.
    pub fn command_words(&self) -> impl Iterator<Item = &str> {
        std::iter::once("homma").chain(self.verb.iter().map(String::as_str))
    }

    /// The row's command, its words apart by one space.
    pub fn command(&self) -> String {
        self.command_words().collect::<Vec<_>>().join(" ")
    }

    /// Whether the command that `words` make begins with the row's command: the words of it first.
    pub fn runs(&self, words: &[&str]) -> bool {
        words.len() >= self.command_words().count()
            && self.command_words().zip(words).all(|(own, w)| own == *w)
    }
}

/// A `denial` row: one deny line with why it is there. A field that is
/// absent is `None`, so the check tells an empty list from none. Its `Debug` prints the word of
/// the reason and of the allowed form in place of their text.
#[derive(Clone, PartialEq, Eq)]
pub struct DenialRow {
    /// The row's id.
    pub id:             String,
    /// A host tool denied whole.
    pub tool:           Option<String>,
    /// The leading words of a shell command.
    pub words:          Option<Vec<String>>,
    /// Option words that make a call denied after the leading words.
    pub options:        Vec<String>,
    /// Deny lines kept exactly as written.
    pub lines:          Option<Vec<String>>,
    /// Why the call is denied. Private to the crate: only the rows a binding record holds give it,
    /// as a [`DenialReason`](crate::surface_keys::DenialReason).
    pub(crate) reason:  String,
    /// The form that is allowed in its place. Private to the crate, as the reason is, and given as
    /// an [`AllowedForm`](crate::surface_keys::AllowedForm).
    pub(crate) instead: String,
    /// The file the row was read from.
    pub file:           String,
    /// The line the row begins at in its file.
    pub line:           u32,
}

impl std::fmt::Debug for DenialRow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DenialRow")
            .field("id", &self.id)
            .field("tool", &self.tool)
            .field("words", &self.words)
            .field("options", &self.options)
            .field("lines", &self.lines)
            .field("reason", &format_args!("reason"))
            .field("instead", &format_args!("instead"))
            .field("file", &self.file)
            .field("line", &self.line)
            .finish()
    }
}

/// A `role` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleRow {
    /// The row's id.
    pub id:          String,
    /// The seat or the classes it names.
    pub target:      RoleTarget,
    /// What it is for.
    pub description: String,
    /// The file the row was read from.
    pub file:        String,
}

/// Every row of homma's kinds, by kind and id.
///
/// Read through the registry's environment over the content repository and
/// nothing else; past the load's checks, a role is a [`RoleTarget`] and a
/// seat's classes a [`ClassList`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rows {
    pub(crate) seats:        BTreeMap<String, SeatRow>,
    pub(crate) classes:      BTreeMap<String, ClassRow>,
    pub(crate) roles:        BTreeMap<String, RoleRow>,
    pub(crate) keys:         BTreeMap<String, crate::surface_keys::KeyRow>,
    pub(crate) values:       BTreeMap<String, crate::surface_keys::ValueRow>,
    pub(crate) lists:        BTreeMap<String, crate::surface_keys::GuardedList>,
    pub(crate) steps:        BTreeMap<String, StepRow>,
    pub(crate) repositories: BTreeMap<String, RepositoryRow>,
    pub(crate) tools:        BTreeMap<String, ToolRow>,
    pub(crate) denials:      BTreeMap<String, DenialRow>,
    pub(crate) removals:     BTreeMap<String, RemovalRow>,
    /// What the check of a removal reads beside the rows.
    pub(crate) facts:        super::removals::Facts,
    /// The words `[start] sources` lists, or none where the key is unset.
    pub(crate) sources:      Option<Vec<String>>,
    /// The name the host gives its shell tool in a permission line, or none
    /// where `[start] shell_tool` is unset.
    pub(crate) shell_tool:   Option<String>,
}

impl Rows {
    /// The guarded lists `[surface] lists` names, read, by name.
    pub const fn lists(&self) -> &BTreeMap<String, crate::surface_keys::GuardedList> {
        &self.lists
    }

    /// The surface values, by id.
    pub const fn values(&self) -> &BTreeMap<String, crate::surface_keys::ValueRow> {
        &self.values
    }

    /// The surface keys, by id.
    pub const fn keys(&self) -> &BTreeMap<String, crate::surface_keys::KeyRow> {
        &self.keys
    }

    /// The seats, by id.
    pub const fn seats(&self) -> &BTreeMap<String, SeatRow> {
        &self.seats
    }

    /// The classes, by id.
    pub const fn classes(&self) -> &BTreeMap<String, ClassRow> {
        &self.classes
    }

    /// The roles, by id.
    pub const fn roles(&self) -> &BTreeMap<String, RoleRow> {
        &self.roles
    }

    /// The start steps, by id.
    pub const fn steps(&self) -> &BTreeMap<String, StepRow> {
        &self.steps
    }

    /// The repositories, by id.
    pub const fn repositories(&self) -> &BTreeMap<String, RepositoryRow> {
        &self.repositories
    }

    /// The tool rows, by id.
    pub const fn tools(&self) -> &BTreeMap<String, ToolRow> {
        &self.tools
    }

    /// The denial rows, by id.
    pub const fn denials(&self) -> &BTreeMap<String, DenialRow> {
        &self.denials
    }

    /// The removal rows, by id.
    pub const fn removals(&self) -> &BTreeMap<String, RemovalRow> {
        &self.removals
    }

    /// The words `[start] sources` lists, or none where the key is unset.
    pub fn sources(&self) -> Option<&[String]> {
        self.sources.as_deref()
    }

    /// The name the host gives its shell tool in a permission line, or none
    /// where `[start] shell_tool` is unset.
    pub fn shell_tool(&self) -> Option<&str> {
        self.shell_tool.as_deref()
    }
}
