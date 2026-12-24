//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Helpers shared by tests, in the library so there is exactly one of them.
//!
//! `global_config_paths` existed twice, was fixed in one copy, and the round
//! that fixed it added a third. Two of the three were in different crates, which
//! is why copying looked like the only option; a `pub` module is the other one.
//!
//! Not `#[cfg(test)]`: a unit test in this crate and an integration test in
//! another both need it, and `cfg(test)` does not cross a crate boundary.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::release::sh;

/// Every place git would read a configuration that is not a repository's own.
pub fn global_config_paths() -> Vec<PathBuf> {
    let mut out = vec![PathBuf::from("/etc/gitconfig")];
    if let Ok(v) = std::env::var("GIT_CONFIG_GLOBAL") {
        out.push(PathBuf::from(v));
    }
    if let Ok(v) = std::env::var("XDG_CONFIG_HOME") {
        out.push(PathBuf::from(v).join("git").join("config"));
    }
    if let Ok(v) = std::env::var("HOME") {
        out.push(PathBuf::from(&v).join(".gitconfig"));
        out.push(PathBuf::from(&v).join(".config").join("git").join("config"));
    }
    out
}

/// A snapshot of every global configuration that **exists**, for asserting that
/// none of them changed.
///
/// Panics when none exists rather than returning an empty snapshot, because an
/// empty snapshot compares equal to another empty one and the assertion then
/// checks nothing. That is what the first version did: `/etc/gitconfig` is
/// pushed unconditionally so the list was never empty, the file does not exist
/// on every machine, and the comparison ran over `[None]` and passed.
pub fn global_configs_now() -> Vec<(PathBuf, Vec<u8>)> {
    let found: Vec<_> = global_config_paths()
        .into_iter()
        .filter_map(|p| std::fs::read(&p).ok().map(|c| (p, c)))
        .collect();
    assert!(
        !found.is_empty(),
        "no global git configuration exists, so this test would assert nothing"
    );
    found
}

/// Make `dir` a real repository, so anything reading it reads what git would.
///
/// Here rather than in each test crate because the hook-wiring probe is read
/// through gix, and only a genuine repository exercises that path. A
/// hand-written `.git` would be a fixture shaped to satisfy the reader rather
/// than a repository, which is the setup-that-helps failure.
pub fn init_repo(dir: &Path) {
    std::fs::create_dir_all(dir).expect("a temp dir is creatable");
    gix::init(dir).expect("an empty directory is a legitimate repository");
}

/// Write two clones, `inside` and `outside`, under a workspace in `dir` whose local file names only
/// `inside`, which is what a config load that narrows to the scope and one that does not tell apart.
///
/// The clones are bare `.git` directories: the loaders read their names and the scope, not their
/// history.
pub fn two_clones_and_a_scope_of_one(dir: &Path) {
    std::fs::write(dir.join("homma.toml"), "[workspace]\nname = \"w\"\n")
        .expect("the manifest writes");
    std::fs::write(
        dir.join(crate::local::LOCAL_FILE),
        "[instance]\nwork = \"w\"\nrepos = [\"inside\"]\n",
    )
    .expect("the local file writes");
    for name in ["inside", "outside"] {
        std::fs::create_dir_all(dir.join(name).join(".git")).expect("a clone directory is made");
    }
}

/// Point a repository's `core.hooksPath` at `value`.
///
/// Appended as text because that is what git itself writes, which keeps this
/// independent of whichever gix version owns the write path.
pub fn set_hooks_path(dir: &Path, value: &str) {
    let at = dir.join(".git").join("config");
    let mut body = std::fs::read_to_string(&at).unwrap_or_default();
    body.push_str(&format!("[core]\n\thooksPath = {value}\n"));
    std::fs::write(at, body).expect("the repository's own config is writable");
}

/// The four variables git reads an identity from before it reads any config key.
///
/// One list, because the same four names were written out in three test files.
pub const GIT_IDENTITY_ENV: [&str; 4] = [
    "GIT_AUTHOR_NAME",
    "GIT_AUTHOR_EMAIL",
    "GIT_COMMITTER_NAME",
    "GIT_COMMITTER_EMAIL",
];

/// Take the machine's identity variables out of a `git` a test spawns.
///
/// For a test about something other than the identity: one that asks what a
/// configuration holds, or builds a repository to look at. A git author or
/// committer variable outranks every config key, so a machine exporting them
/// would answer in place of the configuration under test. A test about the
/// identity itself does not use this, it uses [`hostile_git_identity_env`].
pub fn without_git_identity_env(cmd: &mut std::process::Command) -> &mut std::process::Command {
    for k in GIT_IDENTITY_ENV {
        cmd.env_remove(k);
    }
    cmd
}

/// Put somebody else's identity in a `git`'s environment, at both tiers above the
/// configuration files: the four identity variables, and a `GIT_CONFIG_COUNT`
/// triple naming all six keys a provisioned clone's configuration holds.
///
/// What `hostile_config` does for the files, so a test of an identity fails on
/// every machine and not only on the ones that export these. All six keys, so a
/// defence covering part of them cannot pass unseen.
pub fn hostile_git_identity_env(cmd: &mut std::process::Command) -> &mut std::process::Command {
    const KEYS: [(&str, &str); 6] = [
        ("user.name", "Env Config User"),
        ("user.email", "env-config-user@example.invalid"),
        ("author.name", "Env Config Author"),
        ("author.email", "env-config-author@example.invalid"),
        ("committer.name", "Env Config Committer"),
        ("committer.email", "env-config-committer@example.invalid"),
    ];
    cmd.env("GIT_AUTHOR_NAME", "Env Author")
        .env("GIT_AUTHOR_EMAIL", "env-author@example.invalid")
        .env("GIT_COMMITTER_NAME", "Env Committer")
        .env("GIT_COMMITTER_EMAIL", "env-committer@example.invalid")
        .env("GIT_CONFIG_COUNT", KEYS.len().to_string());
    for (i, (key, value)) in KEYS.iter().enumerate() {
        cmd.env(format!("GIT_CONFIG_KEY_{i}"), key)
            .env(format!("GIT_CONFIG_VALUE_{i}"), value);
    }
    cmd
}

/// The git a test starts, which answers for the repository it is started in alone. One git started
/// from a hook has the variables of that hook's repository, and so does every program under it, a
/// test's fixture among them: its settings and its commits would be written there.
pub fn git_command() -> Command {
    let mut git = Command::new("git");
    for var in crate::release::git::local_vars().expect("git lists its variables") {
        git.env_remove(var);
    }
    git
}

/// What [`git_command`] in `dir` gives for `args`, an exit other than zero among it.
///
/// # Errors
/// git could not be started.
pub fn git_at(dir: &Path, args: &[&str]) -> Result<sh::Output, sh::Spawn> {
    crate::release::git::named(dir, args, &[], None)
}

/// What [`git_at`] prints for `args` that go through, without the space round it.
pub fn git(dir: &Path, args: &[&str]) -> String {
    let out = git_at(dir, args).expect("git starts");
    assert!(out.ok(), "git {}: {}", args.join(" "), out.log());
    out.stdout.trim().to_string()
}

/// The lines under `dirs` that start git by its name, as `<file>:<line>`, the files `but` left out.
/// A test's git is one of the above.
pub fn starts_git_itself(dirs: &[&str], but: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    let mut owed: Vec<PathBuf> = dirs.iter().map(PathBuf::from).collect();
    while let Some(at) = owed.pop() {
        if at.is_dir() {
            let within = std::fs::read_dir(&at).expect("a directory of the sources reads");
            owed.extend(within.map(|one| one.expect("an entry of it reads").path()));
            continue;
        }
        let is_source = at.extension().is_some_and(|ending| ending == "rs");
        if !is_source || but.iter().any(|name| at.ends_with(name)) {
            continue;
        }
        let text = std::fs::read_to_string(&at).expect("a source reads");
        for (n, line) in text.lines().enumerate() {
            let named = line.contains("new(\"git\")") || line.contains(", \"git\",");
            if named || line.trim() == "\"git\"," {
                found.push(format!("{}:{}", at.display(), n + 1));
            }
        }
    }
    found.sort();
    found
}

/// The variables git hands a hook of the repository at `other`, with their
/// values: its git directory, work tree, index, common directory and object
/// store, and a key given on git's command line. A read that names its
/// repository by its directory answers the same with these set as without.
///
/// It writes nothing: the test sets them through the `OwnProcess` that
/// `homma_fixture::own_process` gives it in a process of its own. A read of
/// git is made first, so the list of variables homma clears is read before
/// any of them is set.
pub fn a_hook_s_variables(other: &Path) -> [(&'static str, PathBuf); 8] {
    let _ = crate::release::git::common_dir(other);
    let git = other.join(".git");
    [
        ("GIT_DIR", git.clone()),
        ("GIT_WORK_TREE", other.to_path_buf()),
        ("GIT_COMMON_DIR", git.clone()),
        ("GIT_INDEX_FILE", git.join("index")),
        ("GIT_OBJECT_DIRECTORY", git.join("objects")),
        ("GIT_CONFIG_COUNT", PathBuf::from("1")),
        ("GIT_CONFIG_KEY_0", PathBuf::from("core.hooksPath")),
        ("GIT_CONFIG_VALUE_0", PathBuf::from("handed-hooks")),
    ]
}

/// A commit of `message` over the index on the branch checked out in the repository at `dir`, signed
/// with a signature no program made, and its id. The repository is set to show signatures, through a
/// program that answers every check with words of its own, so git writes them wherever it shows one.
///
/// The program is git, which is there wherever a test of git runs, and which knows none of what it is
/// asked here and says so.
pub fn signed_commit(dir: &Path, message: &str) -> String {
    let made = |args: &[&str], stdin: Option<&str>| {
        let out = crate::release::git::named(dir, args, &[], stdin).expect("git starts");
        assert!(out.ok(), "git {args:?}: {}", out.stderr);
        out.stdout.trim().to_string()
    };
    let tree = made(&["write-tree"], None);
    let parent = crate::release::git::sha(dir, "HEAD")
        .map_or_else(|_| String::new(), |p| format!("parent {p}\n"));
    let who = "t <t@t> 1788000000 +0000";
    let object = format!(
        "tree {tree}\n{parent}author {who}\ncommitter {who}\ngpgsig -----BEGIN PGP SIGNATURE-----\n \n \
         -----END PGP SIGNATURE-----\n\n{message}\n"
    );
    let id = made(
        &["hash-object", "-t", "commit", "-w", "--stdin"],
        Some(&object),
    );
    made(&["update-ref", "HEAD", &id], None);
    made(&["config", "gpg.program", "git"], None);
    made(&["config", "log.showSignature", "true"], None);
    id
}

#[cfg(test)]
#[path = "testing_tests.rs"]
mod tests;
