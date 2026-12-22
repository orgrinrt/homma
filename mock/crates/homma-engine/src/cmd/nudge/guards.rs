//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The session's other guards, run on a stopped call before it is swapped in
//! for its marker call. The host runs every hook of an event on the call it was
//! handed, so the hooks its settings files register would see only the marker;
//! the verb runs them itself, on the swapped payload, and reads each as the
//! host reads it.

mod answer;

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use answer::{Output, Said, read};
use homma_api::agent_hooks::EVERY_TOOL;
use regex::Regex;

use super::wrapper::NUDGES_PREFIX;
use crate::cmd::util::bounded;

/// What the host gives a command hook to run in where its row names none.
const HOST_TIMEOUT: Duration = Duration::from_secs(600);

/// The one hook type the verb can run as the host does.
const COMMAND: &str = "command";

/// The hook type that calls a tool of a server the host is joined to, asked what its `input` writes.
const SERVER_TOOL: &str = "mcp_tool";

/// The marks of a command hook the host starts and does not wait for.
const BACKGROUND: [&str; 2] = ["async", "asyncRewake"];

/// The shell a command hook's line is run in where its row names none.
const SHELL: &str = "sh";

/// The one shell a row may name that the verb runs.
const NAMED_SHELL: &str = "bash";

/// The failure rule under which a hook that fails decides nothing, which is also what no rule says.
const GOES_ON: &str = "continue";

/// The managed policy's file and its drop-in directory, in the platform's system directory.
const MANAGED_FILE: &str = "managed-settings.json";
const MANAGED_DROP_INS: &str = "managed-settings.d";

/// The platform's system directory of the managed policy, where it has one.
#[cfg(target_os = "linux")]
const MANAGED_DIR: Option<&str> = Some("/etc/claude-code");
#[cfg(target_os = "macos")]
const MANAGED_DIR: Option<&str> = Some("/Library/Application Support/ClaudeCode");
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
const MANAGED_DIR: Option<&str> = None;

/// Where the host's settings are read from.
#[derive(Debug, Clone)]
pub(crate) struct Settings {
    /// The settings files; one that is absent registers nothing.
    pub files:    Vec<PathBuf>,
    /// Drop-in directories, each of whose `*.json` files is read as a settings
    /// file; one that is absent registers nothing.
    pub dirs:     Vec<PathBuf>,
    /// What a hook reads as the variable `variable` names, and runs in where the
    /// payload names no `cwd` that is there.
    pub project:  PathBuf,
    /// The name of the host's variable of the project directory, which is
    /// `[start] project_variable`.
    pub variable: String,
}

impl Settings {
    /// The host's settings of the session the verb runs in: the managed policy's
    /// file and drop-ins, the user's under `CLAUDE_CONFIG_DIR`, else `~/.claude`,
    /// and the project's under the directory the variable `variable` names, which
    /// is `[start] project_variable`, else the workspace root.
    pub(crate) fn of_host(root: &Path, variable: &str) -> Settings {
        let project = std::env::var_os(variable).map_or_else(|| root.to_path_buf(), PathBuf::from);
        let user = std::env::var_os("CLAUDE_CONFIG_DIR")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".claude")));
        Settings::at(MANAGED_DIR.map(PathBuf::from), user, project, variable)
    }

    /// The settings under a managed directory, a user directory and a project, which a hook
    /// reads as the variable `variable`.
    pub(crate) fn at(
        managed: Option<PathBuf>,
        user: Option<PathBuf>,
        project: PathBuf,
        variable: &str,
    ) -> Settings {
        let mut files = Vec::new();
        let mut dirs = Vec::new();
        if let Some(m) = managed {
            files.push(m.join(MANAGED_FILE));
            dirs.push(m.join(MANAGED_DROP_INS));
        }
        if let Some(u) = user {
            files.push(u.join("settings.json"));
        }
        files.push(project.join(".claude/settings.json"));
        files.push(project.join(".claude/settings.local.json"));
        Settings {
            files,
            dirs,
            project,
            variable: variable.to_string(),
        }
    }

    /// Every settings file there is to read: the files, then each directory's
    /// `*.json` in name order. A directory that is there and cannot be listed is
    /// why not every guard can be seen.
    fn every_file(&self) -> Result<Vec<PathBuf>, String> {
        let mut all = self.files.clone();
        for dir in &self.dirs {
            let entries = match std::fs::read_dir(dir) {
                Ok(e) => e,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => return Err(format!("`{}` did not list: {e}", dir.display())),
            };
            let mut found: Vec<PathBuf> = entries
                .filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "json"))
                .collect();
            found.sort();
            all.extend(found);
        }
        Ok(all)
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
#[derive(PartialEq, Eq)]
struct Hook {
    command: String,
    /// Its argument list, with which `command` is a program started with no shell; none where
    /// `command` is a shell's line.
    args:    Option<Vec<String>>,
    /// The shell a line is run in, read only where there is no list.
    shell:   &'static str,
    timeout: Duration,
    /// Whether the call is refused where the hook fails.
    blocks:  bool,
}

/// The command hooks on `event` whose matcher takes `tool` and whose answer the
/// host waits for, one written the same twice once, or why not every guard can be seen. A
/// server's tool asked the same for both calls, on no condition, is no guard of the swap: the host
/// has asked it for the marker call.
fn hooks(settings: &Settings, event: &str, tool: &str) -> Result<Vec<Hook>, String> {
    let mut found: Vec<Hook> = Vec::new();
    for file in settings.every_file()? {
        let text = match std::fs::read_to_string(&file) {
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
            if !takes(matcher, tool).map_err(|e| {
                format!(
                    "the matcher `{matcher}` on `{event}` in `{}` does not compile: {e}",
                    file.display()
                )
            })? {
                continue;
            }
            for hook in group
                .get("hooks")
                .and_then(|h| h.as_array())
                .into_iter()
                .flatten()
            {
                let kind = hook.get("type").and_then(|t| t.as_str()).unwrap_or("");
                // the host may not have asked one with a condition, which it reads against the marker call
                if kind == SERVER_TOOL
                    && hook.get("if").is_none()
                    && hook.get("input").is_none_or(asks_the_same)
                {
                    continue;
                }
                if kind != COMMAND {
                    return Err(format!(
                        "a `{kind}` hook on `{event}` in `{}` is not one homma can run",
                        file.display()
                    ));
                }
                let marked =
                    |m: &&str| hook.get(*m).and_then(serde_json::Value::as_bool) == Some(true);
                if BACKGROUND.iter().any(marked) {
                    continue;
                }
                let command = hook.get("command").and_then(|c| c.as_str()).unwrap_or("");
                // the nudge wrapper is the hook running this
                if command.trim().is_empty() || command.contains(NUDGES_PREFIX) {
                    continue;
                }
                let unlike = |what: &str| {
                    format!(
                        "the hook `{command}` on `{event}` in `{}` {what}",
                        file.display()
                    )
                };
                let args = match hook.get("args") {
                    None => None,
                    Some(list) => {
                        Some(
                            texts(list)
                                .ok_or_else(|| unlike("has `args` that are no list of text"))?,
                        )
                    },
                };
                // the host reads no shell where there is a list
                let shell = match hook.get("shell").filter(|_| args.is_none()) {
                    None => SHELL,
                    Some(named) if named.as_str() == Some(NAMED_SHELL) => NAMED_SHELL,
                    Some(_) => return Err(unlike("names a shell homma does not run")),
                };
                let timeout = hook
                    .get("timeout")
                    .and_then(serde_json::Value::as_f64)
                    .and_then(|s| Duration::try_from_secs_f64(s).ok())
                    .unwrap_or(HOST_TIMEOUT);
                let hook = Hook {
                    command: command.to_string(),
                    args,
                    shell,
                    timeout,
                    blocks: hook
                        .get("onFailure")
                        .is_some_and(|rule| rule.as_str() != Some(GOES_ON)),
                };
                if !found.contains(&hook) {
                    found.push(hook);
                }
            }
        }
    }
    Ok(found)
}

/// The texts of `list`, or none where it is no list or holds anything else.
fn texts(list: &serde_json::Value) -> Option<Vec<String>> {
    list.as_array()?
        .iter()
        .map(|item| item.as_str().map(str::to_string))
        .collect()
}

/// Whether a server's tool is asked the same by `input` whatever the call is:
/// a table in no string of which, at any depth, the host puts a part of the
/// call for a `${`.
fn asks_the_same(input: &serde_json::Value) -> bool {
    fn fixed(value: &serde_json::Value) -> bool {
        match value {
            serde_json::Value::String(s) => !s.contains("${"),
            serde_json::Value::Array(a) => a.iter().all(fixed),
            serde_json::Value::Object(o) => o.values().all(fixed),
            _ => true,
        }
    }
    input.is_object() && fixed(input)
}

/// Whether the host's `matcher` takes `tool`, by the host's table: empty or `*`
/// every tool; only letters, digits, `_`, `-`, spaces, `,` and `|` a list of
/// names split on `|` or `,`, each trimmed; anything else an expression that
/// takes a tool it matches anywhere in the name.
///
/// # Errors
/// A matcher on the expression path that does not compile.
fn takes(matcher: &str, tool: &str) -> Result<bool, regex::Error> {
    let m = matcher.trim();
    if m.is_empty() || m == EVERY_TOOL {
        return Ok(true);
    }
    let listed = m
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | ' ' | ',' | '|'));
    if listed {
        return Ok(m.split(['|', ',']).any(|name| name.trim() == tool));
    }
    Ok(Regex::new(m)?.is_match(tool))
}

/// Run every guard on `payload`, the call with the stopped input in place, all
/// at once as the host runs them.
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
    let said: Vec<Said> = std::thread::scope(|scope| {
        let running: Vec<_> = hooks
            .iter()
            .map(|hook| scope.spawn(|| one(settings, event, &cwd, hook, &stdin)))
            .collect();
        running
            .into_iter()
            .map(|r| {
                r.join()
                    .unwrap_or_else(|_| Said::Failed("homma could not run it".to_string()))
            })
            .collect()
    });
    let mut context = Vec::new();
    let mut ask = None;
    let mut unseen = None;
    for (hook, s) in hooks.iter().zip(said) {
        match s {
            Said::Nothing => {},
            Said::Context(c) => context.push(c),
            Said::Ask(r) => ask = ask.or(Some(r)),
            Said::Refused(r) => return Guarded::Refused(r),
            Said::Failed(why) if hook.blocks => {
                return Guarded::Refused(format!(
                    "`{}` failed, and its `onFailure` refuses the call then: {why}",
                    hook.command
                ));
            },
            // a non-blocking error on the host
            Said::Failed(_) => {},
            Said::Unread(why) => {
                unseen = unseen.or_else(|| {
                    Some(format!(
                        "`{}` said what homma cannot read: {why}",
                        hook.command
                    ))
                });
            },
            Said::Rewrote => {
                unseen = unseen.or_else(|| {
                    Some(format!(
                        "`{}` rewrites the call's input itself",
                        hook.command
                    ))
                });
            },
        }
    }
    if let Some(why) = unseen {
        return Guarded::Unseen(why);
    }
    match ask {
        Some(r) => Guarded::Ask(r),
        None => Guarded::Pass(context),
    }
}

/// One guard of `event` run through the engine's bounded child, in a group of its own, so
/// nothing it leaves running holds the swap past its limit and `GRACE`. One with an argument list is
/// started with it as it is written, the project put for its variable's `${}` in each text.
fn one(settings: &Settings, event: &str, cwd: &Path, hook: &Hook, stdin: &str) -> Said {
    let mut command = match &hook.args {
        None => {
            let mut shell = Command::new(hook.shell);
            shell.arg("-c").arg(&hook.command);
            shell
        },
        Some(args) => {
            let name = format!("${{{}}}", settings.variable);
            let project = settings.project.to_string_lossy();
            let mut program = Command::new(hook.command.replace(&name, &project));
            program.args(args.iter().map(|a| a.replace(&name, &project)));
            program
        },
    };
    let child = match bounded::spawn(
        command
            .current_dir(cwd)
            .env(&settings.variable, &settings.project)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped()),
    ) {
        Ok(c) => c,
        Err(e) => return Said::Failed(format!("it did not start: {e}")),
    };
    let ran = match bounded::run(child, stdin, hook.timeout) {
        Ok(r) => r,
        Err(stopped) => return Said::Failed(stopped.reason(hook.timeout)),
    };
    let (out, err) = ran.text();
    let named = |reason: &str| {
        let reason = reason.trim();
        if reason.is_empty() {
            format!("`{}` refused it", hook.command)
        } else {
            format!("`{}` refused it: {reason}", hook.command)
        }
    };
    let output = Output::of(&out, event);
    let suspect = ran.held && !matches!(output, Output::Text);
    let said = match (ran.status.code(), output) {
        (Some(2), _) => return Said::Refused(named(&err)),
        (_, Output::Unparsed(why)) if !hook.blocks => Said::Unread(why),
        (_, Output::Unparsed(why)) => Said::Failed(why),
        // a refusal in one the host would not take is a refusal here
        (_, Output::Misshapen(json, _)) if !hook.blocks => read(&json, named),
        (_, Output::Misshapen(_, why)) => Said::Failed(why),
        (Some(0), Output::Text) => Said::Nothing,
        (Some(0), Output::Fields(json)) => read(&json, named),
        // the fields alone decide on any other end, unless a failure is what refuses
        (_, Output::Fields(json)) if !hook.blocks => read(&json, named),
        _ => Said::Failed(format!("it ended with {}", ran.status)),
    };
    match said {
        Said::Refused(_) => said,
        // the host does not honour an object while something else may still be writing beside it
        _ if suspect => Said::Refused(named("it left a process holding its output")),
        _ => said,
    }
}
