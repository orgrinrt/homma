//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `[start]`: what a session's start reads of the host it runs under.

use serde::{Deserialize, Serialize};

/// The host's variable of the session's id, the name `[start] session_variable` has where unset.
const SESSION_VARIABLE: &str = "CLAUDE_CODE_SESSION_ID";

/// The host's variable of the project directory, the name `[start] project_variable` has where unset.
const PROJECT_VARIABLE: &str = "CLAUDE_PROJECT_DIR";

/// How long `held` reads the call on its input where `[start] call_seconds` is unset, in seconds.
const CALL_SECONDS: u64 = 1;

/// How long a check with no `limit` of its own may run where `[start] check_seconds` is unset, in
/// seconds.
const CHECK_SECONDS: u64 = 600;

/// How long one hander may spend handing failures on where `[start] file_seconds` is unset, in
/// seconds.
const FILE_SECONDS: u64 = 60;

/// `[start]`: the words a host's events use, and the programs and limits a start runs with.
///
/// Every key is optional and a key that is not written reads as none, and each use of a key says what
/// none means for it; the two keys of the host's variables name the variables of the host this was
/// written against where none, through [`StartConfig::session_variable`] and
/// [`StartConfig::project_variable`]. A key it does not know is refused. A `binds` word that a set
/// `sources` does not list is refused where the table is read, as is a variable's name that no
/// program can be handed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawStart")]
pub struct StartConfig {
    /// The payload's field holding the source, the host's word for how the session began.
    pub source_field:       Option<String>,
    /// The payload's field holding the session's id, written into the start record by every start
    /// that carries it; none says no id is read.
    pub session_field:      Option<String>,
    /// The payload's field holding a prompt's text.
    pub prompt_field:       Option<String>,
    /// The prompt's field holding the role a session is started with.
    pub role_field:         Option<String>,
    /// Every word a source may be.
    pub sources:            Option<Vec<String>>,
    /// The sources at which a start binds.
    pub binds:              Option<Vec<String>>,
    /// The program, with its arguments, whose first line of output is the host's version.
    pub host_version:       Option<Vec<String>>,
    /// The program, with its arguments, a reported miss is handed to.
    pub file:               Option<Vec<String>>,
    /// How long a start at a terminal waits for a role, in seconds.
    pub ask_seconds:        Option<u64>,
    /// How many of its last lines a failed step keeps.
    pub kept_lines:         Option<usize>,
    /// How long a start waits for a remote to answer before it clones from it, in seconds; none
    /// says sixty, and zero is refused where the table is read.
    pub reach_seconds:      Option<u64>,
    /// What says how the host attaches a repository.
    pub attach:             Option<String>,
    /// The levels of the payload a call's hook is handed, down to the field holding the tool's name.
    pub call_tool_field:    Option<Vec<String>>,
    /// The host's name for its shell tool, the one a rule on a shell command is written under.
    pub shell_tool:         Option<String>,
    /// The levels of the payload a call's hook is handed, down to the field holding the shell
    /// command of a call of the shell tool; no default.
    pub call_command_field: Option<Vec<String>>,
    /// The words the host takes off a command's front before it matches a line on the shell tool;
    /// none says it takes none off.
    pub wrappers:           Option<Vec<Wrapper>>,
    /// How long `held` reads the call on its input, in seconds; none says one, and zero is refused
    /// where the table is read.
    pub call_seconds:       Option<u64>,
    /// How long a check of a step with no `limit` may run, in seconds; none says six hundred, and
    /// zero is refused where the table is read.
    pub check_seconds:      Option<u64>,
    /// How long a start may spend handing its failures on, one budget for each of the three
    /// handers, in seconds; none says sixty, and zero is refused where the table is read.
    pub file_seconds:       Option<u64>,
    /// The name of the host's variable that holds the session's id.
    pub session_variable:   Option<String>,
    /// The name of the host's variable that holds the project directory.
    pub project_variable:   Option<String>,
    /// The directories a removal may reach, each beginning `~/` or absolute; none says no removal
    /// runs.
    pub removal_roots:      Option<Vec<String>>,
    /// How long the listing of what lies under the roots may take, in seconds; none says nothing
    /// is listed, and zero is refused where the table is read.
    pub found_seconds:      Option<u64>,
    /// The names of programs a removal never takes, which a start resolves through the search
    /// path; the program of git is among them whatever the key says.
    pub floor_programs:     Option<Vec<String>>,
}

impl StartConfig {
    /// The words the host takes off a command's front: the key's value, else none.
    #[must_use]
    pub fn wrappers(&self) -> &[Wrapper] {
        self.wrappers.as_deref().unwrap_or_default()
    }

    /// The name of the host's variable of the session's id: the key's value, else the name the host
    /// this was written against uses.
    #[must_use]
    pub fn session_variable(&self) -> &str {
        self.session_variable.as_deref().unwrap_or(SESSION_VARIABLE)
    }

    /// The name of the host's variable of the project directory: the key's value, else the name the
    /// host this was written against uses.
    #[must_use]
    pub fn project_variable(&self) -> &str {
        self.project_variable.as_deref().unwrap_or(PROJECT_VARIABLE)
    }

    /// How long `held` reads the call on its input, in seconds: the key's value, else one.
    #[must_use]
    pub fn call_seconds(&self) -> u64 {
        self.call_seconds.unwrap_or(CALL_SECONDS)
    }

    /// How long a check of a step with no `limit` may run, in seconds: the key's value, else six
    /// hundred.
    #[must_use]
    pub fn check_seconds(&self) -> u64 {
        self.check_seconds.unwrap_or(CHECK_SECONDS)
    }

    /// The budget of one hander for handing failures on, in seconds: the key's value, else sixty.
    #[must_use]
    pub fn file_seconds(&self) -> u64 {
        self.file_seconds.unwrap_or(FILE_SECONDS)
    }
}

/// One entry of `[start] wrappers`: a word that runs the command after it, as `nohup` does, and how
/// many words of its own it takes before that command.
///
/// It is made by its read alone, which refuses a word that is none, empty or holding white space.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawWrapper")]
pub struct Wrapper {
    word:  String,
    takes: usize,
}

impl Wrapper {
    /// The wrapper's word.
    #[must_use]
    pub fn word(&self) -> &str {
        &self.word
    }

    /// How many words it takes after itself, before the command it runs.
    #[must_use]
    pub const fn takes(&self) -> usize {
        self.takes
    }
}

/// An entry of `[start] wrappers` as written, before its word is held to being one.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawWrapper {
    word:  String,
    #[serde(default)]
    takes: usize,
}

impl TryFrom<RawWrapper> for Wrapper {
    type Error = String;

    fn try_from(raw: RawWrapper) -> Result<Self, String> {
        if raw.word.is_empty() || raw.word.contains(char::is_whitespace) {
            return Err(format!(
                "`[start] wrappers` holds the word {:?}, which is no word; write one that is not empty \
                 and holds no white space",
                raw.word
            ));
        }
        Ok(Self {
            word:  raw.word,
            takes: raw.takes,
        })
    }
}

/// `[start]` as written, before the refusals made over it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawStart {
    source_field:       Option<String>,
    session_field:      Option<String>,
    prompt_field:       Option<String>,
    role_field:         Option<String>,
    sources:            Option<Vec<String>>,
    binds:              Option<Vec<String>>,
    host_version:       Option<Vec<String>>,
    file:               Option<Vec<String>>,
    ask_seconds:        Option<u64>,
    kept_lines:         Option<usize>,
    reach_seconds:      Option<u64>,
    attach:             Option<String>,
    call_tool_field:    Option<Vec<String>>,
    shell_tool:         Option<String>,
    call_command_field: Option<Vec<String>>,
    wrappers:           Option<Vec<Wrapper>>,
    call_seconds:       Option<u64>,
    check_seconds:      Option<u64>,
    file_seconds:       Option<u64>,
    session_variable:   Option<String>,
    project_variable:   Option<String>,
    removal_roots:      Option<Vec<String>>,
    found_seconds:      Option<u64>,
    floor_programs:     Option<Vec<String>>,
}

impl TryFrom<RawStart> for StartConfig {
    type Error = String;

    fn try_from(raw: RawStart) -> Result<Self, String> {
        if let (Some(sources), Some(binds)) = (&raw.sources, &raw.binds) {
            let unlisted: Vec<String> = binds
                .iter()
                .filter(|w| !sources.contains(w))
                .map(|w| format!("`{w}`"))
                .collect();
            if !unlisted.is_empty() {
                return Err(format!(
                    "`[start] binds` holds {}, which `[start] sources` does not list",
                    unlisted.join(", ")
                ));
            }
        }
        for (key, name) in [
            ("session_variable", &raw.session_variable),
            ("project_variable", &raw.project_variable),
        ] {
            let unnameable = |n: &&String| n.is_empty() || n.contains(['=', '\0']);
            if let Some(name) = name.as_ref().filter(unnameable) {
                return Err(format!(
                    "`[start] {key}` is {name:?}, which names no variable a program can be handed; \
                     write a name that is not empty and holds no `=` and no NUL"
                ));
            }
        }
        if raw.reach_seconds == Some(0) {
            return Err(
                "`[start] reach_seconds` is zero, which would end every reach before it began; \
                 write a whole number of seconds above zero"
                    .to_string(),
            );
        }
        if raw.call_seconds == Some(0) {
            return Err(
                "`[start] call_seconds` is zero, which would end every read of a call before it \
                 began; write a whole number of seconds above zero"
                    .to_string(),
            );
        }
        if raw.check_seconds == Some(0) {
            return Err(
                "`[start] check_seconds` is zero, which would end every check before it began; \
                 write a whole number of seconds above zero"
                    .to_string(),
            );
        }
        if raw.file_seconds == Some(0) {
            return Err(
                "`[start] file_seconds` is zero, which would end every handing on before it \
                 began; write a whole number of seconds above zero"
                    .to_string(),
            );
        }
        if raw.found_seconds == Some(0) {
            return Err(
                "`[start] found_seconds` is zero, which would end every listing of what lies under \
                 the roots before it began; write a whole number of seconds above zero"
                    .to_string(),
            );
        }
        Ok(Self {
            source_field:       raw.source_field,
            session_field:      raw.session_field,
            prompt_field:       raw.prompt_field,
            role_field:         raw.role_field,
            sources:            raw.sources,
            binds:              raw.binds,
            host_version:       raw.host_version,
            file:               raw.file,
            ask_seconds:        raw.ask_seconds,
            kept_lines:         raw.kept_lines,
            reach_seconds:      raw.reach_seconds,
            attach:             raw.attach,
            call_tool_field:    raw.call_tool_field,
            shell_tool:         raw.shell_tool,
            call_command_field: raw.call_command_field,
            wrappers:           raw.wrappers,
            call_seconds:       raw.call_seconds,
            check_seconds:      raw.check_seconds,
            file_seconds:       raw.file_seconds,
            session_variable:   raw.session_variable,
            project_variable:   raw.project_variable,
            removal_roots:      raw.removal_roots,
            found_seconds:      raw.found_seconds,
            floor_programs:     raw.floor_programs,
        })
    }
}
