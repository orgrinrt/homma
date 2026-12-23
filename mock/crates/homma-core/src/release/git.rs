//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The git operations a release needs and `RepoOps` does not carry: reading
//! history and tags, merging, tagging, pushing, committing named paths, and
//! writing an orphan branch. Each is a thin call to `git` through `sh`.

use std::fmt;
use std::path::Path;

use super::sh;

/// A git call that ran and refused, or could not run.
#[derive(Debug)]
pub enum GitError {
    /// `git` exited non-zero; the command line and its stderr.
    Failed {
        command: String,
        stderr:  String,
    },
    /// The remote refused the ref a push named, which git says of the ref itself; the command line
    /// and what the push printed.
    Refused {
        command: String,
        said:    String,
    },
    /// `git` could not be started.
    Spawn(sh::Spawn),
    /// A ref or an object that was asked for is not there.
    Missing(String),
    /// A scratch file a read needed could not be written, a planted path
    /// included.
    Scratch(std::io::Error),
    /// What `git` printed is not of the form it is read by.
    Unread(String),
}

impl fmt::Display for GitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GitError::Failed {
                command,
                stderr,
            } => write!(f, "`{command}` failed: {}", stderr.trim()),
            GitError::Refused {
                command,
                said,
            } => write!(f, "`{command}` failed: {}", said.trim()),
            GitError::Spawn(s) => write!(f, "{s}"),
            GitError::Missing(what) => write!(f, "{what} is not there"),
            GitError::Scratch(e) => write!(f, "a scratch file could not be written: {e}"),
            GitError::Unread(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for GitError {}

impl From<sh::Spawn> for GitError {
    fn from(s: sh::Spawn) -> Self {
        GitError::Spawn(s)
    }
}

/// One commit as the changelog sees it: its short sha, its subject, and the
/// pull request number a merge subject carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subject {
    pub sha:     String,
    pub subject: String,
    pub pr:      Option<u64>,
}

mod destination;
mod ignored;
mod merged;
mod message;
pub mod patch;
mod paths;
mod remote;
mod vars;
pub mod work_tree;
pub use destination::PushedTo;
pub use ignored::not_ignored;
pub use merged::{
    Merged,
    changed_unpushed,
    gained,
    is_shallow,
    merge_commit,
    merged,
    share_history,
    under_way,
};
pub use message::tag_message;
pub use paths::{
    changed,
    commit_staged,
    from_index,
    in_conflict,
    listed_under,
    literal,
    not_tracked,
    passed_over,
    set_index,
    stage,
    staged,
    staged_tree,
    under_at,
    unstage,
};
pub(crate) use remote::bounded;
pub use remote::remote_tags;
pub(crate) use vars::local_vars;

/// git in `cwd`, the repository `cwd` names and no other: every variable git
/// names as local to a repository is cleared before it starts, then `env` is
/// set, so a variable git handed a hook of another repository, or the index a
/// commit is made from, never reaches it. The four that say how git reads a
/// path are cleared too. This is homma's reader of git, and
/// every git homma starts goes through it but the two reads of what a commit
/// being made holds, which keep the variables. A `log` or a `show` is started
/// with the person's `log.showSignature` off, since git writes its words on a
/// signature ahead of the format its caller reads. An exit other than zero is an `Ok`
/// output whose `ok()` is false.
///
/// # Errors
/// git could not be started, or could not list the variables it names as local
/// to a repository, in which case no git is started for the read.
pub fn named(
    cwd: &Path,
    args: &[&str],
    env: &[(&str, &str)],
    stdin: Option<&str>,
) -> Result<sh::Output, sh::Spawn> {
    let mut args = args.to_vec();
    if matches!(args.first(), Some(&("log" | "show"))) {
        args.insert(1, "--no-show-signature");
    }
    sh::run_clearing(cwd, "git", &args, local_vars()?, env, stdin)
}

fn git(cwd: &Path, args: &[&str]) -> Result<sh::Output, GitError> {
    let out = named(cwd, args, &[], None)?;
    if out.ok() {
        Ok(out)
    } else {
        Err(GitError::Failed {
            command: out.command_line(),
            stderr:  out.stderr,
        })
    }
}

/// The bytes git printed on standard output, for a read of what may not be UTF-8.
fn git_bytes(cwd: &Path, args: &[&str], env: &[(&str, &str)]) -> Result<Vec<u8>, GitError> {
    let (out, bytes) = sh::run_clearing_bytes(cwd, "git", args, local_vars()?, env)?;
    if out.ok() {
        Ok(bytes)
    } else {
        Err(GitError::Failed {
            command: out.command_line(),
            stderr:  out.stderr,
        })
    }
}

pub(crate) fn trimmed(cwd: &Path, args: &[&str]) -> Result<String, GitError> {
    Ok(git(cwd, args)?.stdout.trim().to_string())
}

/// The full sha of `rev`.
pub fn sha(cwd: &Path, rev: &str) -> Result<String, GitError> {
    let s = trimmed(cwd, &[
        "rev-parse",
        "--verify",
        "--quiet",
        &format!("{rev}^{{commit}}"),
    ])
    .map_err(|_| GitError::Missing(rev.to_string()))?;
    if s.is_empty() { Err(GitError::Missing(rev.to_string())) } else { Ok(s) }
}

/// The sha of `HEAD`.
pub fn head(cwd: &Path) -> Result<String, GitError> {
    sha(cwd, "HEAD")
}

/// The branch `HEAD` is on, or `None` when it is detached. Read by its whole name, since git's
/// short one is longer where a tag has the same.
pub fn current_branch(cwd: &Path) -> Result<Option<String>, GitError> {
    Ok(trimmed(cwd, &["symbolic-ref", "--quiet", "HEAD"])
        .ok()
        .and_then(|name| name.strip_prefix("refs/heads/").map(str::to_string)))
}

/// Whether the tree has no change, staged or not, tracked or untracked.
pub fn is_clean(cwd: &Path) -> Result<bool, GitError> {
    Ok(trimmed(cwd, &["status", "--porcelain"])?.is_empty())
}

/// Every tag, oldest first by creation order is not something git keeps, so
/// this is name order; callers that need version order parse and sort.
pub fn tags(cwd: &Path) -> Result<Vec<String>, GitError> {
    let out = trimmed(cwd, &["tag", "--list"])?;
    Ok(out
        .lines()
        .map(str::to_string)
        .filter(|l| !l.is_empty())
        .collect())
}

/// The commit a tag points at, through the tag object when it is annotated.
pub fn tag_target(cwd: &Path, tag: &str) -> Result<String, GitError> {
    sha(cwd, tag)
}

/// Whether `tag` is an annotated tag rather than a lightweight one.
pub fn tag_is_annotated(cwd: &Path, tag: &str) -> Result<bool, GitError> {
    Ok(trimmed(cwd, &["cat-file", "-t", tag])? == "tag")
}

/// Whether `ancestor` is reachable from `descendant`.
pub fn is_ancestor(cwd: &Path, ancestor: &str, descendant: &str) -> Result<bool, GitError> {
    let out = named(
        cwd,
        &["merge-base", "--is-ancestor", ancestor, descendant],
        &[],
        None,
    )?;
    match out.status {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => {
            Err(GitError::Failed {
                command: out.command_line(),
                stderr:  out.stderr,
            })
        },
    }
}

/// The subjects of the commits in `from..to`, newest first, with the pull
/// request number when the subject is a merge of one.
pub fn subjects(cwd: &Path, from: &str, to: &str) -> Result<Vec<Subject>, GitError> {
    subjects_to(cwd, &format!("{from}..{to}"))
}

/// Every subject reachable from `to`, newest first, for a repo with no tag
/// yet, where the first release carries its whole history. `to` may be a
/// range, which is how `subjects` reads `from..to`.
pub fn subjects_to(cwd: &Path, to: &str) -> Result<Vec<Subject>, GitError> {
    let out = trimmed(cwd, &["log", "--format=%h%x09%s", to, "--"])?;
    Ok(out
        .lines()
        .filter(|l| !l.is_empty())
        .map(subject_of)
        .collect())
}

/// A `%h<TAB>%s` line of the log as its subject.
fn subject_of(line: &str) -> Subject {
    let (sha, subject) = line.split_once('\t').unwrap_or((line, ""));
    Subject {
        sha:     sha.to_string(),
        subject: subject.to_string(),
        pr:      pr_number(subject),
    }
}

/// The commits of `from..to`, or of everything `to` reaches with no `from`,
/// newest first, each with the paths it changed against its first parent and
/// every path for a root commit, so a merge counts by what it brought onto
/// the line it was merged into. One walk of the log reads them all.
pub fn subjects_with_paths(
    cwd: &Path,
    from: Option<&str>,
    to: &str,
) -> Result<Vec<(Subject, Vec<String>)>, GitError> {
    let range = match from {
        Some(f) => format!("{f}..{to}"),
        None => to.to_string(),
    };
    // each commit opens with a record separator, so a subject never reads as a path
    let out = trimmed(cwd, &[
        "log",
        "--diff-merges=first-parent",
        "--name-only",
        "--format=%x1e%h%x09%s",
        range.as_str(),
    ])?;
    Ok(out
        .split('\u{1e}')
        .filter(|r| !r.trim().is_empty())
        .map(|record| {
            let mut lines = record.lines();
            let subject = subject_of(lines.next().unwrap_or(""));
            let paths = lines
                .filter(|l| !l.is_empty())
                .map(str::to_string)
                .collect();
            (subject, paths)
        })
        .collect())
}

/// Whether anything under `path` differs between `from` and `to`.
pub fn changed_between(cwd: &Path, from: &str, to: &str, path: &str) -> Result<bool, GitError> {
    let out = trimmed(cwd, &["diff", "--name-only", from, to, "--", path])?;
    Ok(!out.trim().is_empty())
}

/// The shas on `rev`'s first-parent walk whose diff against their first
/// parent touches `path`, newest first. A merge counts where the merge
/// brought the change in, which is how a bump made on the trunk shows on
/// the release line.
pub fn first_parent_touching(cwd: &Path, rev: &str, path: &str) -> Result<Vec<String>, GitError> {
    let out = trimmed(cwd, &[
        "log",
        "--first-parent",
        "--format=%H",
        rev,
        "--",
        path,
    ])?;
    Ok(out
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect())
}

/// The number in `Merge pull request #12 from` or a trailing `(#12)`.
fn pr_number(subject: &str) -> Option<u64> {
    let idx = subject.find('#')?;
    let digits: String = subject[idx + 1 ..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    if digits.is_empty() {
        return None;
    }
    let before = &subject[.. idx];
    if before.contains("pull request") || before.ends_with('(') {
        digits.parse().ok()
    } else {
        None
    }
}

/// Merge `from` into the current branch with a merge commit, refusing a fast
/// forward so the tag has a commit of its own.
pub fn merge_no_ff(cwd: &Path, from: &str, message: &str) -> Result<String, GitError> {
    git(cwd, &["merge", "--no-ff", "--no-edit", "-m", message, from])?;
    head(cwd)
}

/// A detached worktree of `sha` at `path`, for measuring a commit that is
/// not the checkout's head without moving the checkout.
pub fn worktree_add_detached(cwd: &Path, path: &Path, sha: &str) -> Result<(), GitError> {
    let p = path.to_string_lossy();
    git(cwd, &["worktree", "add", "--quiet", "--detach", &p, sha]).map(|_| ())
}

/// Remove a worktree this tool added, and prune the registration.
pub fn worktree_remove(cwd: &Path, path: &Path) -> Result<(), GitError> {
    let p = path.to_string_lossy();
    git(cwd, &["worktree", "remove", "--force", &p])?;
    git(cwd, &["worktree", "prune"]).map(|_| ())
}

/// Move the checked-out branch back to `rev`, discarding what sits past it.
/// Only ever run on a branch this tool moved itself, to undo that move.
pub fn reset_hard(cwd: &Path, rev: &str) -> Result<(), GitError> {
    git(cwd, &["reset", "--quiet", "--hard", rev]).map(|_| ())
}

/// Abort a merge in progress. Fails where none is, which a caller cleaning up
/// after a failed step ignores.
pub fn abort_merge(cwd: &Path) -> Result<(), GitError> {
    git(cwd, &["merge", "--abort"]).map(|_| ())
}

/// Switch to `branch`.
pub fn switch(cwd: &Path, branch: &str) -> Result<(), GitError> {
    git(cwd, &["switch", "--quiet", branch]).map(|_| ())
}

/// An annotated tag `name` on `sha` with `message`.
pub fn tag_annotated(cwd: &Path, name: &str, sha: &str, message: &str) -> Result<(), GitError> {
    git(cwd, &["tag", "-a", name, sha, "-m", message]).map(|_| ())
}

/// Push one refspec to `remote`; `force` for the badges branch only.
pub fn push(cwd: &Path, remote: &str, refspec: &str, force: bool) -> Result<(), GitError> {
    let mut args = vec!["push", "--quiet", "--porcelain"];
    if force {
        args.push("--force");
    }
    args.extend([remote, refspec]);
    let out = named(cwd, &args, &[], None)?;
    if out.ok() {
        return Ok(());
    }
    let command = out.command_line();
    Err(if out.stdout.lines().any(refuses_a_ref) {
        GitError::Refused {
            command,
            said: out.log(),
        }
    } else {
        GitError::Failed {
            command,
            stderr: out.log(),
        }
    })
}

/// Whether `line` of a push's `--porcelain` output says the remote refused a ref: the flag, the
/// refs and the reason, a tab between each. A push that a hook of the clone stopped, or that lost
/// its connection, has no such line, whatever either printed.
fn refuses_a_ref(line: &str) -> bool {
    let mut parts = line.split('\t');
    parts.next() == Some("!")
        && parts.next().is_some()
        && parts
            .next()
            .is_some_and(|why| why.starts_with("[remote rejected]"))
}

/// Delete `branch` on `remote` where it is at `head`, and refuse where it has
/// moved: the lease is the commit that was landed, never what the branch holds
/// now.
pub fn delete_branch(cwd: &Path, remote: &str, branch: &str, head: &str) -> Result<(), GitError> {
    let lease = format!("--force-with-lease=refs/heads/{branch}:{head}");
    git(cwd, &[
        "push",
        "--quiet",
        &lease,
        remote,
        &format!(":refs/heads/{branch}"),
    ])
    .map(|_| ())
}

/// Stage exactly `paths` and commit them, and nothing else that may be staged,
/// which is what naming the paths on the commit guarantees. A path in a directory git ignores is
/// staged as any other: the caller named it.
pub fn commit_paths(cwd: &Path, paths: &[&str], message: &str) -> Result<String, GitError> {
    let forced: Vec<&str> = ["add", "--force", "--"]
        .iter()
        .chain(paths)
        .copied()
        .collect();
    git(cwd, &forced)?;
    commit_staged(cwd, paths, message)
}

/// Write `files` as the whole content of the branch `name`, as one commit with
/// no parent, and point the branch at it. The tree is built from blobs
/// through the plumbing so the working tree is never touched.
pub fn write_orphan_branch(
    cwd: &Path,
    name: &str,
    files: &[(&str, &str)],
    message: &str,
) -> Result<String, GitError> {
    let mut entries = String::new();
    for (path, content) in files {
        let blob = named(cwd, &["hash-object", "-w", "--stdin"], &[], Some(content))?;
        if !blob.ok() {
            return Err(GitError::Failed {
                command: blob.command_line(),
                stderr:  blob.stderr,
            });
        }
        entries.push_str(&format!("100644 blob {}\t{}\n", blob.stdout.trim(), path));
    }
    let tree = named(cwd, &["mktree"], &[], Some(&entries))?;
    if !tree.ok() {
        return Err(GitError::Failed {
            command: tree.command_line(),
            stderr:  tree.stderr,
        });
    }
    let tree = tree.stdout.trim().to_string();
    let commit = trimmed(cwd, &["commit-tree", &tree, "-m", message])?;
    git(cwd, &["update-ref", &format!("refs/heads/{name}"), &commit])?;
    Ok(commit)
}

/// The files on `branch`, path and content, for reading a badges branch back.
pub fn files_on(cwd: &Path, branch: &str) -> Result<Vec<(String, String)>, GitError> {
    let listing = trimmed(cwd, &["ls-tree", "--name-only", "-r", branch])?;
    let mut out = Vec::new();
    for path in listing.lines().filter(|l| !l.is_empty()) {
        let content = git(cwd, &["show", &format!("{branch}:{path}")])?.stdout;
        out.push((path.to_string(), content));
    }
    Ok(out)
}

/// How many parents a commit has; an orphan has none and a merge has two.
pub fn parent_count(cwd: &Path, rev: &str) -> Result<usize, GitError> {
    let out = trimmed(cwd, &["rev-list", "--parents", "-n", "1", rev])?;
    Ok(out.split_whitespace().count().saturating_sub(1))
}

/// Whether `branch` on `remote` holds every commit of the local `branch`.
/// A branch with no remote counterpart is unpushed by definition.
pub fn is_pushed(cwd: &Path, remote: &str, branch: &str) -> Result<bool, GitError> {
    let upstream = format!("{remote}/{branch}");
    match sha(cwd, &upstream) {
        Ok(_) => is_ancestor(cwd, branch, &upstream),
        Err(GitError::Missing(_)) => Ok(false),
        Err(e) => Err(e),
    }
}

/// The paths `git status` reports as untracked.
pub fn untracked(cwd: &Path) -> Result<Vec<String>, GitError> {
    Ok(status(cwd, &["--untracked-files=all"])?
        .into_iter()
        .filter(|(xy, _)| xy == "??")
        .map(|(_, p)| p)
        .collect())
}

/// The paths `git status` reports as modified, staged or not, tracked only.
pub fn modified(cwd: &Path) -> Result<Vec<String>, GitError> {
    Ok(status(cwd, &[])?
        .into_iter()
        .filter(|(xy, _)| xy != "??")
        .map(|(_, p)| p)
        .collect())
}

/// One entry of `git status --porcelain -z`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusEntry {
    /// The two status columns, the index's and the working tree's, as git
    /// prints them, a space included.
    pub xy:   String,
    /// The path, as named and never quoted.
    pub path: String,
    /// Where a rename or a copy, in either column, came from.
    pub from: Option<String>,
}

/// Each entry of `git status --porcelain -z` with `extra` after it, in the
/// order git gives them.
pub fn status_entries(cwd: &Path, extra: &[&str]) -> Result<Vec<StatusEntry>, GitError> {
    let mut args = vec!["status", "--porcelain", "-z"];
    args.extend_from_slice(extra);
    let out = git(cwd, &args)?.stdout;
    let mut fields = out.split('\0');
    let mut entries = Vec::new();
    while let Some(field) = fields.next() {
        // the two columns may open with a space, so nothing is trimmed
        let (Some(xy), Some(path)) = (field.get(.. 2), field.get(3 ..)) else {
            continue;
        };
        let from = if xy.contains(['R', 'C']) { fields.next().map(str::to_string) } else { None };
        entries.push(StatusEntry {
            xy: xy.to_string(),
            path: path.to_string(),
            from,
        });
    }
    Ok(entries)
}

/// Each entry of `git status --porcelain -z` as its two status columns and
/// its path; a rename's or copy's source is passed over.
fn status(cwd: &Path, extra: &[&str]) -> Result<Vec<(String, String)>, GitError> {
    Ok(status_entries(cwd, extra)?
        .into_iter()
        .map(|e| (e.xy, e.path))
        .collect())
}

/// The common git directory of the clone at `cwd`, absolute, which a linked
/// worktree shares with the clone it hangs off.
pub fn common_dir(cwd: &Path) -> Result<std::path::PathBuf, GitError> {
    Ok(trimmed(cwd, &[
        "rev-parse",
        "--path-format=absolute",
        "--git-common-dir",
    ])?
    .into())
}

/// The git directory of the working tree at `cwd`, absolute: the common one for a clone's own tree,
/// the worktree's own directory under it for a linked worktree.
pub fn git_dir(cwd: &Path) -> Result<std::path::PathBuf, GitError> {
    Ok(trimmed(cwd, &["rev-parse", "--path-format=absolute", "--git-dir"])?.into())
}

/// Which of `paths` the index tracks.
pub fn tracked(cwd: &Path, paths: &[&str]) -> Result<Vec<String>, GitError> {
    let mut args = vec!["ls-files", "-z", "--"];
    args.extend_from_slice(paths);
    Ok(paths::fields(&git(cwd, &args)?.stdout))
}

/// Every tracked path at `rev`.
pub fn tracked_at(cwd: &Path, rev: &str) -> Result<Vec<String>, GitError> {
    let out = trimmed(cwd, &["ls-tree", "-r", "--name-only", rev])?;
    Ok(out
        .lines()
        .map(str::to_string)
        .filter(|l| !l.is_empty())
        .collect())
}

/// The content of `path` at `rev`, or none when it is not there.
pub fn show(cwd: &Path, rev: &str, path: &str) -> Result<Option<String>, GitError> {
    let out = named(cwd, &["show", &format!("{rev}:{path}")], &[], None)?;
    Ok(out.ok().then_some(out.stdout))
}

/// Every path the commit being made holds. A read of what a commit being made
/// holds, of the hook's own repository: it keeps the variables git handed the
/// hook, so it reads the index the commit is made from.
pub fn made_paths(cwd: &Path) -> Result<Vec<String>, GitError> {
    let out = sh::run(cwd, "git", &["ls-files", "-z"])?;
    if !out.ok() {
        return Err(GitError::Failed {
            command: out.command_line(),
            stderr:  out.stderr,
        });
    }
    Ok(out
        .stdout
        .split('\0')
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect())
}

/// The content of `path` in the commit being made, or none when it holds no
/// such path, read as [`made_paths`] reads, from the index the commit is made
/// from.
pub fn made_show(cwd: &Path, path: &str) -> Result<Option<String>, GitError> {
    let out = sh::run(cwd, "git", &["show", &format!(":{path}")])?;
    Ok(out.ok().then_some(out.stdout))
}

/// The object the tag `tag` names on `remote`, the tag object for an annotated
/// one, as the remote answers it, brought into the clone's objects without
/// writing any ref, so a tag the clone should not hold is looked at and not kept.
/// What git writes of its last fetch is neither read nor written, since any other
/// session's fetch writes it over.
pub fn fetch_tag_object(cwd: &Path, remote: &str, tag: &str) -> Result<String, GitError> {
    let refspec = format!("refs/tags/{tag}");
    let object = remote::tag_object(cwd, remote, tag)?;
    git(cwd, &[
        "fetch",
        "--quiet",
        "--no-tags",
        "--no-write-fetch-head",
        remote,
        &refspec,
    ])?;
    // a tag moved since it was answered brings another object than the one asked for
    trimmed(cwd, &[
        "rev-parse",
        "--verify",
        "--quiet",
        &format!("{object}^{{object}}"),
    ])
    .map_err(|_| GitError::Missing(format!("the object of `{tag}` on `{remote}`, {object},")))
}

/// The tag `tag` in the clone, naming `object`, where the clone holds no tag of
/// that name; one that is there already is a refusal, never overwritten.
pub fn create_tag_ref(cwd: &Path, tag: &str, object: &str) -> Result<(), GitError> {
    git(cwd, &[
        "update-ref",
        &format!("refs/tags/{tag}"),
        object,
        "",
    ])
    .map(|_| ())
}

/// The remote's `branch` fetched into its tracking ref, and its sha. No tag
/// comes with it: a tag reaches the clone only as step 6 checks it.
pub fn fetch_branch(cwd: &Path, remote: &str, branch: &str) -> Result<String, GitError> {
    let spec = format!("+refs/heads/{branch}:refs/remotes/{remote}/{branch}");
    git(cwd, &["fetch", "--quiet", "--no-tags", remote, &spec])?;
    // by its whole name: git takes a short one for a tag or a branch of the clone first
    sha(cwd, &format!("refs/remotes/{remote}/{branch}"))
}

/// The tree a commit records.
pub fn tree(cwd: &Path, rev: &str) -> Result<String, GitError> {
    trimmed(cwd, &["rev-parse", "--verify", &format!("{rev}^{{tree}}")])
}

/// A commit's subject line.
pub fn subject(cwd: &Path, rev: &str) -> Result<String, GitError> {
    trimmed(cwd, &["log", "-1", "--format=%s", rev])
}

/// Move `branch`, which is not checked out, to `rev`.
pub fn set_branch(cwd: &Path, branch: &str, rev: &str) -> Result<(), GitError> {
    git(cwd, &["branch", "--force", branch, rev]).map(|_| ())
}

/// Fast-forward the checked-out branch to `rev`, and nothing else. A file `rev` writes that is
/// edited and not saved, or that git ignores, refuses the move and is left as it is: the one is
/// never stashed and put back, whatever the person's settings say, and the other never written over. Nor
/// is it made the squash a setting may ask for, which stages the files of `rev` and moves nothing.
pub fn fast_forward(cwd: &Path, rev: &str) -> Result<(), GitError> {
    git(cwd, &[
        "merge",
        "--quiet",
        "--ff-only",
        "--no-autostash",
        "--no-overwrite-ignore",
        "--no-squash",
        rev,
    ])
    .map(|_| ())
}

/// Fetch tags and branches from `remote`, pruning what is gone.
pub fn fetch(cwd: &Path, remote: &str) -> Result<(), GitError> {
    git(cwd, &["fetch", "--quiet", "--tags", "--prune", remote]).map(|_| ())
}

/// Whether some tag in the clone holds `rev`.
pub fn tagged(cwd: &Path, rev: &str) -> Result<bool, GitError> {
    Ok(!trimmed(cwd, &["tag", "--contains", rev])?.is_empty())
}

/// The tree `ours` and `theirs` make merged, without touching the work tree.
pub fn merge_tree(cwd: &Path, ours: &str, theirs: &str) -> Result<String, GitError> {
    trimmed(cwd, &["merge-tree", "--write-tree", ours, theirs])
}

/// The commit on `line`'s first parents whose second parent is `second`.
pub fn merge_of(cwd: &Path, line: &str, second: &str) -> Result<Option<String>, GitError> {
    let parents = trimmed(cwd, &["rev-list", "--first-parent", "--parents", line])?;
    Ok(parents.lines().find_map(|l| {
        let mut ids = l.split_whitespace();
        let commit = ids.next()?;
        ids.next()?;
        (ids.next()? == second).then(|| commit.to_string())
    }))
}

#[cfg(test)]
#[path = "git_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "git_named_tests.rs"]
mod named_tests;

#[cfg(test)]
#[path = "git_local_vars_tests.rs"]
mod local_vars_tests;
