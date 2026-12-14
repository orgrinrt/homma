//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A start leaves the tree as it found it: over a fixture whose clone has no file of its own and
//! whose ignore file names none, after the start, the prompt and the terminal among them, the
//! status, the index, every ignore file and the head of every clone are what they were, the records
//! lie under the common git directory, the clone's own file was not made and no commit exists.

mod support;

use std::path::{Path, PathBuf};

use support::handing::with_file;
use support::repos::{cloned, remote, repository};
use support::seats::{run_git, text};
use support::start::{PROMPT_TABLE, run, said, without_a_role};
use support::steps::{check_row, step, wait, with_steps};

/// What a start must leave alone.
#[derive(Debug, PartialEq, Eq)]
struct Tree {
    /// `git status --porcelain`.
    status:  String,
    /// The index, entry by entry.
    index:   String,
    /// Every ignore file, by path, with its bytes.
    ignores: Vec<(PathBuf, Vec<u8>)>,
    /// The head of the clone and of every clone under it.
    heads:   Vec<(String, String)>,
    /// The commits of the clone, all refs.
    commits: String,
    /// Whether the clone has a file of its own.
    own:     bool,
}

/// Every ignore file under `dir`, the git directory's own `info/exclude` among them.
fn ignore_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        let name = entry.file_name();
        if name == ".git" {
            let exclude = path.join("info/exclude");
            if exclude.exists() {
                found.push(exclude);
            }
        } else if path.is_dir() {
            ignore_files(&path, found);
        } else if name == ".gitignore" {
            found.push(path);
        }
    }
}

/// The tree at `root` as a start must leave it.
fn tree(root: &Path) -> Tree {
    let mut files = Vec::new();
    ignore_files(root, &mut files);
    files.sort();
    let mut heads = vec![(
        ".".to_string(),
        run_git(root, &["rev-parse", "HEAD"]).trim().to_string(),
    )];
    let mut under: Vec<_> = std::fs::read_dir(root)
        .unwrap()
        .flatten()
        .filter(|e| e.path().join(".git").exists())
        .collect();
    under.sort_by_key(std::fs::DirEntry::file_name);
    for entry in under {
        heads.push((
            entry.file_name().to_string_lossy().into_owned(),
            run_git(&entry.path(), &["rev-parse", "HEAD"])
                .trim()
                .to_string(),
        ));
    }
    Tree {
        status: run_git(root, &["status", "--porcelain"]),
        index: run_git(root, &["ls-files", "-s"]),
        ignores: files
            .into_iter()
            .map(|f| {
                let bytes = std::fs::read(&f).unwrap();
                (f, bytes)
            })
            .collect(),
        heads,
        commits: run_git(root, &["rev-list", "--all", "--count"]),
        own: root.join("homma.local.toml").exists(),
    }
}

/// The host's own config directory, outside the clone, so what the surface writes there is no part
/// of the tree.
fn host() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

/// A start of `startup` with the host's config in `host`.
fn started(root: &Path, host: &Path) -> std::process::Output {
    run(root, &[], "{\"source\":\"startup\"}", &[(
        "CLAUDE_CONFIG_DIR",
        host.to_str().unwrap(),
    )])
}

/// The fixture: the prompt table, the role `builder` by the key with two steps that write nothing,
/// and the role `reviewer`, its surface holding keys that reach the clone's own `.claude`.
fn keyed() -> tempfile::TempDir {
    with_steps(
        PROMPT_TABLE,
        &[step("a", &["true"], ""), step("b", &["true"], "after = [\"a\"]")],
        &[step("c", &["true"], "")],
    )
}

/// [`keyed`] with a surface that holds no key and no value, so the clone's places have nothing
/// written to them, committed.
fn fixture() -> tempfile::TempDir {
    let d = keyed();
    without_keys(d.path());
    d
}

/// The surface of the fixture at `root` holding no key and no value, committed.
fn without_keys(root: &Path) {
    for file in ["literals", "tables", "overlay", "values"] {
        std::fs::write(root.join(format!("registry/{file}.toml")), "").unwrap();
    }
    support::surface::edit(
        root,
        "registry/classes.toml",
        "values = [\"building_effort\", \"building_tone\", \"building_turns\", \"building_tools\"]\n",
        "",
    );
    run_git(root, &["commit", "-qam", "a surface with no key"]);
}

/// The bytes of every file of the clone at `root` and of its git directory, by path, except the
/// start's own directory under the git directory and the index, which the tree's `index` field holds
/// entry by entry.
fn held(root: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    fn walk(base: &Path, dir: &Path, found: &mut std::collections::BTreeMap<String, Vec<u8>>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            let rel = path
                .strip_prefix(base)
                .unwrap()
                .to_string_lossy()
                .into_owned();
            if rel == ".git/homma" || rel == ".git/index" || rel.ends_with(".lock") {
                continue;
            }
            if path.is_dir() && !path.is_symlink() {
                walk(base, &path, found);
            } else {
                found.insert(rel, std::fs::read(&path).unwrap_or_default());
            }
        }
    }
    let mut found = std::collections::BTreeMap::new();
    walk(root, root, &mut found);
    found
}

/// The records of a start lie under the common git directory.
fn records_lie_under_the_git_directory(root: &Path) {
    for file in ["homma/start.toml", "homma/seat.toml"] {
        assert!(root.join(".git").join(file).is_file(), "{file}");
    }
}

// The surface of the fixture reaches the clone, and an ignore file names every path a start writes
// there. Mutation: a start that writes a path no ignore file names shows it in the status and fails
// the equality; one that writes nothing into the clone fails the assertion that it was reached; one
// that rewrites a file the clone already had, an ignored one or one of the git directory, fails the
// assertion over every existing file.
#[test]
fn a_start_leaves_the_tree_as_it_found_it() {
    let d = keyed();
    let host = host();
    let before = tree(d.path());
    let files = held(d.path());
    assert!(
        files.contains_key(".git/HEAD"),
        "the files held include the git directory's"
    );
    let out = started(d.path(), host.path());
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert!(
        d.path().join(".claude/settings.local.json").is_file(),
        "the surface reached the clone"
    );
    assert_eq!(tree(d.path()), before);
    assert!(!before.own);
    let after = held(d.path());
    for (path, bytes) in &files {
        assert_eq!(
            after.get(path),
            Some(bytes),
            "{path} is as the start found it"
        );
    }
    records_lie_under_the_git_directory(d.path());
}

// Mutation: a start whose write of the project's settings is not asked of git leaves the file in the
// tree, which fails the second assertion and shows in the status the third reads; one that is
// asked and not refused fails the first.
#[test]
fn where_the_surface_holds_keys_a_start_s_write_is_refused_where_the_local_file_is_not_ignored() {
    let d = keyed();
    let host = host();
    support::seats::put(
        d.path(),
        ".gitignore",
        "/.claude/agents/\n/.claude/hooks/\n/homma.local.toml\n",
    );
    run_git(d.path(), &["add", ".gitignore"]);
    run_git(d.path(), &[
        "commit",
        "-qm",
        "the local file no longer ignored",
    ]);
    let before = tree(d.path());
    let out = started(d.path(), host.path());
    let said = said(&out);
    assert!(
        said.contains(".claude/settings.local.json is not ignored in this tree"),
        "the refusal names the path: {said}"
    );
    assert!(!d.path().join(".claude/settings.local.json").exists());
    assert_eq!(tree(d.path()), before, "the tree is as the start found it");
}

/// Every file under `dir`, by its path from `dir`, sorted.
fn files_under(dir: &Path) -> std::collections::BTreeSet<String> {
    fn walk(base: &Path, dir: &Path, found: &mut std::collections::BTreeSet<String>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(base, &path, found);
            } else {
                let rel = path.strip_prefix(base).unwrap();
                found.insert(rel.to_string_lossy().into_owned());
            }
        }
    }
    let mut found = std::collections::BTreeSet::new();
    walk(dir, dir, &mut found);
    found
}

// The files a start and its steps make in the git directory are these and no others: the two
// records and the three locks of the tree, the file of each step's output beside them, and the
// clone's run lock under the common git directory. Mutation: a file of another name, a lock of the
// tree the design does not name, or a step's output outside the git directory, fails the equality.
#[test]
fn a_start_makes_in_the_git_directory_the_records_the_locks_and_the_steps_files_and_no_other() {
    let d = fixture();
    let host = host();
    let before = files_under(&d.path().join(".git"));
    let out = started(d.path(), host.path());
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    let made: Vec<String> = files_under(&d.path().join(".git"))
        .difference(&before)
        .cloned()
        .collect();
    // The generation record and the lock of the start record's writers are older than the locks and
    // the steps' files; the section on what a start leaves untouched names the first, and names
    // the second nowhere.
    let mut allowed: Vec<String> = [
        "homma/generated.toml",
        "homma/seat.toml",
        "homma/start.toml.lock",
        "homma/start-clone-run.lock",
        "homma/start-queue.lock",
        "homma/start-run.lock",
        "homma/start-start.lock",
        "homma/start-step.a.out",
        "homma/start-step.b.out",
        "homma/start.toml",
    ]
    .map(str::to_string)
    .to_vec();
    allowed.sort();
    assert_eq!(made, allowed);
    // Nothing of it is in the tree: the status and the ignore files are what they were.
    assert_eq!(run_git(d.path(), &["status", "--porcelain"]), "");
}

// Mutation: a removal or the listing writing a file of its own into the git directory fails the
// equality with a start of no removal and no root, which runs no process of the steps, and that
// process's locks; one writing into the tree fails the status. Each runs in a sandbox.
#[cfg(target_os = "linux")]
#[test]
fn a_start_with_a_removal_and_its_listing_makes_no_file_a_start_without_them_does_not() {
    use support::removals::{Sandbox, plant, removal};
    let made = |taking: bool| {
        let sandbox = Sandbox::new();
        let roots = sandbox.base.join("roots");
        plant(&roots.join("a.txt"), "a");
        if taking {
            let row = removal("tidy", &[roots.join("a.txt").to_str().unwrap()]);
            sandbox.given(&[&roots], "found_seconds = 30\n", &["tidy"], &[row]);
        } else {
            sandbox.given(&[], "", &[], &[]);
        }
        let before = files_under(&sandbox.git_dir());
        assert_eq!(sandbox.bind_and_wait().status.code(), Some(0));
        assert_eq!(roots.join("a.txt").exists(), !taking);
        let made: Vec<String> = files_under(&sandbox.git_dir())
            .difference(&before)
            .cloned()
            .collect();
        (made, run_git(&sandbox.repo, &["status", "--porcelain"]))
    };
    let (mut without, status) = made(false);
    without.extend(
        ["homma/start-clone-run.lock", "homma/start-queue.lock", "homma/start-run.lock"]
            .map(str::to_string),
    );
    without.sort();
    assert_eq!(made(true), (without, status));
}

// The files of the tree's git directory after a start with a program named for its failures, a
// check row with inputs and a failing step, and a rehearsal after it: the files above and the
// record of checks passed, the file of failures owed, the file of the hand-on lock and the
// rehearsal's file, and no other; the program fails, so no id is handed and no file of ids handed is
// made. Mutation: a file of another name, or one of the four not made, fails the equality.
#[test]
fn a_start_and_a_rehearsal_make_in_the_git_directory_the_files_the_design_names_and_no_other() {
    let keys = "session_field = \"session_id\"\nsession_variable = \"FIXTURE_SESSION\"\n";
    let d = with_file(
        &[
            check_row("a", &["true"], "inputs = [\"in.txt\"]\nlimit = 100"),
            step("f", &["false"], ""),
        ],
        keys,
        "exit 1",
    );
    without_keys(d.path());
    std::fs::write(d.path().join("in.txt"), "one").unwrap();
    let before = files_under(&d.path().join(".git"));
    let payload = "{\"source\":\"startup\",\"session_id\":\"s-1\"}";
    let out = run(d.path(), &[], payload, &[("FIXTURE_REGION", "north")]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(wait(d.path()).status.code(), Some(1));
    let rehearsed = run(d.path(), &["rehearse"], "", &[
        ("FIXTURE_SESSION", "s-1"),
        ("FIXTURE_REGION", "north"),
    ]);
    assert_eq!(rehearsed.status.code(), Some(1), "{}", said(&rehearsed));
    let made: Vec<String> = files_under(&d.path().join(".git"))
        .difference(&before)
        .cloned()
        .collect();
    let mut allowed: Vec<String> = [
        "homma/checks-passed.toml",
        "homma/generated.toml",
        "homma/seat.toml",
        "homma/start-clone-run.lock",
        "homma/start-hand-on.lock",
        "homma/start-owed.toml",
        "homma/start-queue.lock",
        "homma/start-rehearsal.txt",
        "homma/start-run.lock",
        "homma/start-start.lock",
        "homma/start-step.a.out",
        "homma/start-step.f.out",
        "homma/start.toml",
        "homma/start.toml.lock",
    ]
    .map(str::to_string)
    .to_vec();
    allowed.sort();
    assert_eq!(made, allowed);
}

#[test]
fn a_start_that_finds_its_clones_where_they_stand_leaves_them_as_they_are() {
    let up = remote("thing", 2);
    let a = step("a", &["true"], "repositories = [\"lib\"]");
    let d = support::repos::fixture(
        &support::repos::table(),
        &format!("{}{}", repository("lib", &up.path, None), a.1),
        &[("launching", "steps = [\"a\"]\nreads = [\"lib\"]")],
    );
    without_keys(d.path());
    cloned(d.path(), &up.path, "thing");
    let host = host();
    let before = tree(d.path());
    let out = started(d.path(), host.path());
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    assert_eq!(tree(d.path()), before);
}

/// The fixture with no role set, the start made and let through for lack of a role.
fn unbound() -> (tempfile::TempDir, tempfile::TempDir) {
    let d = fixture();
    without_a_role(d.path());
    (d, host())
}

#[test]
fn a_prompt_that_binds_a_role_where_the_clone_has_no_file_leaves_the_tree_as_it_found_it() {
    let (d, host) = unbound();
    let before = tree(d.path());
    let vars = [("CLAUDE_CONFIG_DIR", host.path().to_str().unwrap())];
    let out = run(d.path(), &[], "{\"source\":\"startup\"}", &vars);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let out = run(d.path(), &["prompt", "--text"], "role: reviewer", &vars);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    assert!(
        text(&out).contains("reviewer"),
        "the role is bound: {}",
        said(&out)
    );
    assert_eq!(tree(d.path()), before);
    records_lie_under_the_git_directory(d.path());
}

#[test]
fn a_prompt_that_is_refused_leaves_the_tree_as_it_found_it() {
    let (d, host) = unbound();
    let before = tree(d.path());
    let vars = [("CLAUDE_CONFIG_DIR", host.path().to_str().unwrap())];
    let out = run(d.path(), &[], "{\"source\":\"startup\"}", &vars);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let out = run(d.path(), &["prompt", "--text"], "role: nobody", &vars);
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    assert_eq!(tree(d.path()), before);
}

#[cfg(unix)]
mod terminal {
    use super::{Path, tree, unbound};
    use crate::support::start::bound_role;
    use crate::support::terminal::{self, END_OF_INPUT};

    /// A start with a terminal for its input and `ask_seconds` set, answered by `then`.
    fn asked(
        root: &Path,
        host: &Path,
        then: impl FnOnce(&mut terminal::Terminal),
    ) -> terminal::Ended {
        let mut term = terminal::begin(root, &[], &[("CLAUDE_CONFIG_DIR", host.to_str().unwrap())]);
        term.until(|seen| seen.iter().any(|l| l.trim() == "reviewer"));
        then(&mut term);
        term.end()
    }

    /// The fixture whose table sets `ask_seconds`.
    fn asking() -> (tempfile::TempDir, tempfile::TempDir) {
        let (d, host) = unbound();
        super::support::surface::edit(
            d.path(),
            "homma.toml",
            "binds = [\"startup\"]\n",
            "binds = [\"startup\"]\nask_seconds = 20\n",
        );
        super::support::seats::run_git(d.path(), &["commit", "-qam", "ask"]);
        (d, host)
    }

    #[test]
    fn a_role_a_person_names_where_the_clone_has_no_file_leaves_the_tree_as_it_found_it() {
        let (d, host) = asking();
        let before = tree(d.path());
        let ended = asked(d.path(), host.path(), |t| t.line("reviewer"));
        assert_eq!(ended.code, Some(0), "{}", ended.said);
        assert_eq!(bound_role(d.path()).as_deref(), Some("reviewer"));
        assert_eq!(tree(d.path()), before);
        assert!(!d.path().join("homma.local.toml").exists());
    }

    #[test]
    fn an_ask_that_ends_as_no_role_leaves_the_tree_as_it_found_it() {
        for end in [b"\n".as_slice(), END_OF_INPUT] {
            let (d, host) = asking();
            let before = tree(d.path());
            let ended = asked(d.path(), host.path(), |t| t.type_in(end));
            assert_eq!(ended.code, Some(0), "{}", ended.said);
            assert_eq!(tree(d.path()), before);
        }
    }
}
