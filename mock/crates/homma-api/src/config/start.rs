//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `[start]`: what a session's start reads of the host it runs under.

use serde::{Deserialize, Serialize};

/// `[start]`: the words a host's events use, and the programs and limits a start runs with.
///
/// Every key is optional and none has a default value: a key that is not written reads as none, and
/// each use of a key says what none means for it. A key it does not know is refused. A `binds` word
/// that a set `sources` does not list is refused where the table is read.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawStart")]
pub struct StartConfig {
    /// The payload's field holding the source, the host's word for how the session began.
    pub source_field:       Option<String>,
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
    /// What says how the host attaches a repository.
    pub attach:             Option<String>,
    /// The levels of the payload a call's hook is handed, down to the field holding the tool's name.
    pub call_tool_field:    Option<Vec<String>>,
    /// The levels of the payload a call's hook is handed, down to the field holding a shell
    /// command's text.
    pub call_command_field: Option<Vec<String>>,
    /// The host's name for its shell tool, the one a rule on a shell command is written under.
    pub shell_tool:         Option<String>,
    /// The separators of the host's shell, at which a command's text is split.
    pub shell_separators:   Option<Vec<String>>,
    /// The words the host takes off a command before it matches a rule, each with the count of
    /// words it takes after it.
    pub shell_wrappers:     Option<Vec<ShellWrapper>>,
}

/// A wrapper of the host's shell: a word and the number of words it takes after it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShellWrapper {
    /// The wrapper's word, as `timeout`.
    pub word:  String,
    /// How many words follow it before the wrapped command, none where it takes none.
    pub takes: usize,
}

/// `[start]` as written, before the one refusal made over it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawStart {
    source_field:       Option<String>,
    prompt_field:       Option<String>,
    role_field:         Option<String>,
    sources:            Option<Vec<String>>,
    binds:              Option<Vec<String>>,
    host_version:       Option<Vec<String>>,
    file:               Option<Vec<String>>,
    ask_seconds:        Option<u64>,
    kept_lines:         Option<usize>,
    attach:             Option<String>,
    call_tool_field:    Option<Vec<String>>,
    call_command_field: Option<Vec<String>>,
    shell_tool:         Option<String>,
    shell_separators:   Option<Vec<String>>,
    shell_wrappers:     Option<Vec<ShellWrapper>>,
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
        Ok(Self {
            source_field:       raw.source_field,
            prompt_field:       raw.prompt_field,
            role_field:         raw.role_field,
            sources:            raw.sources,
            binds:              raw.binds,
            host_version:       raw.host_version,
            file:               raw.file,
            ask_seconds:        raw.ask_seconds,
            kept_lines:         raw.kept_lines,
            attach:             raw.attach,
            call_tool_field:    raw.call_tool_field,
            call_command_field: raw.call_command_field,
            shell_tool:         raw.shell_tool,
            shell_separators:   raw.shell_separators,
            shell_wrappers:     raw.shell_wrappers,
        })
    }
}
