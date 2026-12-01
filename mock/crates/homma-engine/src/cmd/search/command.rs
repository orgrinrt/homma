//! The command the search asks, and what it answers: the arguments a search hands it, the run, and
//! the one output version homma reads, in homma's own types of that shape.
//!
//! The command opens, refreshes, asks and fuses; homma reads its answer and nothing else, and never
//! falls back to a reader of its own.

use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;

use serde::Deserialize;

use super::discover::Place;
use super::preset::Asked;

/// The output version homma reads, handed as `--json` and checked on every answer.
pub const OUTPUT: u32 = 1;

/// The command's answer, output version 1.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Answer {
    pub output:   u32,
    pub words:    String,
    pub listing:  bool,
    /// Days since 1970-01-01 as the command counted them.
    pub today:    i64,
    /// The embedder the command brought, and why not where it did not load.
    pub embedder: Embedder,
    pub hits:     Vec<Hit>,
    pub indexes:  Vec<Index>,
}

/// The embedder the command brought.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Embedder {
    pub model:  String,
    pub loaded: bool,
    pub why:    Option<String>,
}

/// One hit.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Hit {
    pub index:   String,
    pub path:    String,
    pub line:    usize,
    pub class:   Option<String>,
    /// The day it was written, where the index knows.
    pub day:     Option<i64>,
    /// The day it last changed, where the index knows.
    pub changed: Option<i64>,
    pub excerpt: String,
    pub rank:    usize,
    pub score:   f64,
    pub copies:  Vec<Copy>,
}

/// The same document in another index.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Copy {
    pub index: String,
    pub path:  String,
}

/// One index handed over, and how it took the question.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Index {
    pub name:      String,
    pub answered:  bool,
    pub documents: Option<usize>,
    pub model:     Option<String>,
    /// `meaning` or `words`, where it was asked.
    pub asked_by:  Option<String>,
    pub state:     State,
    pub caveats:   Vec<String>,
    /// Why it did not answer.
    pub why:       Option<String>,
}

/// An index's state, as the command says it.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum State {
    NotBuilt,
    OtherFormat {
        field:  String,
        stored: u32,
        reads:  u32,
    },
    Current,
    Refreshed {
        added:   usize,
        changed: usize,
        removed: usize,
        commits: usize,
    },
    Behind {
        files:   usize,
        commits: usize,
        why:     Option<String>,
    },
    Unknown {
        why: String,
    },
    Refused {
        why: String,
    },
}

/// The command's refusal of a caller of another output version: the three fields every version
/// keeps.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct Refusal {
    output:  u32,
    asked:   u32,
    refused: String,
}

/// The arguments a search hands the command: each place that is not shut as `--index`, in the
/// order given, the refresh, the version, the limit, the fields as flags, and after `--` the words as
/// one argument, the question as asked.
#[must_use]
pub fn args(places: &[&Place], asked: &Asked, limit: usize) -> Vec<String> {
    let mut args = vec!["search".to_string()];
    for p in places {
        args.push(format!("--index={}={}", p.name, p.index.display()));
    }
    args.push("--refresh".to_string());
    args.push(format!("--json={OUTPUT}"));
    args.push(format!("--limit={limit}"));
    for (field, values) in &asked.fields {
        for value in values {
            match value.as_str() {
                "true" => args.push(format!("--{field}")),
                "false" => {},
                _ => args.push(format!("--{field}={value}")),
            }
        }
    }
    args.push("--".to_string());
    if !asked.words.trim().is_empty() {
        args.push(asked.words.clone());
    }
    args
}

/// Run `command` with `args` in `root` and read its answer.
///
/// # Errors
/// A command that cannot be started, naming it; a refusal of the version, in the command's
/// sentence; a run that exits non-zero with no answer, in what it said on stderr; and an answer
/// that does not read as the version homma reads.
pub fn run(command: &str, root: &Path, args: &[String]) -> Result<Answer, String> {
    let out = match Command::new(command).args(args).current_dir(root).output() {
        Ok(out) => out,
        Err(e) if e.kind() == ErrorKind::NotFound => {
            return Err(format!(
                "the search asks `{command}`, which is not installed here; the stand-up installs \
                 it, and `[search] command` names another"
            ));
        },
        Err(e) => return Err(format!("`{command}` could not be started: {e}")),
    };
    let stdout = String::from_utf8_lossy(&out.stdout);
    read(
        command,
        &stdout,
        out.status.success(),
        &String::from_utf8_lossy(&out.stderr),
    )
}

/// Read what `command` printed: the answer of the version homma reads, or why there is none.
///
/// # Errors
/// As [`run`], past the start.
pub fn read(command: &str, stdout: &str, succeeded: bool, stderr: &str) -> Result<Answer, String> {
    if let Ok(refusal) = serde_json::from_str::<Refusal>(stdout) {
        return Err(format!(
            "`{command}` writes output version {} and homma reads {}: {}",
            refusal.output, refusal.asked, refusal.refused
        ));
    }
    if !succeeded {
        let said = stderr.trim();
        return Err(if said.is_empty() {
            format!("`{command}` failed and said nothing")
        } else {
            said.to_string()
        });
    }
    let answer: Answer = serde_json::from_str(stdout).map_err(|e| {
        format!("`{command}` answered with something that is not output version {OUTPUT}: {e}")
    })?;
    if answer.output != OUTPUT {
        return Err(format!(
            "`{command}` answered output version {} and homma reads {OUTPUT}",
            answer.output
        ));
    }
    Ok(answer)
}
