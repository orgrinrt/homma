//! The one-shot model as a command: one print-mode run, isolated from every session.
//!
//! The run gets no tools, safe mode, no setting sources, no MCP servers, no slash commands and no
//! session kept, the rules and the brief as its whole system prompt and the content on stdin, in a
//! fresh empty directory so no instruction file beside it is read. The system prompt goes in a file
//! outside that directory, named by `--system-prompt-file`, so it is not in the command's arguments.
//! Its answer is read from its JSON result. The pass reads no credential: the command finds its own in
//! the environment it inherits. The run is the engine's bounded run of a child.
//!
//! [`Asked`] is what a caller builds: the command, behind the one `[summary] first` names where it
//! names one. That one is run the same way, with its own arguments before the call's, and where it
//! is `homma` it is the engine's own executable: the empty directory holds no workspace for a
//! launcher to find.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use homma_api::{CANNOT_SERVE, FirstCommand, ONESHOT_KEY_VAR, SUMMARY_LIMIT, SummaryConfig};
use kolli::Command as _;
use serde::Deserialize;

use super::OneShot;
use crate::cli::Homma;
use crate::cmd::more::quoted::spelled;
use crate::cmd::util::bounded;

/// How many characters of a failed call's words its reason keeps.
pub const REASON: usize = 200;

/// The command and the model it is asked to use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    pub program: String,
    pub model:   String,
    pub limit:   Duration,
}

impl From<&SummaryConfig> for Command {
    fn from(s: &SummaryConfig) -> Self {
        Self {
            program: s.command.clone(),
            model:   s.model.clone(),
            limit:   SUMMARY_LIMIT,
        }
    }
}

impl Command {
    /// The arguments of one call whose whole system prompt is in the file at `system`.
    #[must_use]
    pub fn args(&self, system: &Path) -> Vec<String> {
        [
            "-p",
            "--model",
            &self.model,
            "--tools",
            "",
            "--safe-mode",
            "--setting-sources",
            "",
            "--strict-mcp-config",
            "--disable-slash-commands",
            "--no-session-persistence",
            "--output-format",
            "json",
            "--system-prompt-file",
            &system.display().to_string(),
        ]
        .iter()
        .map(|s| (*s).to_string())
        .collect()
    }
}

/// The part of the JSON result read.
#[derive(Deserialize)]
struct Answer {
    #[serde(default)]
    is_error: bool,
    result:   Option<String>,
}

impl OneShot for Command {
    fn ask(&self, system: &str, content: &str) -> Result<String, String> {
        // A key the first command found spent is no other program's to spend.
        let mut command = std::process::Command::new(&self.program);
        command.env_remove(ONESHOT_KEY_VAR);
        run(
            command,
            |prompt| self.args(prompt),
            system,
            content,
            self.limit,
        )
        .map_err(End::into_reason)
    }
}

/// The command asked before [`Command`], and the model it is asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
struct First {
    command: FirstCommand,
    model:   String,
    limit:   Duration,
}

impl First {
    fn args(&self, system: &Path) -> Vec<String> {
        let mut args = self.command.args().to_vec();
        args.extend([
            "--model".to_string(),
            self.model.clone(),
            "--system-prompt-file".to_string(),
            system.display().to_string(),
        ]);
        args
    }

    /// The program as the system starts it: the engine's own executable where it is the engine's
    /// command.
    fn program(&self) -> std::io::Result<PathBuf> {
        if self.command.program() == Homma::NAME {
            return std::env::current_exe();
        }
        Ok(PathBuf::from(self.command.program()))
    }

    /// The program and its arguments, as a line names them.
    fn named(&self) -> String {
        self.command.words().join(" ")
    }

    fn ask(&self, system: &str, content: &str) -> Result<String, End> {
        let program = self.program().map_err(|e| {
            End::CannotServe(format!("the engine's own executable is not found: {e}"))
        })?;
        run(
            std::process::Command::new(program),
            |prompt| self.args(prompt),
            system,
            content,
            self.limit,
        )
    }
}

/// What makes the pass's calls: [`Command`], and before it the command `[summary] first` names,
/// until that one says it cannot serve.
#[derive(Debug)]
pub struct Asked {
    first:   Option<First>,
    command: Command,
    /// Set once the first command could not serve, so it is asked, and that is said, once a run.
    passed:  Cell<bool>,
}

impl From<&SummaryConfig> for Asked {
    fn from(s: &SummaryConfig) -> Self {
        Self {
            first:   s.asked_first().map(|(command, model)| {
                First {
                    command: command.clone(),
                    model:   model.to_string(),
                    limit:   SUMMARY_LIMIT,
                }
            }),
            command: Command::from(s),
            passed:  Cell::new(false),
        }
    }
}

impl OneShot for Asked {
    fn ask(&self, system: &str, content: &str) -> Result<String, String> {
        if let Some(first) = self.first.as_ref().filter(|_| !self.passed.get()) {
            match first.ask(system, content) {
                Err(End::CannotServe(why)) => {
                    self.passed.set(true);
                    eprintln!(
                        "summary: `{}` cannot serve, so `{}` is asked: {why}",
                        first.named(),
                        self.command.program
                    );
                },
                ended => return ended.map_err(End::into_reason),
            }
        }
        self.command.ask(system, content)
    }
}

#[cfg(test)]
#[path = "call_tests.rs"]
mod tests;

/// Why a run gave no answer, in a line.
enum End {
    /// It did not start, or ended with [`CANNOT_SERVE`].
    CannotServe(String),
    /// Any other end.
    Failed(String),
}

impl End {
    fn into_reason(self) -> String {
        match self {
            Self::CannotServe(why) | Self::Failed(why) => why,
        }
    }
}

/// One run of `command` with the arguments `args` gives for the system prompt's file: its answer,
/// or how it ended without one.
fn run(
    mut command: std::process::Command,
    args: impl FnOnce(&Path) -> Vec<String>,
    system: &str,
    content: &str,
    limit: Duration,
) -> Result<String, End> {
    let failed = |what: &str, e: std::io::Error| End::Failed(format!("{what}: {e}"));
    // Two directories: the run's own stays empty, and the prompt's file sits in the other.
    let dir = tempfile::tempdir().map_err(|e| failed("no empty directory to run in", e))?;
    let held = tempfile::tempdir().map_err(|e| failed("no place for the system prompt", e))?;
    let prompt = held.path().join("system-prompt");
    std::fs::write(&prompt, system)
        .map_err(|e| failed("the system prompt could not be written", e))?;
    let program = command.get_program().to_string_lossy().into_owned();
    let child = bounded::spawn(
        command
            .args(args(&prompt))
            .current_dir(dir.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped()),
    )
    .map_err(|e| End::CannotServe(format!("`{program}` did not start: {e}")))?;
    // Held until the call has ended: a caller that stops homma before that ends the call too.
    let _guard = bounded::guard::Guard::over(&child);
    let ran = bounded::run(child, content, limit)
        .map_err(|s| End::Failed(format!("the call: {}", s.reason(limit))))?;
    let (stdout, stderr) = ran.text();
    let said = || first_line(if stderr.trim().is_empty() { &stdout } else { &stderr });
    if ran.status.code() == Some(i32::from(CANNOT_SERVE)) {
        return Err(End::CannotServe(said()));
    }
    let status = ran.status.success();
    let answer: Option<Answer> = stdout
        .lines()
        .rev()
        .find_map(|l| serde_json::from_str(l.trim()).ok());
    match answer {
        Some(Answer {
            is_error: false,
            result: Some(r),
        }) if status => Ok(r),
        Some(Answer {
            result: Some(r),
            ..
        }) => Err(End::Failed(first_line(&r))),
        _ if !status => Err(End::Failed(said())),
        _ => {
            Err(End::Failed(
                "the command printed no JSON result".to_string(),
            ))
        },
    }
}

/// The first line that says anything, at most [`REASON`] characters, and nothing in it that a reader or a
/// terminal takes for the end of it.
fn first_line(text: &str) -> String {
    let line = text
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("the command said nothing");
    spelled(&line.chars().take(REASON).collect::<String>())
}
