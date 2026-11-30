//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The session's other guards, run on a stopped call before it is swapped in
//! for its marker call. The host runs every hook of an event on the call it was
//! handed, so the hooks its settings files register would see only the marker;
//! the verb runs them itself, on the swapped payload, and reads each as the
//! host reads it.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use homma_api::agent_hooks::EVERY_TOOL;
use regex::Regex;

use super::wrapper::NUDGES_PREFIX;

/// What the host gives a command hook to run in where its row names none.
const HOST_TIMEOUT: Duration = Duration::from_secs(600);

/// The one hook type the verb can run as the host does.
const COMMAND: &str = "command";

/// Where the host's settings are read from, in the order the host reads them.
#[derive(Debug, Clone)]
pub(crate) struct Settings {
    /// The settings files; one that is absent registers nothing.
    pub files:   Vec<PathBuf>,
    /// What a hook reads as `CLAUDE_PROJECT_DIR`, and runs in where the payload
    /// names no `cwd` that is there.
    pub project: PathBuf,
}

impl Settings {
    /// The host's settings of the session the verb runs in: the user's under
    /// `CLAUDE_CONFIG_DIR`, else `~/.claude`, and the project's under
    /// `CLAUDE_PROJECT_DIR`, else the workspace root.
    pub(crate) fn of_host(root: &Path) -> Settings {
        let project = std::env::var_os("CLAUDE_PROJECT_DIR")
            .map_or_else(|| root.to_path_buf(), PathBuf::from);
        let mut files = Vec::new();
        let user = std::env::var_os("CLAUDE_CONFIG_DIR")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".claude")));
        if let Some(u) = user {
            files.push(u.join("settings.json"));
        }
        files.push(project.join(".claude/settings.json"));
        files.push(project.join(".claude/settings.local.json"));
        Settings {
            files,
            project,
        }
    }
}

/// What the guards said of the swapped call.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Guarded {
    /// Every guard let it through, with what they added as context.
    Pass(Vec<String>),
    /// A guard asked the person, with its reason.
    Ask(String),
    /// A guard refused it, with its reason.
    Refused(String),
    /// Not every guard could be seen or run, with why.
    Unseen(String),
}

/// One command hook the settings register on the event for the tool.
struct Hook {
    command: String,
    timeout: Duration,
}

/// The command hooks on `event` whose matcher takes `tool`, or why not every
/// guard can be seen.
fn hooks(settings: &Settings, event: &str, tool: &str) -> Result<Vec<Hook>, String> {
    let mut found = Vec::new();
    for file in &settings.files {
        let text = match std::fs::read_to_string(file) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(format!("`{}` did not read: {e}", file.display())),
        };
        let json: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| format!("`{}` is not JSON: {e}", file.display()))?;
        if let Some(plugins) = json.get("enabledPlugins").and_then(|p| p.as_object()) {
            if let Some((name, _)) = plugins.iter().find(|(_, on)| on.as_bool() == Some(true)) {
                return Err(format!(
                    "the plugin `{name}` is turned on in `{}`, and its hooks are not listed there",
                    file.display()
                ));
            }
        }
        let groups = json
            .get("hooks")
            .and_then(|h| h.get(event))
            .and_then(|g| g.as_array());
        for group in groups.into_iter().flatten() {
            let matcher = group.get("matcher").and_then(|m| m.as_str()).unwrap_or("");
            if !takes(matcher, tool) {
                continue;
            }
            for hook in group
                .get("hooks")
                .and_then(|h| h.as_array())
                .into_iter()
                .flatten()
            {
                let kind = hook.get("type").and_then(|t| t.as_str()).unwrap_or("");
                if kind != COMMAND {
                    return Err(format!(
                        "a `{kind}` hook on `{event}` in `{}` is not one homma can run",
                        file.display()
                    ));
                }
                let command = hook.get("command").and_then(|c| c.as_str()).unwrap_or("");
                // the nudge wrapper is the hook running this
                if command.trim().is_empty() || command.contains(NUDGES_PREFIX) {
                    continue;
                }
                let timeout = hook
                    .get("timeout")
                    .and_then(serde_json::Value::as_u64)
                    .map_or(HOST_TIMEOUT, Duration::from_secs);
                found.push(Hook {
                    command: command.to_string(),
                    timeout,
                });
            }
        }
    }
    Ok(found)
}

/// Whether the host's `matcher` takes `tool`: empty or `*` every tool, else an
/// expression over the whole name.
fn takes(matcher: &str, tool: &str) -> bool {
    let m = matcher.trim();
    if m.is_empty() || m == EVERY_TOOL {
        return true;
    }
    Regex::new(&format!("^(?:{m})$")).is_ok_and(|r| r.is_match(tool))
}

/// Run every guard on `payload`, the call with the stopped input in place.
pub(crate) fn run(
    settings: &Settings,
    event: &str,
    tool: &str,
    payload: &serde_json::Value,
) -> Guarded {
    let hooks = match hooks(settings, event, tool) {
        Ok(h) => h,
        Err(why) => return Guarded::Unseen(why),
    };
    let cwd = payload
        .get("cwd")
        .and_then(|c| c.as_str())
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
        .unwrap_or_else(|| settings.project.clone());
    let stdin = payload.to_string();
    let mut context = Vec::new();
    let mut ask = None;
    for hook in &hooks {
        match one(settings, &cwd, hook, &stdin) {
            Said::Nothing => {},
            Said::Context(c) => context.push(c),
            Said::Ask(r) => ask = ask.or(Some(r)),
            Said::Refused(r) => return Guarded::Refused(r),
            Said::Rewrote => {
                return Guarded::Unseen(format!(
                    "`{}` rewrites the call's input itself",
                    hook.command
                ));
            },
        }
    }
    match ask {
        Some(r) => Guarded::Ask(r),
        None => Guarded::Pass(context),
    }
}

/// What one guard said.
enum Said {
    Nothing,
    Context(String),
    Ask(String),
    Refused(String),
    Rewrote,
}

fn one(settings: &Settings, cwd: &Path, hook: &Hook, stdin: &str) -> Said {
    let mut child = match Command::new("sh")
        .arg("-c")
        .arg(&hook.command)
        .current_dir(cwd)
        .env("CLAUDE_PROJECT_DIR", &settings.project)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        // a hook that cannot start is a non-blocking error on the host too
        Err(_) => return Said::Nothing,
    };
    // written beside the reads, so a guard that prints before it reads all of a long
    // payload does not stall either side
    if let Some(mut input) = child.stdin.take() {
        let bytes = stdin.as_bytes().to_vec();
        std::thread::spawn(move || {
            // a guard that reads none of its input closes the pipe early, which is its right
            let _ = input.write_all(&bytes);
        });
    }
    let out = drain(child.stdout.take());
    let err = drain(child.stderr.take());
    let deadline = Instant::now() + hook.timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break Some(s),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            },
        }
    };
    // an overrun is a non-blocking error on the host; what it started may still hold
    // its pipes open, so they are left to it rather than waited on
    let Some(status) = status else {
        return Said::Nothing;
    };
    let out = out.join().unwrap_or_default();
    let err = err.join().unwrap_or_default();
    let named = |reason: &str| {
        let reason = reason.trim();
        if reason.is_empty() {
            format!("`{}` refused it", hook.command)
        } else {
            format!("`{}` refused it: {reason}", hook.command)
        }
    };
    match status.code() {
        Some(2) => Said::Refused(named(&err)),
        Some(0) => read(&out, named),
        // any other end, a timeout among them, is a non-blocking error on the host
        _ => Said::Nothing,
    }
}

/// A guard's stdout read as the host reads it.
fn read(out: &str, named: impl Fn(&str) -> String) -> Said {
    let Ok(json) = serde_json::from_str::<serde_json::Value>(out.trim()) else {
        return Said::Nothing;
    };
    let text =
        |v: Option<&serde_json::Value>| v.and_then(|t| t.as_str()).unwrap_or_default().to_string();
    if json.get("continue").and_then(serde_json::Value::as_bool) == Some(false) {
        return Said::Refused(named(&text(json.get("stopReason"))));
    }
    if matches!(
        json.get("decision").and_then(|d| d.as_str()),
        Some("block" | "deny")
    ) {
        return Said::Refused(named(&text(json.get("reason"))));
    }
    let Some(specific) = json.get("hookSpecificOutput") else {
        return Said::Nothing;
    };
    if specific.get("updatedInput").is_some() {
        return Said::Rewrote;
    }
    let reason = text(specific.get("permissionDecisionReason"));
    match specific.get("permissionDecision").and_then(|d| d.as_str()) {
        Some("deny" | "defer") => return Said::Refused(named(&reason)),
        Some("ask") => return Said::Ask(reason),
        _ => {},
    }
    match specific.get("additionalContext").and_then(|c| c.as_str()) {
        Some(c) if !c.trim().is_empty() => Said::Context(c.to_string()),
        _ => Said::Nothing,
    }
}

fn drain<R: std::io::Read + Send + 'static>(from: Option<R>) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        let mut text = String::new();
        if let Some(mut r) = from {
            let mut bytes = Vec::new();
            let _ = r.read_to_end(&mut bytes);
            text = String::from_utf8_lossy(&bytes).into_owned();
        }
        text
    })
}
