//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a start does with the surface's output: the host's version it hands the check of the
//! vendor's keys, and each reported miss it hands to the program `[start] file` names, once by
//! its id.

use anyhow::Result;
use homma_api::StartConfig;
use homma_core::Config;
use homma_org::surface_keys::Shown;

use super::{program, record};

/// A miss the check reported, by the key it names.
pub(crate) struct Miss {
    /// The key's levels joined by a dot, the stable id of the miss.
    pub(crate) id:   String,
    /// The line as printed.
    pub(crate) line: String,
}

/// Each line of `lines` that reports a key missing, by its key, once each.
pub(crate) fn reported(lines: &[Shown]) -> Vec<Miss> {
    let mut found: Vec<Miss> = Vec::new();
    for line in lines {
        let Ok(serde_json::Value::Array(parts)) = serde_json::to_value(line) else {
            continue;
        };
        let part = |name: &str| parts.iter().find_map(|p| p.get(name));
        let missing = part("word").and_then(|w| w.as_str()) == Some("missing");
        let levels = part("levels").and_then(|l| l.as_array()).map(|l| {
            l.iter()
                .filter_map(|v| v.as_str())
                .collect::<Vec<_>>()
                .join(".")
        });
        if let (true, Some(id)) = (missing, levels) {
            if !found.iter().any(|m| m.id == id) {
                found.push(Miss {
                    id,
                    line: line.to_string(),
                });
            }
        }
    }
    found
}

/// The first line of what the program `[start] host_version` names prints, none where the key is
/// unset, the program does not run, fails, or prints nothing.
pub(crate) fn host_version(cfg: &Config) -> Option<String> {
    let argv = cfg.start.host_version.as_ref()?;
    let out = program::command(&cfg.workspace.path, argv)?.output().ok()?;
    if !out.status.success() {
        return None;
    }
    let first = String::from_utf8_lossy(&out.stdout)
        .lines()
        .next()?
        .trim()
        .to_string();
    (!first.is_empty()).then_some(first)
}

/// Each of `misses` not yet handed on, handed to the program `start.file` names with its id and its
/// line as arguments, and its id kept in the file beside the record where the program succeeded.
/// Where the key is unset nothing is handed anywhere. Returns the lines to print, one for each
/// program that did not run or failed.
pub(crate) fn hand_on(cfg: &Config, start: &StartConfig, misses: &[Miss]) -> Result<Vec<String>> {
    let Some(argv) = &start.file else {
        return Ok(Vec::new());
    };
    let root = &cfg.workspace.path;
    let kept = record::filed_path(root)?;
    let done = record::filed(&kept)?;
    let mut said = Vec::new();
    for miss in misses.iter().filter(|m| !done.contains(&m.id)) {
        let handed = program::command(root, argv).and_then(|mut c| {
            c.arg(&miss.id)
                .arg(&miss.line)
                .status()
                .ok()
                .filter(|s| s.success())
        });
        if handed.is_some() {
            record::file(&kept, &miss.id)?;
        } else {
            said.push(format!(
                "the program `[start] file` names did not take the miss of `{}`, so it is handed \
                 again at the next start",
                miss.id
            ));
        }
    }
    Ok(said)
}
