//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A command as a manifest writes it: a program alone, or a program and its arguments.

use serde::{Deserialize, Serialize};

/// A command, written either as a bare program name or as an argument list.
///
/// Never a shell line: a text is the program whole, its spaces with it, and is not split.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    untagged,
    expecting = "a command is a program, or a list of a program and its arguments"
)]
pub enum Argv {
    One(String),
    Many(Vec<String>),
}

impl Argv {
    /// The words, in order. None where the list is empty.
    pub fn words(&self) -> &[String] {
        match self {
            Self::One(s) => std::slice::from_ref(s),
            Self::Many(v) => v,
        }
    }

    /// The program, to be settled in place.
    pub fn program_mut(&mut self) -> Option<&mut String> {
        match self {
            Self::One(s) => Some(s),
            Self::Many(v) => v.first_mut(),
        }
    }
}
