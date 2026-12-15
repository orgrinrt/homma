//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The fields of a prompt: a line that opens with `<name>:` and holds the value after it, trimmed.
//! `homma start field <name>` prints one the accepted prompt carried.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::Result;
use homma_core::Config;

use super::record::{self, Record};
use crate::cmd::Outcome;

/// The fields of `text` that `names` lists, each by its name. Two lines of one name are refused,
/// naming it.
///
/// # Errors
/// The name two lines of the text hold.
pub(crate) fn read(text: &str, names: &[&str]) -> Result<BTreeMap<String, String>, String> {
    let mut found = BTreeMap::new();
    for line in text.lines() {
        for name in names {
            let Some(value) = line
                .strip_prefix(*name)
                .and_then(|rest| rest.strip_prefix(':'))
            else {
                continue;
            };
            if found
                .insert((*name).to_string(), value.trim().to_string())
                .is_some()
            {
                return Err((*name).to_string());
            }
        }
    }
    Ok(found)
}

/// The fields of `wanted` that `found` does not hold, in the order wanted.
pub(crate) fn missing<'a>(found: &BTreeMap<String, String>, wanted: &'a [String]) -> Vec<&'a str> {
    wanted
        .iter()
        .map(String::as_str)
        .filter(|name| !found.contains_key(*name))
        .collect()
}

/// The refusal of a prompt lacking `names`: one line naming each.
pub(crate) fn lacking(names: &[&str]) -> String {
    let named: Vec<String> = names.iter().map(|n| format!("`{n}`")).collect();
    format!(
        "the prompt is refused: it lacks the field{} {}",
        if names.len() == 1 { "" } else { "s" },
        named.join(", ")
    )
}

/// `homma start field <name>`: the value the accepted prompt carried for the field, printed, or
/// exit 1 where it carried none.
///
/// # Errors
/// The record cannot be read.
pub fn field(cfg: &Config, dir: Option<&Path>, name: &str) -> Result<Outcome> {
    let Some(path) = record::path(cfg, dir)? else {
        return Ok(Outcome::Exit(1));
    };
    Ok(
        match Record::read(&path)?.and_then(|r| r.fields.get(name).cloned()) {
            Some(value) => {
                println!("{value}");
                Outcome::Ok
            },
            None => Outcome::Exit(1),
        },
    )
}
