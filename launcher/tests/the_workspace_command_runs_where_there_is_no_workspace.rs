//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma workspace`, against real repositories in temporary directories.
//!
//! Every property here is a property of git's own behaviour or of a directory
//! on disk, so a mock would prove nothing: the checks the spawn scripts' suite
//! made by hand are made here against the same things. A content repository
//! and a member are created locally and cloned by path, which is what a url
//! is to git, so nothing reaches the network.
//!
//! A test about this repository rather than about the package, so it is not
//! in `include`.

use std::path::{Path, PathBuf};
use std::process::Command;

use homma::settings::{CONTENT_REPO, Prefs};
use homma::workspace::{Ask, answer, spawn, status};

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?} in {}: {}",
        dir.display(),
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A repository with one commit on `dev`, at `dir`.
fn repo(dir: &Path) {
    std::fs::create_dir_all(dir).unwrap();
    git(dir, &["init", "-q", "-b", "dev"]);
    git(dir, &["config", "user.email", "t@example.com"]);
    git(dir, &["config", "user.name", "t"]);
    git(dir, &["config", "commit.gpgsign", "false"]);
    std::fs::write(dir.join("README.md"), "first\n").unwrap();
    git(dir, &["add", "README.md"]);
    git(dir, &["commit", "-qm", "first"]);
}

/// The same, on `main` only, for the trunk rule's other arm.
fn repo_on_main(dir: &Path) {
    std::fs::create_dir_all(dir).unwrap();
    git(dir, &["init", "-q", "-b", "main"]);
    git(dir, &["config", "user.email", "t@example.com"]);
    git(dir, &["config", "user.name", "t"]);
    git(dir, &["config", "commit.gpgsign", "false"]);
    std::fs::write(dir.join("README.md"), "first\n").unwrap();
    git(dir, &["add", "README.md"]);
    git(dir, &["commit", "-qm", "first"]);
}

struct Fixture {
    _tmp:    tempfile::TempDir,
    home:    PathBuf,
    content: PathBuf,
    member:  PathBuf,
    prefs:   Prefs,
}

fn fixture() -> Fixture {
    let tmp = tempfile::tempdir().unwrap();
    let base = tmp.path().canonicalize().unwrap();
    let home = base.join("home");
    std::fs::create_dir_all(&home).unwrap();
    let content = base.join("remotes").join("ws.git");
    let member = base.join("remotes").join("notch.git");
    repo(&content);
    repo_on_main(&member);
    let prefs = Prefs {
        disallowed_roots: vec!["~".into()],
        workspaces_root:  home.join("work"),
        content_repo:     content.to_string_lossy().into_owned(),
        repos:            vec![member.to_string_lossy().into_owned()],
    };
    Fixture {
        _tmp: tmp,
        home,
        content,
        member,
        prefs,
    }
}

fn run(f: &Fixture, cwd: &Path, root: Option<&Path>, ask: Ask) -> Result<String, String> {
    let mut out = Vec::new();
    answer(&f.prefs, Some(&f.home), cwd, root, ask, &mut out)?;
    Ok(String::from_utf8(out).unwrap())
}

#[test]
fn the_home_directory_is_refused_by_default_and_a_subtree_only_when_asked() {
    let f = fixture();
    let home = &f.home;
    let refused = |p: &Prefs, d: &Path| p.refusal_for(d, Some(home)).unwrap().is_some();
    // the default: the home itself, spelled any way, and nothing under it
    assert!(refused(&f.prefs, home));
    assert!(refused(&f.prefs, &home.join(".")));
    assert!(refused(&f.prefs, &home.join("x").join("..")));
    assert!(!refused(&f.prefs, &home.join("work").join("alpha")));
    assert!(!refused(&f.prefs, &home.join("work")));
    // a link to the home is the home
    let link = home.parent().unwrap().join("h-link");
    std::os::unix::fs::symlink(home, &link).unwrap();
    assert!(refused(&f.prefs, &link));
    // the subtree form denies everything under it and the directory itself
    let subtree = Prefs {
        disallowed_roots: vec!["~/work/*".into()],
        ..f.prefs.clone()
    };
    assert!(refused(&subtree, &home.join("work").join("alpha")));
    assert!(refused(&subtree, &home.join("work").join("a").join("b")));
    assert!(refused(&subtree, &home.join("work")));
    assert!(!refused(&subtree, &home.join("other")));
    assert!(
        !refused(&subtree, home),
        "the subtree form is not the plain form"
    );
    // and the refusal names the key, so the reader knows where to look
    let why = f.prefs.refusal_for(home, Some(home)).unwrap().unwrap();
    assert!(why.contains("disallowed_roots"), "{why}");
    // a plain absolute entry, and an empty list denying nothing
    let abs = Prefs {
        disallowed_roots: vec![home.join("work").to_string_lossy().into_owned()],
        ..f.prefs.clone()
    };
    assert!(refused(&abs, &home.join("work")));
    assert!(!refused(&abs, home));
    let none = Prefs {
        disallowed_roots: vec![],
        ..f.prefs.clone()
    };
    assert!(!refused(&none, home));
}

#[test]
fn spawn_by_slug_clones_the_content_repository_and_the_members_on_their_trunks() {
    let f = fixture();
    let said = run(&f, &f.home, None, Ask::Spawn {
        slug:   "alpha".into(),
        repos:  vec![],
        branch: Some("feat/x".into()),
    })
    .unwrap();
    let ws = f.home.join("work").join("alpha");
    assert!(ws.join(".git").is_dir(), "{said}");
    assert!(ws.join("notch").join(".git").is_dir(), "{said}");
    // the content repository has a `dev`, the member has only `main`, and
    // each was cloned on its own
    let members = status::survey(&ws).unwrap();
    let names: Vec<_> = members.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, vec![".", "notch"]);
    assert_eq!(members[0].branch, "dev");
    // `--branch` switched the member, not the workspace's own clone
    assert_eq!(members[1].branch, "feat/x");
    assert!(members.iter().all(|m| !m.holds_work()), "{members:?}");
    assert!(said.contains("work here:"), "{said}");
    assert!(said.contains("notch  main -> feat/x"), "{said}");

    // the same slug again is refused rather than cloned over
    let err = run(&f, &f.home, None, Ask::Spawn {
        slug:   "alpha".into(),
        repos:  vec![],
        branch: None,
    })
    .expect_err("cloned over a workspace");
    assert!(err.contains("already exists"), "{err}");

    // list sees it
    let listed = run(&f, &f.home, None, Ask::List).unwrap();
    assert_eq!(listed, "alpha\n");

    // an extra repository on the command line, by url, lands beside
    let second = f.home.join("remotes2").join("acre.git");
    repo(&second);
    let said = run(&f, &f.home, None, Ask::Spawn {
        slug:   "beta".into(),
        repos:  vec![second.to_string_lossy().into_owned()],
        branch: None,
    })
    .unwrap();
    let beta = f.home.join("work").join("beta");
    assert!(beta.join("acre").join(".git").is_dir(), "{said}");
    assert!(beta.join("notch").join(".git").is_dir(), "{said}");
    assert_eq!(run(&f, &f.home, None, Ask::List).unwrap(), "alpha\nbeta\n");
}

#[test]
fn spawn_refuses_before_touching_the_disk_when_it_cannot_go_ahead() {
    let f = fixture();
    // no content repository named: the key and the command that sets it
    let empty = Prefs {
        content_repo: String::new(),
        ..f.prefs.clone()
    };
    let mut out = Vec::new();
    let err = answer(
        &empty,
        Some(&f.home),
        &f.home,
        None,
        Ask::Spawn {
            slug:   "alpha".into(),
            repos:  vec![],
            branch: None,
        },
        &mut out,
    )
    .expect_err("spawned from nowhere");
    assert!(
        err.contains(CONTENT_REPO) && err.contains("homma config set"),
        "{err}"
    );
    assert!(
        !f.home.join("work").exists(),
        "the workspaces root was made for nothing"
    );

    // a destination under a disallowed root
    let denied = Prefs {
        disallowed_roots: vec!["~/work/*".into()],
        ..f.prefs.clone()
    };
    let err = answer(
        &denied,
        Some(&f.home),
        &f.home,
        None,
        Ask::Spawn {
            slug:   "alpha".into(),
            repos:  vec![],
            branch: None,
        },
        &mut out,
    )
    .expect_err("spawned under a disallowed root");
    assert!(err.contains("disallowed_roots"), "{err}");
    assert!(!f.home.join("work").exists());
}

#[test]
fn spawn_in_place_takes_an_empty_directory_outside_any_repository() {
    let f = fixture();
    let cwd = f.home.join("here");
    std::fs::create_dir_all(&cwd).unwrap();
    let said = run(&f, &cwd, None, Ask::Bare).unwrap();
    assert!(cwd.join(".git").is_dir(), "{said}");
    assert!(cwd.join("notch").join(".git").is_dir(), "{said}");
    assert!(
        said.starts_with(&format!("spawning {}\n", cwd.display())),
        "{said}"
    );

    // not empty: refused, and what was there is untouched
    let full = f.home.join("full");
    std::fs::create_dir_all(&full).unwrap();
    std::fs::write(full.join("note"), "mine").unwrap();
    let err = run(&f, &full, None, Ask::Bare).expect_err("spawned over a file");
    assert!(err.contains("not empty"), "{err}");
    assert_eq!(std::fs::read_to_string(full.join("note")).unwrap(), "mine");

    // inside a repository: refused, naming it, even when the directory is empty
    let inside = f.content.join("sub");
    std::fs::create_dir_all(&inside).unwrap();
    let err = run(&f, &inside, None, Ask::Bare).expect_err("spawned inside a repository");
    assert!(err.contains("inside the repository at"), "{err}");
    assert!(!inside.join(".git").exists());

    // the home itself: the default refusal, in place
    let err = run(&f, &f.home, None, Ask::Bare).expect_err("spawned into the home");
    assert!(err.contains("disallowed_roots"), "{err}");
    assert_eq!(spawn::repository_above(&f.home), None);
}

#[test]
fn status_reports_and_reap_refuses_on_exactly_what_would_be_lost() {
    let f = fixture();
    run(&f, &f.home, None, Ask::Spawn {
        slug:   "alpha".into(),
        repos:  vec![],
        branch: None,
    })
    .unwrap();
    let ws = f.home.join("work").join("alpha");

    // bare, inside: the status, with the root found by the caller
    let said = run(&f, &ws.join("notch"), Some(&ws), Ask::Bare).unwrap();
    assert!(
        said.starts_with(&format!("workspace {}\n", ws.display())),
        "{said}"
    );
    assert!(said.contains("  .  dev  "), "{said}");
    assert!(said.contains("  notch  main  "), "{said}");
    assert!(said.contains("clean"), "{said}");

    // bare reap from inside refuses whatever the state, since the shell would
    // be left standing in nothing, and it names the form to use instead
    let err = run(&f, &ws.join("notch"), Some(&ws), Ask::Reap {
        slug:  None,
        force: true,
    })
    .expect_err("removed the directory the shell stands in");
    assert!(
        err.contains("cwd is inside") && err.contains("reap <slug>"),
        "{err}"
    );
    assert!(ws.exists());

    // a dirty member refuses the reap, named from outside
    std::fs::write(ws.join("notch").join("draft"), "half").unwrap();
    let err = run(&f, &f.home, Some(&ws), Ask::Reap {
        slug:  None,
        force: false,
    })
    .expect_err("reaped over a dirty tree");
    assert!(
        err.contains("notch: uncommitted or untracked changes"),
        "{err}"
    );
    assert!(ws.exists());
    let said = run(&f, &ws, Some(&ws), Ask::Bare).unwrap();
    assert!(said.contains("notch  main"), "{said}");
    assert!(said.contains("dirty"), "{said}");

    // committed, it is a commit on no remote, which refuses too and is listed
    git(&ws.join("notch"), &["add", "draft"]);
    git(&ws.join("notch"), &[
        "-c",
        "user.email=t@example.com",
        "-c",
        "user.name=t",
        "-c",
        "commit.gpgsign=false",
        "commit",
        "-qm",
        "the draft",
    ]);
    let err = run(&f, &f.home, None, Ask::Reap {
        slug:  Some("alpha".into()),
        force: false,
    })
    .expect_err("reaped over an unpushed commit");
    assert!(err.contains("notch: 1 commit(s) on no remote"), "{err}");
    assert!(err.contains("the draft"), "{err}");
    assert!(ws.exists());

    // pushed, nothing is held and the reap goes through
    git(&ws.join("notch"), &[
        "push",
        "-q",
        "origin",
        "HEAD:refs/heads/draft",
    ]);
    let said = run(&f, &f.home, None, Ask::Reap {
        slug:  Some("alpha".into()),
        force: false,
    })
    .unwrap();
    assert!(said.contains("removed"), "{said}");
    assert!(!ws.exists());
    // and the member's remote is where the commit went, which is the point
    let branches = Command::new("git")
        .args(["branch", "--list", "draft"])
        .current_dir(&f.member)
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&branches.stdout).contains("draft"));

    // --force removes a held workspace, having said what it discards
    run(&f, &f.home, None, Ask::Spawn {
        slug:   "gamma".into(),
        repos:  vec![],
        branch: None,
    })
    .unwrap();
    let gamma = f.home.join("work").join("gamma");
    std::fs::write(gamma.join("stray"), "x").unwrap();
    let said = run(&f, &f.home, None, Ask::Reap {
        slug:  Some("gamma".into()),
        force: true,
    })
    .unwrap();
    assert!(
        said.contains("--force given") && said.contains(".: uncommitted"),
        "{said}"
    );
    assert!(!gamma.exists());

    // a slug that is not there
    let err = run(&f, &f.home, None, Ask::Reap {
        slug:  Some("nope".into()),
        force: false,
    })
    .expect_err("reaped nothing");
    assert!(err.contains("no workspace at"), "{err}");
    // and reaping the current one from outside any needs a slug
    let err = run(&f, &f.home, None, Ask::Reap {
        slug:  None,
        force: false,
    })
    .expect_err("reaped the void");
    assert!(err.contains("needs a slug"), "{err}");
}

#[test]
fn the_binary_answers_workspace_and_config_with_no_manifest_above_the_cwd() {
    // Through the installed shape: the launcher's dispatch, the settings read
    // off the environment, and no engine, no root and no network.
    let f = fixture();
    let cfg_dir = f.home.join("cfg");
    std::fs::create_dir_all(&cfg_dir).unwrap();
    let homma = |cwd: &Path, args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_homma"))
            .args(args)
            .current_dir(cwd)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap())
            .env("HOME", &f.home)
            .env("HOMMA_CONFIG", &cfg_dir)
            .env("HOMMA_NO_SELF_UPDATE", "1")
            .env("HOMMA_CFG_SPAWN_CONTENT_REPO", &f.prefs.content_repo)
            .env("HOMMA_CFG_WORKSPACES_ROOT", f.home.join("work"))
            .output()
            .unwrap()
    };
    let out = homma(&f.home, &["workspace", "list"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("no workspaces"));

    let out = homma(&f.home, &["workspace", "spawn", "alpha"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(f.home.join("work").join("alpha").join(".git").is_dir());

    // a flag after the name is the launcher's and reaches the setting
    let out = homma(&f.home, &[
        "workspace",
        "list",
        "--cfg",
        "workspaces_root=/nowhere/at/all",
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("/nowhere/at/all"));

    // the schema names the five keys, user scope, with the defaults
    let out = homma(&f.home, &["config", "schema"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let schema = String::from_utf8_lossy(&out.stdout);
    for key in [
        "disallowed_roots",
        "workspaces_root",
        "spawn.content_repo",
        "spawn.repos",
        "outside_workspace",
    ] {
        assert!(schema.contains(&format!("{key}\t")), "{schema}");
    }
    assert!(schema.contains("[\"~\"]"), "{schema}");
    assert_eq!(schema.matches("\tuser\t").count(), 5, "{schema}");

    // a refusal is under the tool's name on stderr and nonzero
    let out = homma(&f.home, &["workspace", "reap", "nope"]);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.starts_with("homma: no workspace at"), "{err}");

    // and the home itself is refused in place, through the default
    let out = homma(&f.home, &["workspace"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("disallowed_roots"));

    // a relative workspaces root is refused when the settings are read,
    // before any verb, since the destination would land wherever the shell
    // stood and the denied-root check would resolve against that
    let out = homma(&f.home, &[
        "workspace",
        "list",
        "--cfg",
        "workspaces_root=ws",
    ]);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("workspaces_root") && err.contains("relative"),
        "{err}"
    );
    assert!(!f.home.join("ws").exists());
}

#[test]
fn reap_refuses_a_workspace_holding_a_worktree_whatever_force_says() {
    let f = fixture();
    run(&f, &f.home, None, Ask::Spawn {
        slug:   "alpha".into(),
        repos:  vec![],
        branch: None,
    })
    .unwrap();
    let ws = f.home.join("work").join("alpha");
    // a seat under `.worktrees/`, which is where the workspace rules put
    // them, and which the survey cannot see since its `.git` is a file
    std::fs::create_dir_all(ws.join(".worktrees")).unwrap();
    git(&ws.join("notch"), &[
        "worktree",
        "add",
        "-q",
        "../.worktrees/seat",
        "-b",
        "seat",
    ]);
    assert!(ws.join(".worktrees").join("seat").join(".git").is_file());
    for force in [false, true] {
        let err = run(&f, &f.home, None, Ask::Reap {
            slug: Some("alpha".into()),
            force,
        })
        .expect_err("removed a workspace holding a seat");
        assert!(
            err.contains("worktrees") && err.contains(".worktrees/seat"),
            "{err}"
        );
        assert!(ws.exists());
    }
    // and one placed one level down rather than under `.worktrees/`
    git(&ws.join("notch"), &[
        "worktree",
        "remove",
        "../.worktrees/seat",
    ]);
    git(&ws.join("notch"), &[
        "worktree", "add", "-q", "../seat2", "-b", "seat2",
    ]);
    let err = run(&f, &f.home, None, Ask::Reap {
        slug:  Some("alpha".into()),
        force: true,
    })
    .expect_err("removed a workspace holding a seat one level down");
    assert!(err.contains("seat2"), "{err}");
    assert!(ws.exists());
    // the control: with the seat gone the reap goes through
    git(&ws.join("notch"), &["worktree", "remove", "../seat2"]);
    std::fs::remove_dir_all(ws.join(".worktrees")).unwrap();
    run(&f, &f.home, None, Ask::Reap {
        slug:  Some("alpha".into()),
        force: false,
    })
    .unwrap();
    assert!(!ws.exists());
}

#[test]
fn reap_is_held_to_the_same_bar_as_spawn_and_takes_only_a_workspace() {
    let f = fixture();
    // a directory with no clone at its root is not a workspace, whatever
    // the slug says, and is not removed even under --force
    let plain = f.home.join("work").join("plain");
    std::fs::create_dir_all(&plain).unwrap();
    std::fs::write(plain.join("keep"), "x").unwrap();
    let err = run(&f, &f.home, None, Ask::Reap {
        slug:  Some("plain".into()),
        force: true,
    })
    .expect_err("removed a directory that is not a workspace");
    assert!(err.contains("not a workspace"), "{err}");
    assert!(plain.join("keep").exists());

    // a workspace under a denied root is refused by the same check spawn
    // makes, force or not, and the reason names the key
    run(&f, &f.home, None, Ask::Spawn {
        slug:   "alpha".into(),
        repos:  vec![],
        branch: None,
    })
    .unwrap();
    let denied = Prefs {
        disallowed_roots: vec!["~/work/*".into()],
        ..f.prefs.clone()
    };
    let mut out = Vec::new();
    let err = answer(
        &denied,
        Some(&f.home),
        &f.home,
        None,
        Ask::Reap {
            slug:  Some("alpha".into()),
            force: true,
        },
        &mut out,
    )
    .expect_err("removed a workspace under a denied root");
    assert!(err.contains("disallowed_roots"), "{err}");
    assert!(f.home.join("work").join("alpha").exists());
}

#[test]
fn the_denied_root_is_named_ahead_of_the_missing_content_repository() {
    // a fresh install run in the home directory hears about the home
    // directory, which is the refusal that protects something
    let f = fixture();
    let fresh = Prefs {
        content_repo: String::new(),
        ..f.prefs.clone()
    };
    let mut out = Vec::new();
    let err = answer(&fresh, Some(&f.home), &f.home, None, Ask::Bare, &mut out)
        .expect_err("spawned into the home");
    assert!(err.contains("disallowed_roots"), "{err}");
    assert!(!err.contains(CONTENT_REPO), "{err}");
    // and elsewhere the missing key is what is said
    let ok = f.home.join("elsewhere");
    std::fs::create_dir_all(&ok).unwrap();
    let err = answer(&fresh, Some(&f.home), &ok, None, Ask::Bare, &mut out)
        .expect_err("spawned from nowhere");
    assert!(err.contains(CONTENT_REPO), "{err}");
}

#[test]
fn a_spawn_that_fails_partway_leaves_nothing_behind() {
    let f = fixture();
    // a member that cannot be cloned, after the content repository landed
    let err = run(&f, &f.home, None, Ask::Spawn {
        slug:   "alpha".into(),
        repos:  vec![
            f.home
                .join("no-such-repo.git")
                .to_string_lossy()
                .into_owned(),
        ],
        branch: None,
    })
    .expect_err("spawned with a member that does not exist");
    assert!(err.contains("nothing is left at"), "{err}");
    assert!(!f.home.join("work").join("alpha").exists(), "{err}");
    // and the slug is free again
    run(&f, &f.home, None, Ask::Spawn {
        slug:   "alpha".into(),
        repos:  vec![],
        branch: None,
    })
    .unwrap();

    // in place, the directory was the caller's and is emptied rather than
    // removed
    let here = f.home.join("here");
    std::fs::create_dir_all(&here).unwrap();
    let broken = Prefs {
        repos: vec![
            f.home
                .join("no-such-repo.git")
                .to_string_lossy()
                .into_owned(),
        ],
        ..f.prefs.clone()
    };
    let mut out = Vec::new();
    let err = answer(&broken, Some(&f.home), &here, None, Ask::Bare, &mut out)
        .expect_err("spawned in place with a member that does not exist");
    assert!(err.contains("nothing is left at"), "{err}");
    assert!(here.is_dir());
    assert_eq!(std::fs::read_dir(&here).unwrap().count(), 0);
}

#[test]
fn one_signed_commit_on_no_remote_is_one_commit() {
    // Mutation: the log started as the person's settings have it, whose words on the signature are
    // then counted and listed as commits.
    let dir = tempfile::tempdir().unwrap();
    git(dir.path(), &["init", "-q", "-b", "dev"]);
    let id = homma_core::testing::signed_commit(dir.path(), "signed");
    let listed = homma::workspace::git::unpushed(dir.path()).unwrap();
    assert_eq!(listed.len(), 1, "{listed:?}");
    assert!(
        id.starts_with(listed[0].split(' ').next().unwrap()),
        "{listed:?}"
    );
}
