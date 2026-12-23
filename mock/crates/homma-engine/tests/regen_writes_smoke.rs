//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The aggregation pass aggregates into a directory, and it may not be a home's.
//!
//! **Reproduced at exit 0 before this.** With `workspace.path = $HOME`, `agent
//! regen` wrote two mode-`0755` scripts into `$HOME/.claude/hooks/` and rewrote
//! `$HOME/.claude/settings.json` to register them as `PreToolUse` hooks. That is
//! the record's third denied location verbatim, and it installs code the harness
//! then executes, beside the credentials that live there.
//!
//! **What is deliberately not refused is a workspace that is somebody's own.**
//! Aggregating into a checkout is this pass's whole purpose, and the workspace
//! configuration that ships in the workspace repo names that workspace as its own
//! path. Refusing it forbids the tool its purpose, and answering that needs a
//! decision about who homma is acting as. A previous round bundled the two
//! questions and deferred both under an argument covering only the first.

use assert_cmd::Command;
use predicates::prelude::*;

fn bin() -> Command {
    Command::cargo_bin("homma-engine").expect("binary built")
}

/// Make `path` a repository, which is what makes it a member.
///
/// Membership is read off the tree, so a fixture that wants a repo walked has
/// to have one on disk. A real `git init` rather than a hand-made `.git`, so
/// the fixture is the shape detection actually meets.
fn make_a_repo(path: &std::path::Path) {
    std::fs::create_dir_all(path).unwrap();
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(path)
        .args(["init", "-q"])
        .output()
        .expect("git runs");
    assert!(out.status.success(), "git init: {out:?}");
}

fn config_at(workspace: &std::path::Path) -> String {
    format!(
        r#"
[workspace]
name = "ws"
path = "{}"

[forges.github]
kind = "github"
base_url = "https://github.com"
api_url = "https://api.github.com"
"#,
        workspace.display()
    )
}

#[test]
fn aggregating_into_the_operators_own_claude_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(home.join(".claude")).unwrap();
    std::fs::write(home.join(".claude").join("settings.json"), "{}").unwrap();

    let cfg = dir.path().join("homma.toml");
    std::fs::write(&cfg, config_at(&home)).unwrap();

    bin()
        .env("HOME", &home)
        .args(["--config", cfg.to_str().unwrap(), "agent", "regen"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("nothing may be written there"));

    assert!(
        !home.join(".claude").join("hooks").exists(),
        "no hook script may land beside the operator's own settings"
    );
    assert_eq!(
        std::fs::read_to_string(home.join(".claude").join("settings.json")).unwrap(),
        "{}",
        "and the settings file must be exactly as it was"
    );
}

#[test]
fn aggregating_into_an_ordinary_workspace_is_not_refused() {
    // The other side, because a guard that refuses everything is not a guard.
    // It gets past the deny check and then fails on its own terms, having no
    // repositories to walk, which is what distinguishes the two: the refusal
    // above names the record, this one does not.
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(home.join(".claude")).unwrap();

    let ws = dir.path().join("workspace");
    std::fs::create_dir_all(&ws).unwrap();
    let cfg = dir.path().join("homma.toml");
    std::fs::write(&cfg, config_at(&ws)).unwrap();

    let out = bin()
        .env("HOME", &home)
        .args(["--config", cfg.to_str().unwrap(), "agent", "regen"])
        .output()
        .expect("the binary runs");

    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !stderr.contains("nothing may be written there"),
        "an ordinary workspace must not be refused by the deny list: {stderr}"
    );
}

#[test]
fn a_symlink_below_the_checked_directory_cannot_carry_a_write_out() {
    // **The reproduction the previous round's check could not see.** It guarded
    // `<workspace>/.claude` as one string, and every path below it was built
    // with `Path::join`, which resolves nothing. Linking the hooks and rules
    // directories out of the workspace carried every write into the operator's
    // own `.claude`, at exit 0 printing `regen: ok`: it deleted files that were
    // there and installed two `-rwxr-xr-x` scripts in their place.
    //
    // Eighth relocation of this branch's defect, and the same shape each time: a
    // guard on a path a caller passed in, while the paths actually written to
    // were computed downstream and never guarded. What has to be proven is the
    // path `std::fs` receives.
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(home.join(".claude").join("hooks")).unwrap();
    std::fs::write(
        home.join(".claude").join("hooks").join("precious.sh"),
        "keep",
    )
    .unwrap();

    let ws = dir.path().join("workspace");
    std::fs::create_dir_all(ws.join(".claude")).unwrap();
    std::os::unix::fs::symlink(
        home.join(".claude").join("hooks"),
        ws.join(".claude").join("hooks"),
    )
    .unwrap();

    // A repository with a hook to aggregate, so the pass has work to do. It
    // sits under the workspace root because that is what makes it a member.
    let repo = ws.join("notch");
    make_a_repo(&repo);
    std::fs::create_dir_all(repo.join(".claude").join("hooks")).unwrap();
    std::fs::write(
        repo.join(".claude").join("hooks").join("h.sh"),
        "#!/bin/sh\n",
    )
    .unwrap();

    let cfg = dir.path().join("homma.toml");
    std::fs::write(
        &cfg,
        format!(
            r#"
[workspace]
name = "ws"
path = "{}"

[forges.github]
kind = "github"
base_url = "https://github.com"
api_url = "https://api.github.com"
"#,
            ws.display()
        ),
    )
    .unwrap();

    bin()
        .env("HOME", &home)
        .args(["--config", cfg.to_str().unwrap(), "agent", "regen"])
        .args(["--skip-cargo-mock"])
        .assert()
        .failure();

    assert!(
        home.join(".claude")
            .join("hooks")
            .join("precious.sh")
            .exists(),
        "a file in the operator's own hooks directory must not be deleted"
    );
    let leaked: Vec<_> = std::fs::read_dir(home.join(".claude").join("hooks"))
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned()))
        .filter(|n| n != "precious.sh")
        .collect();
    assert!(
        leaked.is_empty(),
        "nothing may be written into the operator's own hooks directory: {leaked:?}"
    );
}

#[test]
fn a_workspace_that_is_another_participants_is_refused() {
    // Deny item two, which `agent regen` did not carry at all: it used the
    // home-derived list alone, which is two of the record's three locations,
    // while the README said it was checked against the same list as everything
    // else.
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(home.join(".claude")).unwrap();

    let theirs = dir.path().join("ws-a");
    std::fs::create_dir_all(&theirs).unwrap();

    let cfg = dir.path().join("homma.toml");
    std::fs::write(
        &cfg,
        format!(
            r#"
[workspace]
name = "ws"
path = "{}"

[forges.github]
kind = "github"
base_url = "https://github.com"
api_url = "https://api.github.com"

[org.a]
role = "hand"
staffed = true
handle = "a"
git_name = "a"
git_email = "a@example.invalid"
workspace = "{}"
"#,
            theirs.join("inner").display(),
            theirs.display()
        ),
    )
    .unwrap();

    bin()
        .env("HOME", &home)
        .args(["--config", cfg.to_str().unwrap(), "agent", "regen"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("another participant's workspace"));
}

#[test]
fn a_participant_may_aggregate_into_their_own_workspace() {
    // **The other half of the answer, and the reason deny item one is not an
    // absolute here.** The maintainer's own workspace is one participant's: denied
    // to every other participant, and permitted to its owner, because nobody is
    // denied their own.
    //
    // The workspace sits at `<home>/Dev/glade-root` deliberately. That is the
    // one path the home-derived deny list hard-codes, so it is the only fixture
    // that reaches the branch this test is about; a workspace anywhere else
    // passes without the permission existing at all, which is what the previous
    // fixture did while its comment described this case.
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(home.join(".claude")).unwrap();

    let mine = home.join("Dev").join("glade-root");
    std::fs::create_dir_all(&mine).unwrap();

    let cfg = dir.path().join("homma.toml");
    std::fs::write(
        &cfg,
        format!(
            r#"
[workspace]
name = "ws"
path = "{}"

[forges.github]
kind = "github"
base_url = "https://github.com"
api_url = "https://api.github.com"

[org.me]
role = "hand"
staffed = true
handle = "me"
git_name = "me"
git_email = "me@example.invalid"
workspace = "{}"
"#,
            mine.display(),
            mine.display()
        ),
    )
    .unwrap();

    let out = bin()
        .env("HOME", &home)
        .args(["--config", cfg.to_str().unwrap(), "agent", "regen"])
        .output()
        .expect("the binary runs");
    let stderr = String::from_utf8_lossy(&out.stderr);

    // succeeded, rather than merely not having said one particular sentence. A
    // run that fails for any other reason also omits it.
    assert!(
        out.status.success(),
        "aggregating into a participant's own workspace failed: {stderr}"
    );
    // and it wrote, rather than succeeding by finding nothing to do.
    assert!(
        std::fs::read_dir(mine.join(".claude").join("hooks")).is_ok_and(|mut d| d.next().is_some()),
        "the pass reported success and wrote no hook: {stderr}"
    );
}

/// The rows of the ecosystems the fixtures name, beside the shared configs of `ws`.
fn declare_the_ecosystems(ws: &std::path::Path) {
    std::fs::write(
        ws.join(".shared").join("configs").join("ecosystems.toml"),
        "[rust]\nhas = [\"Cargo.toml\"]\n\n[rust_nightly]\nwithin = \"rust\"\n\n[rust_nightly.holds]\nin = \
         [\"rust-toolchain.toml\"]\nat = \"toolchain.channel\"\nstarts = [\"nightly\"]\n",
    )
    .unwrap();
}

/// A workspace with one Rust repo declared and one shared config to hand out.
fn workspace_with_a_repo_and_a_config(dir: &std::path::Path) -> (std::path::PathBuf, String) {
    let ws = dir.join("workspace");
    let tagged = ws.join(".shared").join("configs").join("rust_required");
    std::fs::create_dir_all(&tagged).unwrap();
    std::fs::write(
        tagged.join("deny.toml"),
        "[bans]\nmultiple-versions = \"deny\"\n",
    )
    .unwrap();
    declare_the_ecosystems(&ws);

    let repo = ws.join("acre");
    make_a_repo(&repo);
    std::fs::write(repo.join("Cargo.toml"), "[package]\nname = \"acre\"\n").unwrap();

    let cfg = config_at(&ws);
    (ws, cfg)
}

#[test]
fn regen_names_a_missing_shared_config_and_writes_none() {
    // End to end through the built binary, because placing one is a command of
    // its own and the regen runs for other reasons: a config it wrote would lie
    // untracked in a repo whose people asked for nothing.
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(home.join(".claude")).unwrap();
    let (ws, cfg_body) = workspace_with_a_repo_and_a_config(dir.path());
    let cfg = dir.path().join("homma.toml");
    std::fs::write(&cfg, cfg_body).unwrap();

    let missing = ws.join("acre").join("deny.toml");
    assert!(!missing.exists(), "the fixture starts without the config");

    let out = bin()
        .env("HOME", &home)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "agent",
            "regen",
            "--skip-cargo-mock",
            "--continue-on-error",
        ])
        .output()
        .expect("the binary runs");

    assert!(!missing.exists(), "regen placed the shared config");
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        said.contains("acre: deny.toml is missing, and is required here"),
        "{said}"
    );
    assert!(said.contains("homma repo config init"), "{said}");
}

#[test]
fn regen_lists_a_missing_suggested_config_with_the_command_that_places_it() {
    // Mutation: the list kept to what stops a commit, so a suggested config is
    // named in a row of the table and nothing says how it is placed.
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(home.join(".claude")).unwrap();
    let (ws, cfg_body) = workspace_with_a_repo_and_a_config(dir.path());
    let shared = ws.join(".shared").join("configs");
    std::fs::rename(shared.join("rust_required"), shared.join("rust_suggested")).unwrap();
    let cfg = dir.path().join("homma.toml");
    std::fs::write(&cfg, cfg_body).unwrap();

    let out = bin()
        .env("HOME", &home)
        .args(["--config", cfg.to_str().unwrap()])
        .args(["agent", "regen", "--skip-cargo-mock", "--continue-on-error"])
        .output()
        .expect("the binary runs");
    let said = String::from_utf8_lossy(&out.stdout);
    let (_, list) = said
        .split_once("configs somebody has to place")
        .unwrap_or_else(|| panic!("no list: {said}"));
    assert!(list.contains("homma repo config init"), "{list}");
    assert!(
        list.contains("acre: deny.toml is missing, and is suggested here"),
        "{list}"
    );
}

#[test]
fn the_nightly_only_config_is_asked_of_a_pinned_repo_and_not_of_a_stable_one() {
    // End to end, because the unit tests exercise the predicate and say nothing
    // about whether `agent regen` honours it. Both arms in one fixture so the
    // difference is the pin and nothing else.
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(home.join(".claude")).unwrap();

    let ws = dir.path().join("workspace");
    let tagged = ws
        .join(".shared")
        .join("configs")
        .join("rust_nightly_required");
    std::fs::create_dir_all(&tagged).unwrap();
    std::fs::write(tagged.join("rustfmt.toml"), "wrap_comments = true\n").unwrap();
    declare_the_ecosystems(&ws);

    let body = config_at(&ws);
    for (name, pinned) in [("acre", true), ("renki", false)] {
        let repo = ws.join(name);
        make_a_repo(&repo);
        std::fs::write(
            repo.join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\n"),
        )
        .unwrap();
        if pinned {
            std::fs::write(
                repo.join("rust-toolchain.toml"),
                "[toolchain]\nchannel = \"nightly-2026-05-28\"\n",
            )
            .unwrap();
        }
    }
    let cfg = dir.path().join("homma.toml");
    std::fs::write(&cfg, body).unwrap();

    let out = bin()
        .env("HOME", &home)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "agent",
            "regen",
            "--skip-cargo-mock",
            "--continue-on-error",
        ])
        .output()
        .expect("the binary runs");

    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        said.contains("acre: rustfmt.toml is missing, and is required here"),
        "the pinned repo was not asked for the config: {said}"
    );
    assert!(
        said.contains("renki: rustfmt.toml is not there and the shared copy does not fit"),
        "the stable repo was skipped silently: {said}"
    );
}

#[test]
fn a_regen_after_the_placing_reports_the_config_as_matching() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(home.join(".claude")).unwrap();
    let (_ws, cfg_body) = workspace_with_a_repo_and_a_config(dir.path());
    let cfg = dir.path().join("homma.toml");
    std::fs::write(&cfg, cfg_body).unwrap();

    let run = |args: &[&str]| {
        let out = bin()
            .env("HOME", &home)
            .args(["--config", cfg.to_str().unwrap()])
            .args(args)
            .output()
            .expect("the binary runs");
        String::from_utf8_lossy(&out.stdout).to_string()
    };

    let placing = run(&["repo", "config", "init"]);
    assert!(placing.contains("placed deny.toml"), "{placing}");
    let after = run(&["agent", "regen", "--skip-cargo-mock", "--continue-on-error"]);
    assert!(after.contains("deny.toml matches"), "{after}");
}

#[test]
fn a_repo_whose_config_differs_is_warned_about_and_the_run_still_succeeds() {
    // The asymmetry, end to end: a difference may be deliberate, so it is
    // reported, the file is left alone, and the exit status stays clean.
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(home.join(".claude")).unwrap();
    let (ws, cfg_body) = workspace_with_a_repo_and_a_config(dir.path());
    let cfg = dir.path().join("homma.toml");
    std::fs::write(&cfg, cfg_body).unwrap();

    let theirs = ws.join("acre").join("deny.toml");
    std::fs::write(&theirs, "[bans]\nmultiple-versions = \"warn\"\n").unwrap();

    let out = bin()
        .env("HOME", &home)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "agent",
            "regen",
            "--skip-cargo-mock",
            "--skip-aggregate",
            "--continue-on-error",
        ])
        .output()
        .expect("the binary runs");

    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("differs from the shared copy"),
        "the divergence was not reported: {stdout}"
    );
    assert_eq!(
        std::fs::read_to_string(&theirs).unwrap(),
        "[bans]\nmultiple-versions = \"warn\"\n",
        "the repo's own config was overwritten"
    );
}

#[test]
fn skipping_every_stage_is_refused_but_skipping_two_is_not() {
    // The guard counts stages, and there are four. It counted two until the
    // configs stage arrived, at which point it refused a run that does real
    // work: the test above skips both of the others and depends on this. The
    // surfaces stage is the fourth, so skipping the first three still runs it.
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(home.join(".claude")).unwrap();
    let (_ws, cfg_body) = workspace_with_a_repo_and_a_config(dir.path());
    let cfg = dir.path().join("homma.toml");
    std::fs::write(&cfg, cfg_body).unwrap();

    let run = |extra: &[&str]| {
        let mut args = vec!["--config", cfg.to_str().unwrap(), "agent", "regen"];
        args.extend_from_slice(extra);
        bin()
            .env("HOME", &home)
            .args(args)
            .output()
            .expect("the binary runs")
    };

    let all_four =
        run(&["--skip-cargo-mock", "--skip-configs", "--skip-aggregate", "--skip-surfaces"]);
    assert!(
        String::from_utf8_lossy(&all_four.stderr).contains("would do nothing"),
        "skipping every stage should be refused"
    );

    let three = run(&["--skip-cargo-mock", "--skip-configs", "--skip-aggregate"]);
    assert!(
        !String::from_utf8_lossy(&three.stderr).contains("would do nothing"),
        "the surfaces stage is left, so this is not every stage"
    );

    let two = run(&["--skip-cargo-mock", "--skip-aggregate", "--continue-on-error"]);
    let stderr = String::from_utf8_lossy(&two.stderr);
    assert!(
        !stderr.contains("would do nothing"),
        "skipping two of three still runs the configs stage: {stderr}"
    );
    assert!(
        String::from_utf8_lossy(&two.stdout).contains("deny.toml"),
        "the configs stage did not run"
    );
}

#[test]
fn a_write_leaving_the_workspace_is_refused_before_the_deny_list_is_consulted() {
    // Written to reach the manifest `deny` fold in the aggregation's own list,
    // and it establishes that nothing can. That is the more useful result and
    // it is recorded here rather than in prose somewhere else.
    //
    // The pass permits its own workspace root back after folding the list in,
    // so an entry naming the workspace does nothing. Everything it writes is
    // under that root, so an entry naming anywhere else is never reached. The
    // one shape that is both, a path under the root resolving out of it, is
    // refused first by the containment check, which does not look at the list
    // at all.
    //
    // So the fold is unreachable behind a sibling guard rather than merely
    // unasserted. It stays because the containment check is what makes it so,
    // and a guard that depends on another guard holding wants the second one
    // there when the first is loosened. What it does not want is a test
    // claiming it fires, which is why this asserts the refusal that happens
    // and names the one that does not.
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(home.join(".claude")).unwrap();

    let theirs = home.join("work").join("someone-elses");
    std::fs::create_dir_all(&theirs).unwrap();

    let ws = dir.path().join("workspace");
    std::fs::create_dir_all(ws.join(".claude")).unwrap();
    std::os::unix::fs::symlink(&theirs, ws.join(".claude").join("hooks")).unwrap();

    // A repository with a hook to aggregate, so the pass has work to do. It
    // sits under the workspace root because that is what makes it a member.
    let repo = ws.join("notch");
    make_a_repo(&repo);
    std::fs::create_dir_all(repo.join(".claude").join("hooks")).unwrap();
    std::fs::write(
        repo.join(".claude").join("hooks").join("h.sh"),
        "#!/bin/sh\n",
    )
    .unwrap();

    let cfg = dir.path().join("homma.toml");
    std::fs::write(
        &cfg,
        format!(
            r#"
deny = [{{ path = "~/work/someone-elses", why = "it belongs to somebody else" }}]

[workspace]
name = "ws"
path = "{}"

[forges.github]
kind = "github"
base_url = "https://github.com"
api_url = "https://api.github.com"
"#,
            ws.display()
        ),
    )
    .unwrap();

    let out = bin()
        .env("HOME", &home)
        .args(["--config", cfg.to_str().unwrap(), "agent", "regen"])
        .args(["--skip-cargo-mock"])
        .output()
        .expect("the binary runs");

    assert!(!out.status.success(), "the write must not go through");
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        said.contains("outside the workspace root"),
        "and the containment check is what refuses it, not the deny list: {said}"
    );

    let leaked: Vec<_> = std::fs::read_dir(&theirs)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned()))
        .collect();
    assert!(
        leaked.is_empty(),
        "nothing may land in the denied directory: {leaked:?}"
    );
}
