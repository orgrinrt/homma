//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The first command of a small call: a program and the arguments that come before the call's own.

use serde::{Deserialize, Serialize};

/// What `[summary] first` holds: a program and its arguments.
///
/// Written as a list whose first item is the program, or as a text that is a program with none, which
/// is never split:
///
/// ```toml
/// first = ["homma", "oneshot"]
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Written", into = "Written")]
pub struct FirstCommand {
    program: String,
    args:    Vec<String>,
}

impl FirstCommand {
    /// The command of `words`, the program and then its arguments.
    ///
    /// # Errors
    /// There is no first word, or it is empty.
    pub fn new(words: Vec<String>) -> Result<Self, NoProgram> {
        let mut words = words.into_iter();
        let program = words.next().filter(|p| !p.is_empty()).ok_or(NoProgram)?;
        Ok(Self {
            program,
            args: words.collect(),
        })
    }

    /// The program, never empty.
    #[must_use]
    pub fn program(&self) -> &str {
        &self.program
    }

    /// The arguments given before the call's own.
    #[must_use]
    pub fn args(&self) -> &[String] {
        &self.args
    }

    /// The program and then each argument.
    pub fn words(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.program.as_str()).chain(self.args.iter().map(String::as_str))
    }
}

/// Both spellings `first` takes in the manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    untagged,
    expecting = "`first` is a program, or a list of a program and its arguments"
)]
enum Written {
    Program(String),
    List(Vec<String>),
}

/// A `first` that names no program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoProgram;

impl std::fmt::Display for NoProgram {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("`first` names no program: its first item is the program, and it is empty")
    }
}

impl std::error::Error for NoProgram {}

impl TryFrom<Written> for FirstCommand {
    type Error = NoProgram;

    fn try_from(written: Written) -> Result<Self, NoProgram> {
        Self::new(match written {
            Written::Program(program) => vec![program],
            Written::List(words) => words,
        })
    }
}

impl From<FirstCommand> for Written {
    fn from(first: FirstCommand) -> Self {
        if first.args.is_empty() {
            return Self::Program(first.program);
        }
        Self::List(first.words().map(str::to_string).collect())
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
            assert_eq!(held.words().collect::<Vec<_>>(), words, "{first}");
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
