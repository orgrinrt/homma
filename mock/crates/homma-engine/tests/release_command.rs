//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What the binary hands the command a repository runs before its bump is committed, and what its
//! verb for the badges asks of the remote.

mod support;

use std::path::Path;

use homma_api::{GateRun, Step, StepOutcome, Verdict};
use homma_core::testing::{git_at, starts_git_itself};
use support::{bin, committed_crate, git_in, minimal_config_toml};

/// The variables the workspace's manifest names a token in, a forge's and a registry's.
const NAMED: [&str; 2] = ["FORGE_TOKEN_OF_OURS", "REGISTRY_TOKEN_OF_OURS"];

/// A workspace whose member `x` is a crate at 0.1.0 that no registry holds, released once, with one
/// commit since on `dev` that a gate run is recorded green for, and `declared` in its
/// `release.toml`. Its `origin` is one of the forge the manifest names, and git reaches it on this
/// disk, at `origin.git`.
fn released_once(declared: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let manifest = minimal_config_toml();
    std::fs::write(
        dir.path().join("homma.toml"),
        format!(
            "{manifest}token_env = \"{}\"\n\n[registries.crates-io]\ntoken_env = \"{}\"\n",
            NAMED[0], NAMED[1]
        ),
    )
    .unwrap();
    committed_crate(dir.path(), "x");
    let repo = dir.path().join("x");
    let bare = dir.path().join("origin.git");
    git_in(dir.path(), &[
        "init",
        "-q",
        "--bare",
        bare.to_str().unwrap(),
    ]);
    let on_disk = format!("url.{}.insteadOf", bare.display());
    git_in(&repo, &[
        "config",
        &on_disk,
        "https://github.com/woodland/x.git",
    ]);
    // nothing of it is on a registry, so none is asked
    std::fs::write(
        repo.join("Cargo.toml"),
        "[package]\nname = \"x\"\nversion = \"0.1.0\"\npublish = false\n",
    )
    .unwrap();
    std::fs::write(repo.join("release.toml"), declared).unwrap();
    for args in [
        &["add", "."][..],
        &["commit", "-qm", "feat: declare it"],
        &["-c", "tag.gpgsign=false", "tag", "-a", "v0.1.0", "-m", "v0.1.0"],
        &["switch", "-qc", "dev"],
        &["commit", "-q", "--allow-empty", "-m", "feat: more"],
        &["push", "-q", "origin", "main", "dev", "v0.1.0"],
    ] {
        git_in(&repo, args);
    }
    let tip = support::git()
        .args(["-C", repo.to_str().unwrap(), "rev-parse", "dev"])
        .output()
        .unwrap();
    let run = GateRun {
        repo:    "x".into(),
        sha:     String::from_utf8(tip.stdout).unwrap().trim().into(),
        ran_at:  "2026-09-02T22:00:00Z".into(),
        verdict: Verdict::Green,
        steps:   vec![StepOutcome::skipped(Step::Tests)],
    };
    let store = homma_store::Store::open(dir.path().join(".data/homma"));
    store.append(&GateRun::kind(), &run.to_record()).unwrap();
    dir
}

/// `homma release` with `args`, in the workspace at `dir`.
fn release(dir: &Path, args: &[&str]) -> assert_cmd::Command {
    let mut release = bin();
    release
        .args(["-c", dir.join("homma.toml").to_str().unwrap(), "release"])
        .args(args);
    release
}

#[test]
fn a_repositorys_command_is_not_handed_a_token_the_manifest_names() {
    // Mutation: the run handed no names from the manifest, so the command is started with each
    // token of the workspace it was started from.
    let script: String = NAMED
        .iter()
        .chain(&["HANDED_ON"])
        .map(|var| format!("echo \"{var} is ${{{var}-not there}}\"; "))
        .collect();
    let dir = released_once(&format!(
        "pre-release-hook = ['sh', '-c', '{script}exit 3']\n"
    ));
    let mut release = release(dir.path(), &["run", "x", "--level", "patch"]);
    for var in NAMED.iter().chain(&["HANDED_ON"]) {
        release.env(var, "handed");
    }
    let out = release.output().unwrap();
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!out.status.success(), "{said}");
    for var in NAMED {
        assert!(said.contains(&format!("{var} is not there")), "{said}");
    }
    assert!(said.contains("HANDED_ON is handed"), "{said}");
}

#[test]
fn the_badges_verb_moves_no_branch_where_the_remote_takes_no_single_ref() {
    // Mutation: the remote asked at the push alone, once the branch of the clone was moved; or a push
    // that is not forced, which a branch with no history in common refuses the second time.
    let dir = released_once("");
    let (repo, bare) = (dir.path().join("x"), dir.path().join("origin.git"));
    let badges = |at: &Path| {
        let asked = ["rev-parse", "--verify", "--quiet", "refs/heads/badges"];
        git_at(at, &asked).unwrap().stdout
    };
    git_in(&repo, &["config", "remote.origin.mirror", "true"]);
    let out = release(dir.path(), &["badges", "x"]).output().unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{said}");
    assert!(said.contains("`origin` is set as a mirror"), "{said}");
    assert_eq!((badges(&repo), badges(&bare)), Default::default());
    git_in(&repo, &["config", "remote.origin.mirror", "false"]);
    for made in ["once", "again"] {
        let out = release(dir.path(), &["badges", "x"]).output().unwrap();
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{made}: {said}");
        assert_eq!(badges(&repo), badges(&bare), "{made}");
        assert!(!badges(&bare).is_empty(), "{made}");
        // another history on the branch, as a clone that never had the remote's writes one
        let tree = git_at(&repo, &["rev-parse", "dev^{tree}"]).unwrap().stdout;
        let apart = git_at(&repo, &["commit-tree", tree.trim(), "-m", made]).unwrap();
        let moved = ["update-ref", "refs/heads/badges", apart.stdout.trim()];
        git_in(&bare, &["fetch", "-q", repo.to_str().unwrap(), "dev"]);
        git_in(&repo, &moved);
        git_in(&repo, &["push", "-q", "-f", "origin", "badges"]);
        git_in(&repo, &["update-ref", "-d", "refs/heads/badges"]);
    }
}

#[test]
fn a_test_of_the_release_or_the_lease_starts_no_git_of_its_own() {
    // Mutation: a fixture whose git keeps the variables of the hook the tests were started from.
    let found = starts_git_itself(
        &[
            "src/cmd/release",
            "src/cmd/lease",
            "tests/support",
            "tests/cli_release.rs",
            "tests/cli_release_body.rs",
            "tests/cli_release_history.rs",
            "tests/release_command.rs",
        ],
        &[],
    );
    assert_eq!(found, Vec::<String>::new());
}
