//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The rules between a command's flags, which are the command's meaning and which it refuses, each
//! in one line with exit 2. An operand may stand in a flag's place in any of them: a flag is named by
//! its long spelling and an operand by its name in angle brackets.

use std::fmt;

/// A line whose flags and operands the command cannot take together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unfit {
    /// Two of which at most one may be given.
    Both(&'static str, &'static str),
    /// One read only beside another, given without it.
    Without {
        given: &'static str,
        needs: &'static str,
    },
    /// A set given whole or not at all, given in part.
    Part(Vec<&'static str>),
    /// A set of which one must be given, with none given.
    Neither(Vec<&'static str>),
    /// Two that must differ, given the same.
    Same(&'static str, &'static str),
    /// One only the verbs of its group read, given before a word handed to a tool.
    HandedOn(&'static str),
}

/// `` `a`, `b` and `c` ``.
fn listed(names: &[&str]) -> String {
    match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => {
            let rest: Vec<String> = rest.iter().map(|name| format!("`{name}`")).collect();
            format!("{} and `{last}`", rest.join(", "))
        },
        _ => names.iter().map(|name| format!("`{name}`")).collect(),
    }
}

impl fmt::Display for Unfit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("homma: ")?;
        match self {
            Self::Both(a, b) => write!(f, "`{a}` and `{b}` cannot both be given"),
            Self::Without {
                given,
                needs,
            } => write!(f, "`{given}` is read only with `{needs}`"),
            Self::Part(set) => write!(f, "{} are given together or not at all", listed(set)),
            Self::Neither(set) => write!(f, "one of {} must be given", listed(set)),
            Self::Same(a, b) => write!(f, "`{a}` and `{b}` are the same"),
            Self::HandedOn(given) => write!(f, "`{given}` is not read by a verb of a tool"),
        }
    }
}

impl std::error::Error for Unfit {}

/// Refuses two both given.
pub fn at_most_one(a: (bool, &'static str), b: (bool, &'static str)) -> Result<(), Unfit> {
    if a.0 && b.0 {
        return Err(Unfit::Both(a.1, b.1));
    }
    Ok(())
}

/// Refuses `given` without `needs`.
pub fn only_with(given: (bool, &'static str), needs: (bool, &'static str)) -> Result<(), Unfit> {
    if given.0 && !needs.0 {
        return Err(Unfit::Without {
            given: given.1,
            needs: needs.1,
        });
    }
    Ok(())
}

/// Refuses a set given in part.
pub fn all_or_none(set: &[(bool, &'static str)]) -> Result<(), Unfit> {
    if set.iter().any(|(given, _)| *given) && !set.iter().all(|(given, _)| *given) {
        return Err(Unfit::Part(set.iter().map(|(_, name)| *name).collect()));
    }
    Ok(())
}

/// Refuses a set with none given.
pub fn one_of(set: &[(bool, &'static str)]) -> Result<(), Unfit> {
    if set.iter().any(|(given, _)| *given) {
        return Ok(());
    }
    Err(Unfit::Neither(set.iter().map(|(_, name)| *name).collect()))
}
