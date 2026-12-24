//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use std::path::PathBuf;

use super::*;

/// A bare remote with one commit on `main`, and two clones of it, as two
/// sessions in two containers would have.
struct Two {
    _tmp: tempfile::TempDir,
    a:    PathBuf,
    b:    PathBuf,
}

fn git(cwd: &Path, args: &[&str]) -> String {
    let out = crate::testing::git_at(cwd, args).unwrap();
    assert!(out.ok(), "git {}: {}", args.join(" "), out.log());
    out.stdout.trim().to_string()
}

fn clone(root: &Path, name: &str) -> PathBuf {
    git(root, &["clone", "--quiet", "remote.git", name]);
    let dir = root.join(name);
    git(&dir, &["config", "user.email", "t@t"]);
    git(&dir, &["config", "user.name", "t"]);
    git(&dir, &["config", "commit.gpgsign", "false"]);
    git(&dir, &["config", "core.hooksPath", "/dev/null"]);
    dir
}

fn two() -> Two {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    git(root, &[
        "init",
        "--quiet",
        "--bare",
        "-b",
        "main",
        "remote.git",
    ]);
    let seed = clone(root, "seed");
    std::fs::write(seed.join("README"), "seed\n").unwrap();
    git(&seed, &["add", "README"]);
    git(&seed, &["commit", "--quiet", "-m", "seed"]);
    git(&seed, &["push", "--quiet", "origin", "main"]);
    let a = clone(root, "a");
    let b = clone(root, "b");
    Two {
        _tmp: tmp,
        a,
        b,
    }
}

const PATH: &str = ".shared/state/leases/inge.toml";

#[test]
fn a_write_lands_on_the_remote_without_touching_the_working_tree() {
    let t = two();
    let tip = git::fetch_branch(&t.a, "origin", "main").unwrap();
    let Swapped::Landed(sha) = swap_file(
        &t.a,
        "origin",
        "main",
        &tip,
        PATH,
        Some("session = \"s1\"\n"),
        "lease: take inge",
    )
    .unwrap() else {
        panic!("a write on the read tip lands");
    };
    assert!(
        !t.a.join(PATH).exists(),
        "the working tree is never written"
    );
    assert_eq!(git(&t.a, &["status", "--porcelain"]), "");
    let fetched = git::fetch_branch(&t.b, "origin", "main").unwrap();
    assert_eq!(fetched, sha);
    assert_eq!(
        git::show(&t.b, "origin/main", PATH).unwrap().as_deref(),
        Some("session = \"s1\"\n")
    );
    assert_eq!(
        git::show(&t.b, "origin/main", "README").unwrap().as_deref(),
        Some("seed\n")
    );
    assert_eq!(
        git::sha(&t.a, "origin/main").unwrap(),
        sha,
        "the tracking ref follows the landing"
    );
}

#[test]
fn a_second_write_built_on_the_same_read_is_refused_as_moved() {
    let t = two();
    let tip_a = git::fetch_branch(&t.a, "origin", "main").unwrap();
    let tip_b = git::fetch_branch(&t.b, "origin", "main").unwrap();
    assert!(matches!(
        swap_file(
            &t.a,
            "origin",
            "main",
            &tip_a,
            PATH,
            Some("session = \"s1\"\n"),
            "a"
        )
        .unwrap(),
        Swapped::Landed(_)
    ));
    assert_eq!(
        swap_file(
            &t.b,
            "origin",
            "main",
            &tip_b,
            PATH,
            Some("session = \"s2\"\n"),
            "b"
        )
        .unwrap(),
        Swapped::Moved
    );
    let after = git::fetch_branch(&t.b, "origin", "main").unwrap();
    assert_eq!(
        git::show(&t.b, &after, PATH).unwrap().as_deref(),
        Some("session = \"s1\"\n")
    );
}

#[test]
fn a_removal_takes_the_file_away_and_keeps_its_history() {
    let t = two();
    let tip = git::fetch_branch(&t.a, "origin", "main").unwrap();
    let Swapped::Landed(first) =
        swap_file(&t.a, "origin", "main", &tip, PATH, Some("x\n"), "take").unwrap()
    else {
        panic!("lands");
    };
    let Swapped::Landed(second) =
        swap_file(&t.a, "origin", "main", &first, PATH, None, "release").unwrap()
    else {
        panic!("lands");
    };
    assert_eq!(git::show(&t.a, &second, PATH).unwrap(), None);
    assert_eq!(
        git::show(&t.a, &second, "README").unwrap().as_deref(),
        Some("seed\n")
    );
    let log = git(&t.a, &["log", "--format=%s", &second, "--", PATH]);
    assert_eq!(log, "release\ntake");
}

#[test]
fn no_scratch_index_is_left_behind() {
    let t = two();
    let tip = git::fetch_branch(&t.a, "origin", "main").unwrap();
    swap_file(&t.a, "origin", "main", &tip, PATH, Some("x\n"), "take").unwrap();
    let left: Vec<_> = std::fs::read_dir(t.a.join(".git"))
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with("homma-swap-index")
        })
        .collect();
    assert!(left.is_empty());
}

#[test]
fn a_push_the_remote_refuses_is_no_lost_race_whatever_its_words_hold() {
    // Mutation: the words of the push read for a race, which an address, a branch or what a server
    // says may hold, has the caller read again and try again over a branch that never moved.
    let t = two();
    let tip = git::fetch_branch(&t.a, "origin", "main").unwrap();
    let old = t._tmp.path().join("remote.git");
    let new = t._tmp.path().join("non-fast-forward.git");
    std::fs::rename(old, &new).unwrap();
    git(&t.a, &[
        "remote",
        "set-url",
        "origin",
        new.to_str().unwrap(),
    ]);
    git(&new, &["config", "receive.maxInputSize", "1"]);
    let said = swap_file(&t.a, "origin", "main", &tip, PATH, Some("x\n"), "a")
        .unwrap_err()
        .to_string();
    assert!(said.contains("remote rejected"), "{said}");
    assert_eq!(git::fetch_branch(&t.a, "origin", "main").unwrap(), tip);
}

#[test]
fn a_write_that_landed_is_landed_though_its_push_says_it_failed() {
    // Mutation: the exit of the push alone believed, which is an error over a lease that is held.
    let t = two();
    let tip = git::fetch_branch(&t.a, "origin", "main").unwrap();
    received_by(&t, "git-receive-pack \"$1\"\nexit 1\n");
    let done = swap_file(&t.a, "origin", "main", &tip, PATH, Some("x\n"), "a").unwrap();
    let now = git::fetch_branch(&t.b, "origin", "main").unwrap();
    assert_ne!(now, tip);
    assert_eq!(done, Swapped::Landed(now));
}

/// A line of such a script that puts a commit of somebody else's on `main`.
const BUILT_ON: &str = "git -C \"$1\" update-ref refs/heads/main \"$(git -C \"$1\" -c user.name=o -c user.email=o@o commit-tree -p main -m other main^{tree})\"\n";

/// A push from `a` met by `script`, handed the remote's directory, in the place of git's own.
fn received_by(t: &Two, script: &str) {
    let at = t._tmp.path().join("receive");
    std::fs::write(&at, script).unwrap();
    let receive = format!("sh {}", at.display());
    git(&t.a, &["config", "remote.origin.receivepack", &receive]);
}

#[test]
fn a_remote_that_does_not_answer_leaves_the_pushs_own_error() {
    // Mutation: silence read as a branch that moved has the caller try again against nothing.
    let t = two();
    let tip = git::fetch_branch(&t.a, "origin", "main").unwrap();
    received_by(&t, "mv \"$1\" \"$1.gone\"\nexit 1\n");
    let said = swap_file(&t.a, "origin", "main", &tip, PATH, Some("x\n"), "a")
        .unwrap_err()
        .to_string();
    assert!(said.contains("git push"), "{said}");
}

#[test]
fn a_branch_that_is_gone_has_moved() {
    // Mutation: a branch the remote has not got read as one still at the tip.
    let t = two();
    let tip = git::fetch_branch(&t.a, "origin", "main").unwrap();
    received_by(&t, "git -C \"$1\" update-ref -d refs/heads/main\nexit 1\n");
    let done = swap_file(&t.a, "origin", "main", &tip, PATH, Some("x\n"), "a").unwrap();
    assert_eq!(done, Swapped::Moved);
}

#[test]
fn a_write_that_was_built_on_has_moved() {
    // Mutation: a branch past the write read as one still at the tip, which is an error over a
    // write that landed.
    let t = two();
    let tip = git::fetch_branch(&t.a, "origin", "main").unwrap();
    received_by(&t, &format!("git-receive-pack \"$1\"\n{BUILT_ON}exit 1\n"));
    let done = swap_file(&t.a, "origin", "main", &tip, PATH, Some("x\n"), "a").unwrap();
    assert_eq!(done, Swapped::Moved);
    let now = git::fetch_branch(&t.b, "origin", "main").unwrap();
    assert_eq!(
        git::show(&t.b, &now, PATH).unwrap().as_deref(),
        Some("x\n"),
        "the write is there, under another commit"
    );
}

#[test]
fn a_remote_pushed_to_at_two_addresses_is_refused_with_nothing_pushed() {
    // Mutation: the first address taken for both, whose answer says nothing of the other.
    let t = two();
    let tip = git::fetch_branch(&t.a, "origin", "main").unwrap();
    let root = t._tmp.path();
    git(root, &[
        "clone",
        "--quiet",
        "--bare",
        "remote.git",
        "other.git",
    ]);
    for to in ["remote.git", "other.git"] {
        let to = root.join(to);
        git(&t.a, &[
            "remote",
            "set-url",
            "--add",
            "--push",
            "origin",
            to.to_str().unwrap(),
        ]);
    }
    let said = swap_file(&t.a, "origin", "main", &tip, PATH, Some("x\n"), "a")
        .unwrap_err()
        .to_string();
    assert!(said.contains("`origin` has 2 push addresses"), "{said}");
    for to in ["remote.git", "other.git"] {
        assert_eq!(git(&root.join(to), &["rev-parse", "main"]), tip, "{to}");
    }
}

#[test]
fn a_mirror_is_refused_in_words_of_its_own_with_nothing_pushed() {
    // Mutation: a mirror left to git, whose words name flags nobody gave.
    let t = two();
    let tip = git::fetch_branch(&t.a, "origin", "main").unwrap();
    git(&t.a, &["config", "remote.origin.mirror", "true"]);
    let said = swap_file(&t.a, "origin", "main", &tip, PATH, Some("x\n"), "a")
        .unwrap_err()
        .to_string();
    assert!(said.contains("`origin` is set as a mirror"), "{said}");
    let there = t._tmp.path().join("remote.git");
    assert_eq!(git(&there, &["rev-parse", "main"]), tip);
}

#[test]
fn a_write_lands_and_is_there_whatever_the_settings_do_with_submodules() {
    // Mutation: the push left to the settings; under `only` git pushes the submodules and not the
    // branch, and ends well, and the write is said to have landed where nothing did.
    for (key, value) in [
        ("push.recurseSubmodules", "only"),
        ("push.recurseSubmodules", "on-demand"),
        ("push.recurseSubmodules", "check"),
        ("submodule.recurse", "true"),
    ] {
        let t = two();
        let there = t._tmp.path().join("remote.git");
        // a submodule of the trunk whose commit no remote of its own is known to have
        let sub = t.a.join("sub");
        std::fs::create_dir(&sub).unwrap();
        for args in [
            &["init", "--quiet", "-b", "main"][..],
            &["config", "user.email", "t@t"],
            &["config", "user.name", "t"],
            &["config", "commit.gpgsign", "false"],
            &["remote", "add", "origin", there.to_str().unwrap()],
            &["commit", "--quiet", "--allow-empty", "-m", "unsaid"],
        ] {
            git(&sub, args);
        }
        let modules = "[submodule \"sub\"]\n\tpath = sub\n\turl = ../sub\n";
        std::fs::write(t.a.join(".gitmodules"), modules).unwrap();
        git(&t.a, &["add", "sub", ".gitmodules"]);
        git(&t.a, &["commit", "--quiet", "-m", "name it"]);
        git(&t.a, &["push", "--quiet", "origin", "main"]);
        git(&t.a, &["config", key, value]);
        let tip = git::fetch_branch(&t.a, "origin", "main").unwrap();
        let swapped = swap_file(&t.a, "origin", "main", &tip, PATH, Some("x\n"), "a").unwrap();
        let at = git(&there, &["rev-parse", "main"]);
        assert_eq!(swapped, Swapped::Landed(at.clone()), "{key} {value}");
        assert_ne!(at, tip, "{key} {value}");
    }
}

#[test]
fn where_a_push_goes_is_where_the_branch_is_asked_for() {
    // Mutation: the address fetches come from asked, where the branch is somewhere else, so a
    // refused push reads as a race.
    let t = two();
    let tip = git::fetch_branch(&t.a, "origin", "main").unwrap();
    let root = t._tmp.path();
    git(root, &[
        "clone",
        "--quiet",
        "--bare",
        "remote.git",
        "other.git",
    ]);
    let other = root.join("other.git");
    git(&other, &["config", "receive.maxInputSize", "1"]);
    git(&t.a, &[
        "remote",
        "set-url",
        "--push",
        "origin",
        other.to_str().unwrap(),
    ]);
    let Swapped::Landed(_) =
        swap_file(&t.b, "origin", "main", &tip, PATH, Some("b\n"), "b").unwrap()
    else {
        panic!("the other clone's write lands where fetches come from");
    };
    swap_file(&t.a, "origin", "main", &tip, PATH, Some("x\n"), "a").unwrap_err();
}
