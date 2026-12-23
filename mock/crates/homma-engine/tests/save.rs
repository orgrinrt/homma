//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma save` by the built engine, over a bare repository made in the test's own directory.

#![cfg(unix)]

mod support;

use std::path::{Path, PathBuf};

use homma_core::testing::set_hooks_path;
use support::{bin, git, git_in, minimal_config_toml};

/// A bare repository in a directory of its own, and clones of it beside it.
struct Remote {
    dir: tempfile::TempDir,
}

impl Remote {
    /// A remote with nothing on it.
    fn empty() -> Self {
        let dir = tempfile::tempdir().unwrap();
        git_in(dir.path(), &[
            "init",
            "-q",
            "--bare",
            "-b",
            "main",
            "remote.git",
        ]);
        Self {
            dir,
        }
    }

    /// A remote whose `main` holds the file `seed`, of three lines.
    fn seeded() -> Self {
        let remote = Self::empty();
        let seed = remote.clone_named("seeding");
        write(&seed, "seed", "one\ntwo\nthree\n");
        committed(&seed, "seed", "feat: seed");
        git_in(&seed, &["push", "-q", "origin", "main"]);
        remote
    }

    fn git_dir(&self) -> PathBuf {
        self.dir.path().join("remote.git")
    }

    /// A clone whose own hooks run, whatever the machine names for every repository.
    fn clone_named(&self, name: &str) -> PathBuf {
        git_in(self.dir.path(), &["clone", "-q", "remote.git", name]);
        let clone = self.dir.path().join(name);
        for (key, value) in [("user.email", "t@t"), ("user.name", "t"), ("commit.gpgsign", "false")]
        {
            git_in(&clone, &["config", key, value]);
        }
        set_hooks_path(&clone, ".git/hooks");
        clone
    }

    /// The commit `branch` is at on the remote, empty where it has none.
    fn tip(&self, branch: &str) -> String {
        said(&self.git_dir(), &[
            "for-each-ref",
            "--format=%(objectname)",
            &format!("refs/heads/{branch}"),
        ])
    }
}

fn write(root: &Path, path: &str, text: &str) {
    let file = root.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

fn read(root: &Path, path: &str) -> String {
    std::fs::read_to_string(root.join(path)).unwrap()
}

/// What git answers `args` with at `root`.
fn said(root: &Path, args: &[&str]) -> String {
    let out = git().arg("-C").arg(root).args(args).output().unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8(out.stdout)
        .unwrap()
        .trim_end()
        .to_string()
}

fn head(root: &Path) -> String {
    said(root, &["rev-parse", "HEAD"])
}

/// `path` committed at `root`, and the commit.
fn committed(root: &Path, path: &str, subject: &str) -> String {
    git_in(root, &["add", path]);
    git_in(root, &["commit", "-q", "-m", subject]);
    head(root)
}

/// An executable hook `name` of the clone at `root`.
fn hook(root: &Path, name: &str, body: &str) {
    use std::os::unix::fs::PermissionsExt as _;
    let hooks = root.join(".git/hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    let file = hooks.join(name);
    std::fs::write(&file, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// A run's exit, and what it printed on each stream.
type Ran = (Option<i32>, String, String);

/// What `homma save` with `args` gave, called in `here`.
fn save(here: &Path, args: &[&str]) -> Ran {
    let out = bin()
        .current_dir(here)
        .arg("save")
        .args(args)
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

/// That the save of `here` landed on `branch`: one line says it, and the remote and the clone are at
/// the commit it names.
fn landed(remote: &Remote, here: &Path, branch: &str, ran: &Ran) {
    assert_eq!((ran.0, ran.2.as_str()), (Some(0), ""), "{}", ran.1);
    let at = head(here);
    assert_eq!(
        remote.tip(branch),
        at,
        "the remote's branch is at the clone's head"
    );
    let line = format!("saved {} on origin/{branch}", &at[.. 12]);
    assert!(ran.1.starts_with(&line), "{}", ran.1);
    assert_eq!(ran.1.lines().count(), 1, "{}", ran.1);
}

/// That the save failed with nothing on standard output, and what it said.
fn failed(ran: Ran) -> String {
    assert_eq!((ran.0, ran.1.as_str()), (Some(1), ""), "{}", ran.2);
    ran.2
}

// Mutation that fails it: the push left out, or an exit of 0 whatever it gave.
#[test]
fn a_save_leaves_the_remote_at_the_clone_s_head() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    write(&a, "seed", "one\n2\nthree\n");
    let ran = save(&a, &["--message", "feat: two", "seed"]);
    landed(&remote, &a, "main", &ran);
    assert_eq!(said(&a, &["log", "-1", "--format=%s"]), "feat: two");
    assert_eq!(said(&a, &["status", "--porcelain"]), "");
    // a branch the remote has not
    git_in(&a, &["switch", "-q", "-c", "work/x"]);
    write(&a, "new", "new\n");
    let ran = save(&a, &["-m", "feat: new", "new"]);
    landed(&remote, &a, "work/x", &ran);
}

#[test]
fn a_save_makes_the_first_commit_of_an_empty_remote() {
    let remote = Remote::empty();
    let a = remote.clone_named("a");
    write(&a, "first", "first\n");
    let ran = save(&a, &["-m", "feat: first", "first"]);
    landed(&remote, &a, "main", &ran);
}

// Mutation that fails it: the exit of the push dropped; the commit undone, or made twice by the
// second call; or the second call's unchanged path read as nothing to save.
#[test]
fn a_push_the_remote_refuses_fails_the_save_and_the_same_line_lands_it_later() {
    for again in [&["-m", "feat: two", "seed"][..], &[]] {
        let remote = Remote::seeded();
        let a = remote.clone_named("a");
        let before = remote.tip("main");
        // the remote shows the branch and takes no push to it
        git_in(&remote.git_dir(), &[
            "config",
            "receive.hideRefs",
            "refs/heads/main",
        ]);
        write(&a, "seed", "one\n2\nthree\n");
        let err = failed(save(&a, &["-m", "feat: two", "seed"]));
        let made = head(&a);
        assert_ne!(made, before, "the commit is made and kept");
        assert_eq!(remote.tip("main"), before);
        let line = format!("homma: {} is committed", &made[.. 12]);
        assert!(err.starts_with(&line), "{err}");
        assert!(
            err.contains(": git refused; "),
            "not a race that was lost: {err}"
        );
        assert!(err.contains("hidden ref"), "git's words are there: {err}");
        assert!(err.contains("`homma save`"), "{err}");
        git_in(&remote.git_dir(), &[
            "config",
            "--unset",
            "receive.hideRefs",
        ]);
        let ran = save(&a, again);
        landed(&remote, &a, "main", &ran);
        assert_eq!(head(&a), made, "no second commit");
    }
}

// Mutation that fails it: the push made after a commit that was not, which sends nothing and exits 0.
#[test]
fn a_commit_a_hook_refuses_fails_the_save_and_nothing_is_pushed() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    let before = head(&a);
    hook(&a, "commit-msg", "echo 'no such subject' >&2; exit 1");
    write(&a, "seed", "changed\n");
    let err = failed(save(&a, &["-m", "nonsense", "seed"]));
    assert!(err.starts_with("homma: nothing was committed"), "{err}");
    assert!(err.contains("no such subject"), "{err}");
    assert_eq!((head(&a), remote.tip("main")), (before.clone(), before));
}

/// A commit of another clone that writes `path`, pushed to `main`.
fn theirs(remote: &Remote, path: &str, text: &str) -> String {
    let b = remote.clone_named("b");
    write(&b, path, text);
    let at = committed(&b, path, "feat: theirs");
    git_in(&b, &["push", "-q", "origin", "main"]);
    at
}

// Mutation that fails it: the branch rebased onto the remote's, which renames the clone's commit, or
// forced over it, which loses the other's.
#[test]
fn a_branch_that_moved_is_merged_in_and_no_commit_is_renamed() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    write(&a, "mine", "mine\n");
    let mine = committed(&a, "mine", "feat: mine");
    let other = theirs(&remote, "theirs", "theirs\n");
    write(&a, "more", "more\n");
    let ran = save(&a, &["-m", "feat: more", "more"]);
    landed(&remote, &a, "main", &ran);
    assert!(
        ran.1.contains(", 3 commits, origin's own merged in"),
        "{}",
        ran.1
    );
    for commit in [&mine, &other] {
        git_in(&a, &["merge-base", "--is-ancestor", commit, "HEAD"]);
    }
    assert_eq!(
        said(&a, &["log", "-1", "--format=%s"]),
        "chore: merge origin/main into main"
    );
    assert_eq!(read(&a, "theirs"), "theirs\n");
}

/// A `pre-push` of `a` that lets a commit of `b` in first at each of the first `times` pushes, so the
/// branch moves under each.
fn race(a: &Path, b: &Path, times: u32) {
    let b = b.display();
    hook(
        a,
        "pre-push",
        &format!(
            "n=$(cat '{b}/n' 2>/dev/null || echo 0); [ \"$n\" -lt {times} ] || exit 0\n\
             echo $((n + 1)) > '{b}/n'\n\
             for v in $(git rev-parse --local-env-vars); do unset \"$v\"; done\n\
             git -C '{b}' commit -q --allow-empty -m \"feat: race $n\" && git -C '{b}' push -q \
             origin main"
        ),
    );
}

// Mutation that fails it: one try, which gives up at the first race, or a retry that pushes the same
// head again.
#[test]
fn a_push_that_loses_to_another_writer_is_made_again_over_what_came() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    let b = remote.clone_named("b");
    race(&a, &b, 2);
    write(&a, "mine", "mine\n");
    let ran = save(&a, &["-m", "feat: mine", "mine"]);
    landed(&remote, &a, "main", &ran);
    let subjects = said(&a, &["log", "--format=%s"]);
    for subject in ["feat: race 0", "feat: race 1", "feat: mine"] {
        assert!(subjects.lines().any(|line| line == subject), "{subjects}");
    }
}

// Mutation that fails it: no bound on the tries, or a lost race told as a refusal.
#[test]
fn a_branch_that_moves_under_every_push_is_told_from_a_refusal() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    let b = remote.clone_named("b");
    race(&a, &b, 99);
    let manifest = format!("{}\n[save]\ntries = 2\n", minimal_config_toml());
    write(&a, "homma.toml", &manifest);
    write(&a, "mine", "mine\n");
    let err = failed(save(&a, &["-m", "feat: mine", "mine"]));
    assert!(
        err.contains("the branch moved there under each of 2 pushes"),
        "{err}"
    );
    assert_eq!(read(&b, "n").trim(), "2");
    assert_eq!(said(&a, &["status", "--porcelain", "-uno"]), "");
}

// Mutation that fails it: the merge begun and left, or its markers in the file.
#[test]
fn a_conflict_names_the_path_and_leaves_the_tree_as_it_was() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    theirs(&remote, "seed", "one\ntheirs\nthree\n");
    write(&a, "seed", "one\nmine\nthree\n");
    let err = failed(save(&a, &["-m", "feat: mine", "seed"]));
    assert!(err.contains("conflicts in seed"), "{err}");
    assert!(!a.join(".git/MERGE_HEAD").exists());
    assert_eq!(read(&a, "seed"), "one\nmine\nthree\n");
    assert_eq!(said(&a, &["status", "--porcelain"]), "");
    assert_eq!(said(&a, &["log", "-1", "--format=%s"]), "feat: mine");
}

// Mutation that fails it: an edit nobody saved overwritten by the merge.
#[test]
fn an_edit_that_is_not_saved_is_left_where_the_merge_would_change_its_file() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    theirs(&remote, "seed", "one\ntheirs\nthree\n");
    write(&a, "seed", "an edit\n");
    write(&a, "mine", "mine\n");
    let err = failed(save(&a, &["-m", "feat: mine", "mine"]));
    assert!(err.contains("seed"), "git names the file: {err}");
    assert_eq!(read(&a, "seed"), "an edit\n");
    assert!(!a.join(".git/MERGE_HEAD").exists());
}

// Mutation that fails it: everything changed added, or the index committed whole.
#[test]
fn only_what_is_named_is_committed_and_the_rest_is_as_it_was() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    write(&a, "mine", "mine\n");
    write(&a, "staged", "staged\n");
    write(&a, "loose", "loose\n");
    git_in(&a, &["add", "staged"]);
    let ran = save(&a, &["-m", "feat: mine", "mine"]);
    landed(&remote, &a, "main", &ran);
    assert_eq!(
        said(&a, &["show", "--name-only", "--format=", "HEAD"]),
        "mine"
    );
    assert_eq!(said(&a, &["status", "--porcelain"]), "A  staged\n?? loose");
}

// Mutation that fails it: a path that is gone refused, a directory read as its files on the disk, or
// a path read as a pattern.
#[test]
fn a_file_taken_away_a_directory_and_a_path_from_below_are_each_saved() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    for path in ["dir/one", "dir/two", "dir/deep/three", "a[1].ts", "a1.ts"] {
        write(&a, path, "text\n");
    }
    let ran = save(&a, &["-m", "feat: files", "."]);
    landed(&remote, &a, "main", &ran);
    // gone from the disk, and gone from the index too
    std::fs::remove_file(a.join("dir/one")).unwrap();
    git_in(&a, &["rm", "-q", "dir/two"]);
    let ran = save(&a, &["-m", "feat: gone", "dir/one", "dir/two"]);
    landed(&remote, &a, "main", &ran);
    assert_eq!(said(&a, &["ls-files", "dir"]), "dir/deep/three");
    // a directory, from below the top
    write(&a, "dir/deep/four", "text\n");
    std::fs::remove_file(a.join("dir/deep/three")).unwrap();
    let ran = save(&a.join("dir"), &["-m", "feat: deep", "deep"]);
    landed(&remote, &a, "main", &ran);
    assert_eq!(said(&a, &["ls-files", "dir"]), "dir/deep/four");
    // a path means itself, whatever it holds
    write(&a, "a[1].ts", "changed\n");
    write(&a, "a1.ts", "changed\n");
    let ran = save(&a, &["-m", "feat: named", "a[1].ts"]);
    landed(&remote, &a, "main", &ran);
    assert_eq!(
        said(&a, &["show", "--name-only", "--format=", "HEAD"]),
        "a[1].ts"
    );
    assert_eq!(said(&a, &["diff", "--name-only"]), "a1.ts");
}

// Mutation that fails it: the push made to the branch's upstream, or the upstream set.
#[test]
fn a_branch_that_tracks_another_is_pushed_to_its_own_name() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    let main = remote.tip("main");
    git_in(&a, &["switch", "-q", "-c", "work/x", "origin/main"]);
    write(&a, "mine", "mine\n");
    let ran = save(&a, &["-m", "feat: mine", "mine"]);
    landed(&remote, &a, "work/x", &ran);
    assert_eq!(remote.tip("main"), main);
    assert_eq!(
        said(&a, &["rev-parse", "--abbrev-ref", "@{u}"]),
        "origin/main"
    );
    // a branch of the clone's own is tracked by the remote named `.`, which is the clone itself
    git_in(&a, &["switch", "-q", "--track", "-c", "work/y", "main"]);
    write(&a, "yours", "yours\n");
    let ran = save(&a, &["-m", "feat: yours", "yours"]);
    landed(&remote, &a, "work/y", &ran);
}

// Mutation that fails it: exit 0 where the call put nothing on the remote.
#[test]
fn a_save_of_nothing_exits_1_and_makes_no_commit() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    write(&a, ".gitignore", "build\n");
    let ran = save(&a, &["-m", "chore: ignore", ".gitignore"]);
    landed(&remote, &a, "main", &ran);
    let before = head(&a);
    write(&a, "build/out", "out\n");
    for (args, starts) in [
        (&["-m", "feat: x", "seed"][..], "homma: nothing to save"),
        (&[], "homma: nothing to save"),
        (&["-m", "feat: x", "sede"], "homma: `sede` names nothing"),
        (
            &["-m", "feat: x", "build/out"],
            "homma: nothing was committed",
        ),
    ] {
        let err = failed(save(&a, args));
        assert!(err.starts_with(starts), "{args:?}: {err}");
    }
    // a clone that is only behind is brought up by nothing here
    theirs(&remote, "theirs", "theirs\n");
    assert!(failed(save(&a, &[])).starts_with("homma: nothing to save"));
    assert_eq!(head(&a), before);
    git_in(&a, &["switch", "-q", "--detach"]);
    write(&a, "seed", "changed\n");
    assert!(failed(save(&a, &["-m", "feat: x", "seed"])).contains("on no branch"));
    assert_eq!(head(&a), before);
    // flags that do not go together are a line that cannot be read
    assert_eq!(save(&a, &["seed"]).0, Some(2));
    assert_eq!(save(&a, &["-m", "feat: x"]).0, Some(2));
}

#[test]
fn a_save_under_json_is_one_document() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    write(&a, "mine", "mine\n");
    let out = bin()
        .current_dir(&a)
        .args(["--output", "json", "save", "-m", "feat: mine", "mine"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let read: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        read,
        serde_json::json!({
            "commit": head(&a), "remote": "origin", "branch": "main", "commits": 1, "merged": false,
            "unchanged": [],
        })
    );
}

// Mutation that fails it: a merge made in the tree, which git refuses while anything is staged, or a
// clone moved over what is in it.
#[test]
fn what_is_staged_edited_or_new_beside_a_merge_is_as_it_was() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    for path in ["staged", "edited"] {
        write(&a, path, "first\n");
    }
    let ran = save(&a, &["-m", "feat: first", "staged", "edited"]);
    landed(&remote, &a, "main", &ran);
    theirs(&remote, "seed", "theirs\n");
    write(&a, "staged", "second\n");
    git_in(&a, &["add", "staged"]);
    write(&a, "edited", "second\n");
    write(&a, "new", "new\n");
    write(&a, "mine", "mine\n");
    let ran = save(&a, &["-m", "feat: mine", "mine"]);
    landed(&remote, &a, "main", &ran);
    assert_eq!(read(&a, "seed"), "theirs\n");
    assert_eq!(
        said(&a, &["status", "--porcelain"]),
        " M edited\nM  staged\n?? new"
    );
    assert_eq!(read(&a, "staged"), "second\n");
}

// Mutation that fails it: an open merge ended, or gone on under, by a save.
#[test]
fn a_merge_that_is_open_is_as_it_was_after_a_save() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    write(&a, "seed", "mine\n");
    let mine = committed(&a, "seed", "feat: mine");
    theirs(&remote, "seed", "theirs\n");
    git_in(&a, &["fetch", "-q", "origin"]);
    let merge = git()
        .arg("-C")
        .arg(&a)
        .args(["merge", "-q", "origin/main"])
        .output()
        .unwrap();
    assert!(!merge.status.success(), "the fixture conflicts");
    write(&a, "seed", "both\n");
    git_in(&a, &["add", "seed"]);
    for args in [&[][..], &["-m", "feat: both", "seed"]] {
        let err = failed(save(&a, args));
        assert!(err.contains("a merge is open here"), "{err}");
        assert_eq!(
            (head(&a), read(&a, "seed")),
            (mine.clone(), "both\n".into())
        );
        assert!(a.join(".git/MERGE_HEAD").exists());
    }
    // ended by its owner, it is what the next save pushes
    git_in(&a, &["commit", "-q", "-m", "feat: both"]);
    let ran = save(&a, &[]);
    landed(&remote, &a, "main", &ran);
}

// Mutation that fails it: the path left out of the answer, which reads as saved.
#[test]
fn a_path_that_did_not_change_is_named_beside_one_that_did() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    write(&a, "mine", "mine\n");
    let ran = save(&a, &["-m", "feat: mine", "mine", "seed"]);
    landed(&remote, &a, "main", &ran);
    assert!(ran.1.ends_with(", no change in seed\n"), "{}", ran.1);
}

// Mutation that fails it: the inner repository committed as the name of a commit no remote holds, or
// a file in it staged as nothing and told as unchanged.
#[test]
fn a_repository_inside_the_tree_is_refused_and_so_is_a_file_in_it() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    let before = head(&a);
    support::committed_crate(&a.join("dir"), "inner");
    write(&a, "dir/mine", "mine\n");
    for path in ["dir/inner", "dir", "."] {
        let err = failed(save(&a, &["-m", "feat: x", path]));
        assert!(
            err.starts_with("homma: `dir/inner/` is a repository of its own"),
            "{err}"
        );
    }
    let err = failed(save(&a, &["-m", "feat: x", "dir/inner/Cargo.toml"]));
    assert!(err.contains("nothing was committed"), "{err}");
    assert_eq!(head(&a), before);
    assert_eq!(said(&a, &["status", "--porcelain"]), "?? dir/");
}

// Mutation that fails it: what the hook staged left out of the index, which then reads it as taken
// away and staged so.
#[test]
fn a_file_a_commit_hook_stages_is_in_the_commit_and_the_tree_is_clean() {
    let remote = Remote::seeded();
    let a = remote.clone_named("a");
    hook(&a, "pre-commit", "date > made; git add made");
    write(&a, "mine", "mine\n");
    let ran = save(&a, &["-m", "feat: mine", "mine"]);
    landed(&remote, &a, "main", &ran);
    assert_eq!(
        said(&a, &["show", "--name-only", "--format=", "HEAD"]),
        "made\nmine"
    );
    assert_eq!(said(&a, &["status", "--porcelain"]), "");
}

// Mutation that fails it: `origin` named in the code, or the branch asked for at the address a
// remote is fetched from.
#[test]
fn a_save_lands_and_is_read_where_git_pushes_the_branch() {
    let remote = Remote::seeded();
    for (key, name) in [("branch.main.pushRemote", "one"), ("remote.pushDefault", "two")] {
        let a = remote.clone_named(&format!("a-{name}"));
        let main = remote.tip("main");
        let bare = remote.dir.path().join(format!("{name}.git"));
        git_in(remote.dir.path(), &[
            "clone",
            "-q",
            "--bare",
            "remote.git",
            &format!("{name}.git"),
        ]);
        git_in(&a, &["remote", "add", name, bare.to_str().unwrap()]);
        git_in(&a, &["config", key, name]);
        write(&a, "mine", "mine\n");
        let (code, out, err) = save(&a, &["-m", "feat: mine", "mine"]);
        assert_eq!((code, err.as_str()), (Some(0), ""));
        assert!(out.contains(&format!(" on {name}/main")), "{out}");
        assert_eq!(said(&bare, &["rev-parse", "main"]), head(&a));
        assert_eq!(remote.tip("main"), main);
    }
    // a remote pushed to at an address of its own
    let a = remote.clone_named("a-three");
    let main = remote.tip("main");
    let bare = remote.dir.path().join("three.git");
    git_in(remote.dir.path(), &[
        "clone",
        "-q",
        "--bare",
        "remote.git",
        "three.git",
    ]);
    git_in(&a, &[
        "remote",
        "set-url",
        "--push",
        "origin",
        bare.to_str().unwrap(),
    ]);
    write(&a, "mine", "mine\n");
    let (code, _, err) = save(&a, &["-m", "feat: mine", "mine"]);
    assert_eq!((code, err.as_str()), (Some(0), ""));
    assert_eq!(said(&bare, &["rev-parse", "main"]), head(&a));
    assert_eq!(remote.tip("main"), main);
    // and a clone with no remote commits nothing
    let a = remote.clone_named("a-none");
    git_in(&a, &["remote", "remove", "origin"]);
    write(&a, "mine", "mine\n");
    let before = head(&a);
    let err = failed(save(&a, &["-m", "feat: mine", "mine"]));
    assert!(err.starts_with("homma: there is no remote"), "{err}");
    assert_eq!(head(&a), before);
}

/// A repository whose own git directory is `.git` and has no working tree, so its hooks are where a
/// clone's are, holding what `remote` does, and a clone of it.
fn hooked(remote: &Remote) -> (PathBuf, PathBuf) {
    let root = remote.dir.path().join("hooked");
    git_in(remote.dir.path(), &[
        "clone",
        "-q",
        "--bare",
        "remote.git",
        "hooked/.git",
    ]);
    let hooks = root.join(".git/hooks");
    set_hooks_path(&root, hooks.to_str().unwrap());
    let a = remote.clone_named("a");
    git_in(&a, &[
        "remote",
        "set-url",
        "origin",
        root.join(".git").to_str().unwrap(),
    ]);
    (root, a)
}

// Mutation that fails it: an exit of 0 on the word of the push alone.
#[test]
fn a_push_that_is_taken_and_not_there_is_not_confirmed() {
    let remote = Remote::seeded();
    let (root, a) = hooked(&remote);
    hook(&root, "post-receive", "git update-ref -d refs/heads/main");
    write(&a, "mine", "mine\n");
    let err = failed(save(&a, &["-m", "feat: mine", "mine"]));
    assert!(
        err.contains("is pushed and not confirmed on origin/main"),
        "{err}"
    );
}

// Mutation that fails it: the branch held to the very commit pushed, which another writer has gone on
// from by then.
#[test]
fn a_save_another_writer_pushed_over_before_it_was_read_is_saved() {
    let remote = Remote::seeded();
    let (root, a) = hooked(&remote);
    hook(
        &root,
        "post-receive",
        "export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t\n\
         git update-ref refs/heads/main \"$(git commit-tree -p main -m 'feat: after' 'main^{tree}')\"",
    );
    write(&a, "mine", "mine\n");
    let (code, out, err) = save(&a, &["-m", "feat: mine", "mine"]);
    assert_eq!((code, err.as_str()), (Some(0), ""), "{out}");
    let there = said(&root.join(".git"), &["rev-parse", "main"]);
    assert_ne!(there, head(&a));
    git_in(&root.join(".git"), &[
        "merge-base",
        "--is-ancestor",
        &head(&a),
        "main",
    ]);
}

// Mutation that fails it: git's word on unrelated histories left as all that is said.
#[test]
fn a_clone_cut_short_of_what_the_two_share_is_told_how_to_bring_it() {
    let remote = Remote::seeded();
    let seed = remote.dir.path().join("seeding");
    git_in(&seed, &["switch", "-q", "-c", "old"]);
    write(&seed, "old", "old\n");
    committed(&seed, "old", "feat: old");
    git_in(&seed, &["push", "-q", "origin", "old"]);
    git_in(&seed, &["switch", "-q", "main"]);
    write(&seed, "late", "late\n");
    committed(&seed, "late", "feat: late");
    git_in(&seed, &["push", "-q", "origin", "main"]);
    let url = format!("file://{}", remote.git_dir().display());
    git_in(remote.dir.path(), &[
        "clone", "-q", "--depth", "1", &url, "short",
    ]);
    let a = remote.dir.path().join("short");
    for (key, value) in [("user.email", "t@t"), ("user.name", "t"), ("commit.gpgsign", "false")] {
        git_in(&a, &["config", key, value]);
    }
    git_in(&a, &["switch", "-q", "-c", "old"]);
    write(&a, "mine", "mine\n");
    let err = failed(save(&a, &["-m", "feat: mine", "mine"]));
    assert!(err.contains("`git fetch --unshallow`"), "{err}");
}

#[test]
fn outside_a_repository_a_save_could_not_run() {
    let dir = tempfile::tempdir().unwrap();
    let (code, out, err) = save(dir.path(), &[]);
    assert_eq!((code, out.as_str()), (Some(2), ""), "{err}");
    assert!(err.contains("is in no git work tree"), "{err}");
}
