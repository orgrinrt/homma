//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The first command of a small call: an [`Argv`] that names a program.

use serde::{Deserialize, Serialize};

use crate::Argv;

/// What `[summary] first` holds: a program, and the arguments that come before the call's own.
///
/// ```toml
/// first = ["homma", "oneshot"]
/// first_model = "<the model's full id>"
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Argv", into = "Argv")]
pub struct FirstCommand(Argv);

impl FirstCommand {
    /// The program, never empty.
    #[must_use]
    pub fn program(&self) -> &str {
        &self.0.words()[0]
    }

    /// The arguments given before the call's own.
    #[must_use]
    pub fn args(&self) -> &[String] {
        &self.0.words()[1 ..]
    }

    /// The program and then each argument.
    #[must_use]
    pub fn words(&self) -> &[String] {
        self.0.words()
    }
}

/// A `first` that names no program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoProgram;

impl std::fmt::Display for NoProgram {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("`first` names no program: it is empty, or its first item is")
    }
}

impl std::error::Error for NoProgram {}

impl TryFrom<Argv> for FirstCommand {
    type Error = NoProgram;

    fn try_from(written: Argv) -> Result<Self, NoProgram> {
        match written.words().first() {
            Some(program) if !program.is_empty() => Ok(Self(written)),
            _ => Err(NoProgram),
        }
    }
}

impl From<FirstCommand> for Argv {
    fn from(first: FirstCommand) -> Self {
        first.0
    }
}

#[cfg(test)]
mod tests {
    use crate::SummaryConfig;

    fn read(first: &str) -> Result<SummaryConfig, toml::de::Error> {
        toml::from_str(&format!("first = {first}\n"))
    }

    // Mutation: a text split at its space, or a list whose arguments are dropped, is other words; one
    // written back in a form that says less reads as another command.
    #[test]
    fn a_list_and_a_text_are_read_as_written_and_written_back_the_same() {
        for (first, words) in [
            (r#""a program""#, &["a program"][..]),
            (r#"["a program"]"#, &["a program"]),
            (r#"["homma", "oneshot"]"#, &["homma", "oneshot"]),
            (r#"["a", ""]"#, &["a", ""]),
        ] {
            let table = read(first).unwrap();
            let held = table.first.clone().unwrap();
            assert_eq!(held.words(), words, "{first}");
            assert_eq!(
                (held.program(), held.args().len()),
                (words[0], words.len() - 1)
            );
            let written = toml::to_string(&table).unwrap();
            assert_eq!(toml::from_str::<SummaryConfig>(&written).unwrap(), table);
        }
    }

    // Mutation: a command of no program is started, and fails at every call instead of once.
    #[test]
    fn a_first_that_names_no_program_is_refused() {
        for first in ["[]", r#""""#, r#"["", "oneshot"]"#] {
            let why = read(first).unwrap_err().to_string();
            assert!(why.contains("names no program"), "{first}: {why}");
        }
        for first in ["1", "[1]", "{ program = \"a\" }"] {
            let why = read(first).unwrap_err().to_string();
            assert!(why.contains("a list of a program"), "{first}: {why}");
        }
    }
}
