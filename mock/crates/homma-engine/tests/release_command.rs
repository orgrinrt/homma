//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What the binary hands the command a repository runs before its bump is committed.

mod support;

use homma_api::{GateRun, Step, StepOutcome, Verdict};
use support::{bin, committed_crate, git_in, minimal_config_toml};

/// The variables the workspace's manifest names a token in, a forge's and a registry's.
const NAMED: [&str; 2] = ["FORGE_TOKEN_OF_OURS", "REGISTRY_TOKEN_OF_OURS"];

#[test]
fn a_repositorys_command_is_not_handed_a_token_the_manifest_names() {
    // Mutation: the run handed no names from the manifest, so the command is started with each
    // token of the workspace it was started from.
    let dir = tempfile::tempdir().unwrap();
    let cfg = dir.path().join("homma.toml");
    let manifest = minimal_config_toml();
    std::fs::write(
        &cfg,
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
    // the clone's origin is one of the forge the manifest names, and git reaches it on this disk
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
    let script: String = NAMED
        .iter()
        .chain(&["HANDED_ON"])
        .map(|var| format!("echo \"{var} is ${{{var}-not there}}\"; "))
        .collect();
    let command = format!("pre-release-hook = ['sh', '-c', '{script}exit 3']\n");
    std::fs::write(repo.join("release.toml"), command).unwrap();
    for args in [
        &["add", "."][..],
        &["commit", "-qm", "feat: a command"],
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
    let mut release = bin();
    release.args(["-c", cfg.to_str().unwrap(), "release", "run", "x", "--level", "patch"]);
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
