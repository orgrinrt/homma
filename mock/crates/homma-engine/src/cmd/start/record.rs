//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The start record: one file in the git directory of the tree a start ran in, the binding record
//! lying under the clone's common one, that every verb of a start reads. A start writes it before
//! anything else it does, so none means no start ran in that tree.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use homma_core::Config;
use homma_core::release::git;
use homma_org::agents::Digest;
use serde::{Deserialize, Serialize};

use crate::files::Lock;

/// Where the record lies under the common git directory.
const RECORD: &str = "homma/start.toml";

/// How long a change of the record waits for another's: the record's wait, which the bounded take
/// of the tree's queue lock shares.
pub(crate) const LOCK_WAIT: std::time::Duration = std::time::Duration::from_secs(5);

/// Where the start record of the tree whose git directory is `git_dir` lies.
pub(crate) fn record_in(git_dir: &Path) -> PathBuf {
    git_dir.join(RECORD)
}

/// Where the rehearsal's file lies under the git directory of its tree, beside the record.
const REHEARSAL: &str = "homma/start-rehearsal.txt";

/// Where the rehearsal's file of the tree whose git directory is `git_dir` lies.
pub(crate) fn rehearsal_in(git_dir: &Path) -> PathBuf {
    git_dir.join(REHEARSAL)
}

/// Who holds the lock of the record, for the refusal.
const WRITER: &str = "a verb of `homma start`";

/// Where the ids of the failures handed on lie, beside the record.
const FILED: &str = "homma/start-filed";

/// Where the failures owed lie, beside the record.
const OWED: &str = "homma/start-owed.toml";

/// Where the file of the hand-on lock lies, beside the record.
const HAND_LOCK: &str = "homma/start-hand-on.lock";

/// Where a start was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Refused {
    /// A layer of the config does not read.
    Config,
    /// The payload is refused.
    Payload,
    /// The bind is refused.
    Bind,
    /// The surface the record holds is refused, at a start that keeps the binding.
    Surface,
}

/// What became of a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Outcome {
    /// The process of the steps has not reached it.
    Pending,
    /// It runs.
    Running,
    /// It exited 0.
    Passed,
    /// It failed and its row says `report`: it counts as passed, and its failure is said.
    Reported,
    /// It exited otherwise.
    Failed,
    /// It exited 2 and stopped the start.
    Stopped,
    /// Named and not run: it waits on a step that failed or holds no pass, or the start stopped.
    NotRun,
    /// It lies in the second part of the plan and no prompt has started it.
    Waits,
}

impl Outcome {
    /// How bad it is: a stop before a failure, a failure before a run, a run before a wait on
    /// a prompt, which comes before a pass.
    const fn rank(self) -> u8 {
        match self {
            Self::Passed | Self::Reported => 0,
            Self::Waits => 1,
            Self::Pending | Self::Running => 2,
            Self::Failed | Self::NotRun => 3,
            Self::Stopped => 4,
        }
    }
}

/// A step the start names: its outcome, the seconds it took and the lines it keeps, which for a
/// step not run is the one line naming why.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Step {
    /// The step row's id.
    pub(crate) id:            String,
    /// What became of it.
    pub(crate) outcome:       Outcome,
    /// When it began, none where it has not begun or was written before the time was kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) began:         Option<String>,
    /// How long it ran.
    #[serde(default)]
    pub(crate) seconds:       f64,
    /// Its kept lines.
    #[serde(default)]
    pub(crate) kept:          Vec<String>,
    /// Owed by a run whose process ended before it, as a start that kept the binding found it: no
    /// process of a later start's steps runs it, and only a start that binds runs it again.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) left:          bool,
    /// Its check found what it puts in place there and current, so its run was not made.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) current:       bool,
    /// Its check was not run: the record of checks passed held its pass, and everything that pass
    /// rests on was as held, so the step is recorded current and cached.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) cached:        bool,
    /// How long its check ran, both runs of it together, none for a step with no check or one whose
    /// check was not run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) check_seconds: Option<f64>,
    /// A reported step's line was printed by a prompt or by a start that kept the binding.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) printed:       bool,
}

impl Step {
    /// A step of `id` that holds `outcome` and nothing else.
    pub(crate) fn of(id: &str, outcome: Outcome) -> Self {
        Self {
            id: id.to_string(),
            outcome,
            began: None,
            seconds: 0.0,
            kept: Vec::new(),
            left: false,
            current: false,
            cached: false,
            check_seconds: None,
            printed: false,
        }
    }

    /// The step `id` begun now: running, with the time.
    pub(crate) fn begun(id: &str) -> Self {
        Self {
            began: Some(jiff::Timestamp::now().to_string()),
            ..Self::of(id, Outcome::Running)
        }
    }
}

/// Where the file of the output of the step `id` lies for the record at `record`: beside it, named
/// by the id where it is a plain name and by the digest of the id where it is not, so no id names a
/// path outside the directory.
pub(crate) fn step_file(record: &Path, id: &str) -> PathBuf {
    let plain = !id.is_empty()
        && id != "."
        && id != ".."
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    let name = if plain {
        id.to_string()
    } else {
        blake3::hash(id.as_bytes()).to_hex()[.. 16].to_string()
    };
    record.with_file_name(format!("start-step.{name}.out"))
}

/// A start stopped: the one line it says, and the step that made it where a step did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Stopped {
    /// The one line of the stop.
    pub(crate) line: String,
    /// The step that exited 2, none for a stopping miss of the surface.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) step: Option<String>,
}

/// The record of a start. Tables come last, as the format wants.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Record {
    /// The run count: raised by a start that binds, which begins the record afresh, and kept by one
    /// that keeps the binding. A step's outcome is written only under the count it was taken under.
    pub(crate) run:         u64,
    /// Where a refusal was made, none where nothing was refused.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) refused:     Option<Refused>,
    /// The session's id the latest start that carried one handed, the payload's field `[start]
    /// session_field` names. A start whose payload lacks it leaves it as it was, and a start that
    /// binds begins the record afresh keeping it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) session:     Option<String>,
    /// The digest of the bytes of the clone's binding record as the start left it, none where the
    /// clone had no binding record. A binding record that now has other bytes was written by a bind
    /// from another tree since, which holds this tree until a start here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) binding:     Option<Digest>,
    /// Every cause of a refusal at the surface, one line each, in the order of part 3.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) causes:      Vec<String>,
    /// Each drift and each miss part 3 of the latest start named, by its kind. Every start replaces
    /// it with what its own part 3 named, one that keeps the binding too, so it is what the latest
    /// start saw and a drift mended and seen again is not hidden by an older entry.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) named:       Vec<String>,
    /// The sources of the start that began the record and of each later start that kept the
    /// binding, in order.
    pub(crate) sources:     Vec<String>,
    /// A prompt was accepted.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(crate) accepted:    bool,
    /// A prompt let a session with no binding through, so no prompt of the start is read for a
    /// role from then on.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(crate) let_through: bool,
    /// The repositories the seat reads, a pushed one among them.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) reads:       Vec<String>,
    /// The repositories the seat pushes to.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) pushes:      Vec<String>,
    /// The lines the start prints after its steps, once each, which the process of the steps has
    /// no output to print and `wait` prints.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) closing:     Vec<String>,
    /// What the process of this tree's steps said of the file of the clone's run lock as it took
    /// the lock: a group a run that ended left there, ended or left, or a file that did not read.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) ended_runs:  Vec<String>,
    /// The line saying that nothing under the roots is listed, where a start that binds has roots
    /// and no `[start] found_seconds`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) unlisted:    Option<String>,
    /// The start stopped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) stopped:     Option<Stopped>,
    /// The fields of the accepted prompt, by name.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) fields:      BTreeMap<String, String>,
    /// The removals a class of the seat keeps that another gives, none of which runs, each with the
    /// classes that keep it.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) kept:        BTreeMap<String, Vec<String>>,
    /// The steps the start names, in the plan's order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) steps:       Vec<Step>,
    /// The removals a start that binds runs, in the order of their ids.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) removals:    Vec<super::removed::Removal>,
    /// The listing of what is found under the roots, where a start that binds runs one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) found:       Option<super::removed::Found>,
    /// The repositories the start could not clone, each with the one line it printed for it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) uncloned:    Vec<Uncloned>,
    /// The starts that wrote their source and have not yet held the tree's start lock, so a start
    /// that binds keeps their sources when it begins the record afresh.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) waiting:     Vec<Waiting>,
}

/// A start that wrote its source into the record and waits on the tree's start lock.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Waiting {
    /// What tells this start's entry from every other's: its process and the moment it wrote.
    pub(crate) token:  String,
    /// Its source.
    pub(crate) source: String,
}

/// A token no other start's entry holds: the process and the moment, to the nanosecond.
pub(crate) fn token() -> String {
    format!(
        "{}-{}",
        std::process::id(),
        jiff::Timestamp::now().as_nanosecond()
    )
}

/// A repository the start could not clone, and the line it printed for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Uncloned {
    /// The repository row's id.
    pub(crate) id:   String,
    /// The one line printed for it.
    pub(crate) line: String,
}

/// What a record answers with: the worst of what it holds.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum State {
    /// The start was refused where `Refused` says.
    Refused(Refused),
    /// The start stopped.
    Stopped(Stopped),
    /// A removal failed or the run refused it, the first of them by its id: it counts as a step
    /// whose failure nothing qualifies.
    RemovalFailed(String),
    /// A step failed or was not run, the first of them by its id and outcome.
    Failed(String, Outcome),
    /// The steps run.
    Running,
    /// Steps wait on a prompt.
    Waits,
    /// Every step passed, or there is none to run.
    Passed,
}

/// The tree a verb of a start judges, the clone's own or a linked worktree of it, and where its
/// records lie in its own git directory.
pub(crate) struct Judged {
    /// The tree git resolved.
    tree:      git::work_tree::WorkTree,
    /// The workspace directory as it lies in the tree: the tree's root joined with the path from the
    /// clone's own tree root to the directory its manifest lies in, none where that path is not known.
    workspace: Option<PathBuf>,
}

impl Judged {
    /// The root of the tree, which a start writes the places and the agent files of.
    pub(crate) fn root(&self) -> &Path {
        self.tree.root()
    }

    /// The workspace directory as it lies in this tree, which a repair `held` names is run over.
    pub(crate) fn workspace(&self) -> Option<&Path> {
        self.workspace.as_deref()
    }

    /// The tree's own git directory, where its records and its locks lie.
    pub(crate) fn git_dir(&self) -> &Path {
        self.tree.git_dir()
    }

    /// The clone's common git directory, where the binding record and the clone's run lock lie.
    pub(crate) fn common_dir(&self) -> &Path {
        self.tree.common_dir()
    }

    /// Where the tree's start record lies.
    pub(crate) fn record(&self) -> PathBuf {
        record_in(self.tree.git_dir())
    }

    /// Where the ids of the failures handed on lie for the tree.
    pub(crate) fn filed(&self) -> PathBuf {
        self.tree.git_dir().join(FILED)
    }

    /// Where the failures owed lie for the tree.
    pub(crate) fn owed(&self) -> PathBuf {
        self.tree.git_dir().join(OWED)
    }

    /// Where the file of the tree's hand-on lock lies.
    pub(crate) fn hand_lock(&self) -> PathBuf {
        self.tree.git_dir().join(HAND_LOCK)
    }

    /// Where the rehearsal's file lies for the tree.
    pub(crate) fn rehearsal(&self) -> PathBuf {
        rehearsal_in(self.tree.git_dir())
    }
}

/// The directory the manifest of the clone lies in, as it lies in `tree`: `tree`'s root joined with
/// the path from the clone's own tree `own` to `clone`, nothing joined where the manifest lies at the
/// root. None where `clone` does not lie under `own`'s root, which only a link through the clone's
/// own directory can bring about.
fn workspace_in(
    tree: &git::work_tree::WorkTree,
    own: &git::work_tree::WorkTree,
    clone: &Path,
) -> Option<PathBuf> {
    let resolve = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let rel = resolve(clone)
        .strip_prefix(resolve(own.root()))
        .ok()?
        .to_path_buf();
    Some(if rel.as_os_str().is_empty() {
        tree.root().to_path_buf()
    } else {
        tree.root().join(rel)
    })
}

/// The tree a verb of a start judges: the innermost one git resolves from the directory the variable
/// `[start] project_variable` names wherever that variable is set to a directory, else from the
/// directory `--dir` names, which is `dir` where the command line gave the option, else from the
/// working directory, which is the case of a run by hand. `--dir` keeps naming the workspace for
/// every command; a verb of a start takes its tree from it only where no variable names one. The
/// host's hooks page gives a handler's working directory as the session's current one, which follows
/// the session into another tree, and the variable as the project's root where the session started.
///
/// The tree is the clone's own or a linked worktree of it, which is a tree whose common git
/// directory is the clone's. The clone is located first, and must be a work tree git reads; a
/// manifest in a subdirectory of its repository has that repository's tree, unless the manifest's
/// directory holds a `.git` git passed over for it. Where git answers that the directory lies in a tree of another repository, a member under
/// the clone's root among them, or in no work tree, none is judged and nothing of a start is
/// written there. Where git cannot say, the directory being gone, git failing for a cause of its
/// own, the clone being no tree git reads, or the directory lying in a worktree the clone keeps that
/// git does not resolve from there, that is an error, so no verb passes on it.
///
/// # Errors
/// As the paragraph above says, or git cannot be started.
pub(crate) fn judged(cfg: &Config, dir: Option<&Path>) -> Result<Option<Judged>> {
    let clone = cfg.workspace.path.as_path();
    let variable = cfg.start.project_variable();
    // The clone first: a clone git cannot read is no tree of no repository, whatever the directory
    // judged answers, and its tree is what every answer below is compared with.
    let own = git::work_tree::locate(clone)
        .with_context(|| format!("git cannot say which tree the clone {} is", clone.display()))?
        .with_context(|| {
            format!(
                "git answers that the clone {} lies in no work tree: git does not read it as a \
                 repository",
                clone.display()
            )
        })?;
    // A manifest may lie in a subdirectory of its repository, which is then the clone's tree. Only
    // where the clone's own directory holds a `.git` that git passed over for a tree around it is
    // that tree not the clone's.
    let own_git = clone.join(".git");
    if !same_dir(own.root(), clone) && std::fs::symlink_metadata(&own_git).is_ok() {
        anyhow::bail!(
            "git reads the clone {} as part of the tree {}, passing over {}, which it does not read \
             as a repository",
            clone.display(),
            own.root().display(),
            own_git.display()
        );
    }
    let from = match std::env::var_os(variable).filter(|v| !v.is_empty()) {
        Some(dir) => {
            let dir = PathBuf::from(dir);
            let what = match std::fs::metadata(&dir) {
                Ok(meta) if meta.is_dir() => None,
                Ok(_) => Some("which is no directory"),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some("which is not there"),
                Err(_) => Some("which cannot be read"),
            };
            if let Some(what) = what {
                return Err(anyhow::Error::new(NoProjectDirectory(format!(
                    "`{variable}` names {}, {what}, so the tree to judge is not known",
                    dir.display()
                ))));
            }
            dir
        },
        None => {
            match dir {
                Some(dir) => dir.to_path_buf(),
                None => {
                    std::env::current_dir().context(
                        "the working directory of the verb is not there, so the tree to judge is \
                         not known",
                    )?
                },
            }
        },
    };
    let tree = git::work_tree::locate(&from)
        .with_context(|| format!("git cannot say which tree {} lies in", from.display()))?;
    if let Some(tree) = tree.as_ref().filter(|t| t.common_dir() == own.common_dir()) {
        return Ok(Some(Judged {
            workspace: workspace_in(tree, &own, clone),
            tree:      tree.clone(),
        }));
    }
    // Not the clone's by what git says from the directory: a tree of another repository or no work
    // tree, unless the directory lies in a worktree the clone keeps and git resolved no tree inside
    // that worktree, which is a worktree of the clone that git cannot read from there. A directory in
    // the clone's git directory, a worktree's own among it, is no work tree by git's answer, and that
    // answer stands.
    if within(&from, own.common_dir()) {
        return Ok(None);
    }
    let resolved = tree.as_ref().map(git::work_tree::WorkTree::root);
    for kept in git::work_tree::listed(clone).with_context(|| {
        format!(
            "git cannot list the worktrees of the clone {}",
            clone.display()
        )
    })? {
        if within(&from, &kept) && !resolved.is_some_and(|r| within(r, &kept)) {
            anyhow::bail!(
                "{} lies in {}, a worktree of the clone that git does not read from there: git \
                 answers {}",
                from.display(),
                kept.display(),
                resolved.map_or_else(
                    || "that it lies in no work tree".to_string(),
                    |r| format!("the tree {}", r.display())
                )
            );
        }
    }
    Ok(None)
}

/// The directory the variable `[start] project_variable` names is no directory there is: gone, a file, or one that cannot
/// be read. The host sets the variable, so nothing a session does from inside mends it; the prompt
/// verb tells it from every other failure of the judge.
#[derive(Debug)]
pub(crate) struct NoProjectDirectory(pub(crate) String);

impl std::fmt::Display for NoProjectDirectory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for NoProjectDirectory {}

/// Whether `a` and `b` name one directory, each resolved; where either cannot be resolved, as given.
fn same_dir(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// Whether `path` lies in the directory `dir` or is it, each resolved where it can be.
fn within(path: &Path, dir: &Path) -> bool {
    let resolve = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    resolve(path).starts_with(resolve(dir))
}

/// The digest of the bytes of the binding record of the clone at `root`, none where there is no
/// such file.
///
/// # Errors
/// The file is there and cannot be read.
pub(crate) fn binding_digest(root: &Path) -> Result<Option<Digest>> {
    let file = crate::cmd::seat::record_path(root)?;
    match std::fs::read(&file) {
        Ok(bytes) => Ok(Some(Digest::of(&bytes))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).with_context(|| format!("reading {}", file.display())),
    }
}

/// Where the record of the tree judged lies, in the tree's own git directory, none where the tree
/// is not the clone's.
///
/// # Errors
/// As [`judged`].
pub(crate) fn path(cfg: &Config, dir: Option<&Path>) -> Result<Option<PathBuf>> {
    Ok(judged(cfg, dir)?.map(|tree| tree.record()))
}

/// The session's id the start record of the tree judged holds, none where the tree is not the
/// clone's, git cannot say which tree it is, there is no record, it does not read, or it holds no
/// id: in each the session has no mark to post under, and none is guessed.
pub(crate) fn recorded_session(cfg: &Config, dir: Option<&Path>) -> Option<String> {
    let tree = judged(cfg, dir).ok().flatten()?;
    match Record::load(&tree.record()) {
        Ok(Loaded::Record(record)) => record.session.filter(|id| !id.is_empty()),
        _ => None,
    }
}

/// What the file of the record holds.
pub(crate) enum Loaded {
    /// There is no file: no start ran.
    Missing,
    /// There is a file that is not a record of the form the engine writes, and why.
    Unreadable(String),
    /// The record, boxed so that the value is no larger than the other variants need.
    Record(Box<Record>),
}

impl Record {
    /// The record the text `text` holds, or the one line saying why it is none: the engine always
    /// writes the run count, and wrote a running mark before it kept one, so a text with neither is
    /// another form, and a key or an outcome word the record does not have is another form too,
    /// never an empty record. The running mark of a record written before is read and dropped:
    /// whether steps have a process is the tree's locks alone.
    pub(super) fn parse(text: &str) -> Result<Self, String> {
        let one_line = |e: toml::de::Error| e.message().replace('\n', " ");
        let mut table: toml::Table = toml::from_str(text).map_err(one_line)?;
        let marked = matches!(table.remove("running"), Some(toml::Value::Boolean(_)));
        if !marked && !matches!(table.get("run"), Some(toml::Value::Integer(_))) {
            return Err("it holds neither a run count nor a running mark".to_string());
        }
        table.try_into().map_err(one_line)
    }

    /// What the file at `path` holds.
    pub(crate) fn load(path: &Path) -> Result<Loaded> {
        match std::fs::read_to_string(path) {
            Ok(text) => {
                Ok(match Self::parse(&text) {
                    Ok(record) => Loaded::Record(Box::new(record)),
                    Err(why) => Loaded::Unreadable(why),
                })
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Loaded::Missing),
            Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
        }
    }

    /// The record at `path`, none where there is no file, and an error where the file is no
    /// record of the form the engine writes.
    pub(crate) fn read(path: &Path) -> Result<Option<Self>> {
        match Self::load(path)? {
            Loaded::Missing => Ok(None),
            Loaded::Record(record) => Ok(Some(*record)),
            Loaded::Unreadable(why) => anyhow::bail!("{}", Self::refusal(path, &why)),
        }
    }

    /// The line saying the record at `path` does not read, and why.
    fn refusal(path: &Path, why: &str) -> String {
        format!("the start record {} does not read: {why}", path.display())
    }

    /// The record as it now stands with `change` made to it, written back at once: it is read
    /// again where the change is made, under the lock, so what the verbs that write it each
    /// change meets as late as it can. A record that does not read is refused.
    pub(crate) fn update<T>(path: &Path, change: impl FnOnce(&mut Self) -> T) -> Result<T> {
        Ok(Self::changed(path, false, change)?.0)
    }

    /// [`Self::update`] where a record that does not read is replaced by an empty one, which only
    /// the first write of a start and the end of a start that failed make.
    pub(crate) fn update_replacing<T>(
        path: &Path,
        change: impl FnOnce(&mut Self) -> T,
    ) -> Result<T> {
        Ok(Self::changed(path, true, change)?.0)
    }

    /// The first write of a start, before it takes the tree's start lock: its source added to the
    /// record as it stands, an empty one where it does not read, and nothing else, with the entry
    /// of a start that waits under `token`. What it answers is why the record did not read, where it
    /// was replaced.
    pub(crate) fn begin(path: &Path, token: &str, source: Option<&str>) -> Result<Option<String>> {
        Ok(Self::changed(path, true, |rec| {
            if let Some(source) = source {
                rec.sources.push(source.to_string());
                rec.waiting.push(Waiting {
                    token:  token.to_string(),
                    source: source.to_string(),
                });
            }
        })?
        .1)
    }

    /// The record begun afresh by a start that binds, holding the tree's start lock: the run count
    /// raised, its own source first and then the sources of the starts that wait on the lock, which
    /// are kept so and wait no more in the record.
    pub(crate) fn afresh(&mut self, token: &str, source: Option<&str>) {
        let kept = self
            .waiting
            .iter()
            .filter(|w| w.token != token)
            .map(|w| w.source.clone());
        *self = Self {
            run: self.run + 1,
            session: self.session.take(),
            sources: source.map(str::to_string).into_iter().chain(kept).collect(),
            ..Self::default()
        };
    }

    /// The entry of the start of `token` taken out: it holds the start lock now.
    pub(crate) fn holds(&mut self, token: &str) {
        self.waiting.retain(|w| w.token != token);
    }

    /// The step that runs, the first marked running.
    pub(crate) fn running_step(&self) -> Option<&Step> {
        self.steps.iter().find(|s| s.outcome == Outcome::Running)
    }

    /// The first step that is pending, in the plan's order.
    pub(crate) fn next_pending(&self) -> Option<&Step> {
        self.steps.iter().find(|s| s.outcome == Outcome::Pending)
    }

    /// The step a process of the steps was at, where steps are owed: the one running, else the first
    /// pending.
    pub(crate) fn owed_at(&self) -> Option<&Step> {
        self.running_step().or_else(|| self.next_pending())
    }

    /// The change made and written, and why the record did not read where it was replaced.
    fn changed<T>(
        path: &Path,
        replace: bool,
        change: impl FnOnce(&mut Self) -> T,
    ) -> Result<(T, Option<String>)> {
        let dir = path.parent().context("the record has a directory")?;
        std::fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
        // Held while the record is read, changed and written, so what each writer changes is kept
        // beside what another wrote.
        let _held = Lock::take(path.with_extension("toml.lock"), LOCK_WAIT, WRITER)?;
        let mut replaced = None;
        let mut rec = match Self::load(path)? {
            Loaded::Missing => Self::default(),
            Loaded::Record(record) => *record,
            Loaded::Unreadable(why) if replace => {
                replaced = Some(why);
                Self::default()
            },
            Loaded::Unreadable(why) => anyhow::bail!("{}", Self::refusal(path, &why)),
        };
        let out = change(&mut rec);
        rec.write(path)?;
        Ok((out, replaced))
    }

    /// The ids of the steps that wait on a prompt a prompt has now accepted, in the plan's
    /// order, each set pending.
    pub(crate) fn release(&mut self) -> Vec<String> {
        let mut ids = Vec::new();
        // A start that stopped runs no step after it, the second part among them.
        if self.accepted && self.stopped.is_none() {
            for step in &mut self.steps {
                if step.outcome == Outcome::Waits {
                    step.outcome = Outcome::Pending;
                    ids.push(step.id.clone());
                }
            }
        }
        ids
    }

    /// The repository `id` that could not be had, with its `line`, written once.
    pub(crate) fn uncloned_add(&mut self, id: &str, line: String) {
        if !self.uncloned.iter().any(|u| u.id == id) {
            self.uncloned.push(Uncloned {
                id: id.to_string(),
                line,
            });
        }
    }

    /// Whether a step lies in the second part and no prompt has started it.
    pub(crate) fn waits(&self) -> bool {
        self.steps.iter().any(|s| s.outcome == Outcome::Waits)
    }

    /// Whether a removal, the listing of what is found or a step is pending or running in the
    /// record, which a process of the steps owes an end.
    pub(crate) fn unfinished(&self) -> bool {
        self.removals_unfinished()
            || self
                .steps
                .iter()
                .any(|s| matches!(s.outcome, Outcome::Pending | Outcome::Running))
    }

    /// The outcome of the step `id`, none where the record does not name it.
    pub(crate) fn outcome(&self, id: &str) -> Option<Outcome> {
        self.steps.iter().find(|s| s.id == id).map(|s| s.outcome)
    }

    /// `step` entered: a step the record does not name is added after the others, and one it
    /// does name keeps the worse of the two, so nothing a record holds is cleared by a later
    /// start.
    pub(crate) fn absorb(&mut self, step: Step) {
        match self.steps.iter_mut().find(|s| s.id == step.id) {
            Some(old) if old.outcome.rank() > step.outcome.rank() => {},
            Some(old) => *old = step,
            None => self.steps.push(step),
        }
    }

    /// What a step run now came to: it replaces what the record holds for it, unless the record
    /// holds a failure, a stop or a step not run from an earlier start, which a later start
    /// clears nothing of.
    pub(crate) fn settle(&mut self, step: Step) {
        let kept = |o: Outcome| matches!(o, Outcome::Failed | Outcome::NotRun | Outcome::Stopped);
        match self.steps.iter_mut().find(|s| s.id == step.id) {
            Some(old) if kept(old.outcome) => {},
            Some(old) => *old = step,
            None => self.steps.push(step),
        }
    }

    /// What the record answers with, the worst of what it holds: a refusal or a stop, then a
    /// removal failed, which runs before the steps, then a step failed or not run, then the removals
    /// or the steps running, then steps waiting on a prompt, then a pass.
    pub(crate) fn state(&self) -> State {
        if let Some(place) = self.refused {
            return State::Refused(place);
        }
        if let Some(stopped) = &self.stopped {
            return State::Stopped(stopped.clone());
        }
        if let Some(removal) = self.failed_removal() {
            return State::RemovalFailed(removal.id.clone());
        }
        if let Some(step) = self.steps.iter().find(|s| {
            matches!(
                s.outcome,
                Outcome::Failed | Outcome::NotRun | Outcome::Stopped
            )
        }) {
            return State::Failed(step.id.clone(), step.outcome);
        }
        if self.unfinished() {
            return State::Running;
        }
        if self.steps.iter().any(|s| s.outcome == Outcome::Waits) {
            return State::Waits;
        }
        State::Passed
    }

    /// The record written whole to a file beside it, renamed over it.
    pub(crate) fn write(&self, path: &Path) -> Result<()> {
        let dir = path.parent().context("the record has a directory")?;
        std::fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
        let text = toml::to_string(self).context("the start record")?;
        let new = path.with_extension(format!("toml.{}.new", std::process::id()));
        std::fs::write(&new, text).with_context(|| format!("writing {}", new.display()))?;
        std::fs::rename(&new, path).with_context(|| format!("writing {}", path.display()))
    }
}

/// The ids already handed on, in the file beside the record.
pub(crate) fn filed(path: &Path) -> Result<Vec<String>> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(text.lines().map(str::to_string).collect()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}

/// `held` run while the lock of the record at `path` is held, for a write of a file beside the
/// record: taken with the record's wait and let go as `held` returns, so it is held for that write
/// alone and never while a program runs.
pub(crate) fn locked<T>(path: &Path, held: impl FnOnce() -> Result<T>) -> Result<T> {
    let dir = path.parent().context("the record has a directory")?;
    std::fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
    let _held = Lock::take(path.with_extension("toml.lock"), LOCK_WAIT, WRITER)?;
    held()
}
