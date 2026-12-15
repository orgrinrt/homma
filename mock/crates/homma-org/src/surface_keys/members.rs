//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The read of a member's own registrations: each hook a member's
//! `.claude/settings.json` runs under `.claude/hooks/`, by the hook's name,
//! with every event, matcher, program and argument list it is run with, and
//! the matchers a hook's own body names where nothing registers it. The
//! engine writes a wrapper for each hook from what this read gives, and the
//! registrations of those wrappers reach the place writer only through the
//! read of the wrappers homma wrote, [`super::Wrappers`].

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_json::Value;

/// What a registration's command runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookCall {
    /// The hook file, by its name under `.claude/hooks/`.
    pub name:   String,
    /// The words before the hook's path, which the host runs it with. Empty
    /// where the host runs the file itself.
    pub runner: String,
    /// Whatever followed the hook's path, as it was written.
    pub args:   String,
}

/// The hook a command runs: the first word reaching into `.claude/hooks/`,
/// whatever prefix it reaches it through, a relative path, the host's
/// project-root placeholder or an absolute one. None for a command running
/// nothing there, or something in a directory below it.
pub fn hook_call(cmd: &str) -> Option<HookCall> {
    let mut rest = cmd.trim_start();
    let mut before: Vec<&str> = Vec::new();
    while !rest.is_empty() {
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let (word, after) = rest.split_at(end);
        let after = after.trim_start();
        if word.contains(".claude/hooks/") {
            let bare: String = word.chars().filter(|c| *c != '"' && *c != '\'').collect();
            let (_, name) = bare.rsplit_once(".claude/hooks/")?;
            if name.is_empty() || name.contains('/') {
                return None;
            }
            return Some(HookCall {
                name:   name.to_string(),
                runner: before.join(" "),
                args:   after.trim_end().to_string(),
            });
        }
        before.push(word);
        rest = after;
    }
    None
}

/// Every hook a settings document registers, as its event, its matcher (empty
/// where the entry names none) and its command line, in the order the
/// document gives them. The one walk of a settings file's `hooks` table.
pub fn settings_registrations(v: &Value) -> Vec<(&str, &str, &str)> {
    let mut out = Vec::new();
    let Some(events) = v.get("hooks").and_then(|h| h.as_object()) else {
        return out;
    };
    for (event, entries) in events {
        for entry in entries.as_array().into_iter().flatten() {
            let matcher = entry.get("matcher").and_then(|m| m.as_str()).unwrap_or("");
            let hooks = entry.get("hooks").and_then(|h| h.as_array());
            for h in hooks.into_iter().flatten() {
                if let Some(cmd) = h.get("command").and_then(|c| c.as_str()) {
                    out.push((event.as_str(), matcher, cmd));
                }
            }
        }
    }
    out
}

/// One place a member's `settings.json` calls a hook from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberRegistration {
    pub event:   String,
    /// Empty where the registration named none.
    pub matcher: String,
    /// Whatever followed the hook's path on its command line, carried onto the
    /// wrapper's command so the hook still receives it.
    pub args:    String,
    /// Whatever preceded it, the program the host runs the hook with, which
    /// the wrapper runs it with in turn. Empty where the host runs the file.
    pub runner:  String,
}

/// Map each hook file the member's settings file at `path` calls, by its name
/// under `.claude/hooks/`, to every event, matcher and argument list it is
/// called with: every event, and a registration naming no matcher as much as
/// one naming one. A command running nothing under `.claude/hooks/` is not
/// about a hook file and is left out; a file that is not there or does not
/// parse gives none.
pub fn member_registrations(path: &Path) -> BTreeMap<String, Vec<MemberRegistration>> {
    let mut out: BTreeMap<String, Vec<MemberRegistration>> = BTreeMap::new();
    let Ok(content) = fs::read_to_string(path) else {
        return out;
    };
    let Ok(v) = serde_json::from_str::<Value>(&content) else {
        return out;
    };
    for (event, matcher, cmd) in settings_registrations(&v) {
        let Some(call) = hook_call(cmd) else {
            continue;
        };
        let r = MemberRegistration {
            event:   event.to_string(),
            matcher: matcher.to_string(),
            args:    call.args,
            runner:  call.runner,
        };
        let regs = out.entry(call.name).or_default();
        if !regs.contains(&r) {
            regs.push(r);
        }
    }
    out
}

/// The matchers a hook's `# @matchers: ...` line names within its first
/// twenty lines, where it names any.
pub fn matchers_named_in(path: &Path) -> Option<Vec<String>> {
    let content = fs::read_to_string(path).ok()?;
    for line in content.lines().take(20) {
        let l = line.trim_start_matches(|c: char| c == '#' || c.is_whitespace());
        if let Some(rest) = l.strip_prefix("@matchers:") {
            let names: Vec<String> = rest
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            if !names.is_empty() {
                return Some(names);
            }
        }
    }
    None
}
