//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma agent regen` keeps every registration of a repository it did not
//! rewrite while that repository's wrapper is there: a run over one repository
//! and a run that failed on one leave the others running. A registration whose
//! wrapper is gone is removed, and a failed read of the manifest's own rows
//! leaves the settings as they were. A wrapper that would land on a file homma
//! did not write is refused by path and the regen exits 1; a member's
//! registration running no hook file of its own is carried nowhere.

mod support;

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use support::bin;
use support::seats::{put, run_git, text};

/// A member's own registration of its hook, which the regen carries up.
const MEMBER_SETTINGS: &str = r#"{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":".claude/hooks/guard.sh"}]}]}}"#;

/// A hook row of the manifest's own, run from `scripts/guard`.
const ROW: &str = "\n[[agent.hooks.PreToolUse]]\nmatcher = \"Edit\"\nrun = \"scripts/guard\"\n";

/// Make `path` executable.
fn executable(path: &Path) {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// A workspace of two members, `acre` and `bran`, each with one hook its own
/// settings register, and a manifest carrying one row of its own.
fn workspace() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    put(
        d.path(),
        "homma.toml",
        &(support::minimal_config_toml() + ROW),
    );
    put(d.path(), "scripts/guard", "#!/bin/sh\nexit 0\n");
    executable(&d.path().join("scripts/guard"));
    for name in ["acre", "bran"] {
        let repo = d.path().join(name);
        std::fs::create_dir_all(&repo).unwrap();
        run_git(&repo, &["init", "-q"]);
        put(&repo, ".claude/hooks/guard.sh", "#!/bin/sh\nexit 0\n");
        executable(&repo.join(".claude/hooks/guard.sh"));
        put(&repo, ".claude/settings.json", MEMBER_SETTINGS);
    }
    d
}

/// `homma agent regen [<repo>]` over the workspace at `root`, with `cargo`
/// found first in `path` where it is given.
fn regen(root: &Path, repo: Option<&str>, cargo: Option<&Path>) -> std::process::Output {
    let mut cmd = bin();
    cmd.arg("--config").arg(root.join("homma.toml")).args([
        "agent",
        "regen",
        "--skip-configs",
        "--skip-surfaces",
    ]);
    if cargo.is_none() {
        cmd.arg("--skip-cargo-mock");
    }
    if let Some(r) = repo {
        cmd.args(["--repo", r]);
    }
    if let Some(dir) = cargo {
        let path = std::env::var_os("PATH").unwrap_or_default();
        let mut joined = dir.as_os_str().to_owned();
        joined.push(":");
        joined.push(path);
        cmd.env("PATH", joined);
    }
    cmd.env("CLAUDE_CONFIG_DIR", root.join("host-config"));
    cmd.output().unwrap()
}

fn local_file(root: &Path) -> PathBuf {
    root.join(".claude/settings.local.json")
}

/// Every command the local settings register.
fn commands(root: &Path) -> Vec<String> {
    let v: serde_json::Value =
        serde_json::from_slice(&std::fs::read(local_file(root)).unwrap()).unwrap();
    v["hooks"]
        .as_object()
        .into_iter()
        .flat_map(|events| events.values())
        .flat_map(|groups| groups.as_array().into_iter().flatten())
        .flat_map(|g| g["hooks"].as_array().into_iter().flatten())
        .filter_map(|h| h["command"].as_str().map(str::to_string))
        .collect()
}

/// Whether the local settings register a wrapper whose name starts `prefix`.
fn registers(root: &Path, prefix: &str) -> bool {
    commands(root)
        .iter()
        .any(|c| c.contains(&format!(".claude/hooks/{prefix}")))
}

/// The workspace with both members regenerated, each registered.
fn regenerated() -> tempfile::TempDir {
    let d = workspace();
    let out = regen(d.path(), None, None);
    assert!(out.status.success(), "{}", text(&out));
    for prefix in ["acre--", "bran--", "_declared--"] {
        assert!(
            registers(d.path(), prefix),
            "{prefix}: {:?}",
            commands(d.path())
        );
    }
    d
}

#[test]
fn a_regen_of_one_repository_keeps_the_registrations_of_every_other() {
    let d = regenerated();
    let out = regen(d.path(), Some("acre"), None);
    assert!(out.status.success(), "{}", text(&out));
    for prefix in ["acre--", "bran--", "_declared--"] {
        assert!(
            registers(d.path(), prefix),
            "{prefix}: {:?}",
            commands(d.path())
        );
    }
}

#[test]
fn a_repository_the_regen_failed_on_keeps_its_registrations() {
    let d = regenerated();
    put(&d.path().join("bran"), "mockspace.toml", "");
    let bin_dir = tempfile::tempdir().unwrap();
    put(bin_dir.path(), "cargo", "#!/bin/sh\nexit 1\n");
    executable(&bin_dir.path().join("cargo"));
    let out = regen(d.path(), None, Some(bin_dir.path()));
    assert!(!out.status.success(), "{}", text(&out));
    assert!(
        text(&out).contains("bran"),
        "the failure is named: {}",
        text(&out)
    );
    for prefix in ["acre--", "bran--", "_declared--"] {
        assert!(
            registers(d.path(), prefix),
            "{prefix}: {:?}",
            commands(d.path())
        );
    }
}

#[test]
fn a_registration_whose_wrapper_is_gone_is_removed_by_a_regen_of_another_repository() {
    let d = regenerated();
    let wrappers: Vec<PathBuf> = std::fs::read_dir(d.path().join(".claude/hooks"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("bran--"))
        })
        .collect();
    assert!(!wrappers.is_empty());
    for w in wrappers {
        std::fs::remove_file(w).unwrap();
    }
    let out = regen(d.path(), Some("acre"), None);
    assert!(out.status.success(), "{}", text(&out));
    assert!(!registers(d.path(), "bran--"), "{:?}", commands(d.path()));
    assert!(registers(d.path(), "acre--"), "{:?}", commands(d.path()));
}

#[test]
fn a_registration_naming_a_file_homma_did_not_write_is_kept() {
    let d = workspace();
    put(d.path(), ".claude/hooks/acre--mine.sh", "#!/bin/sh\n");
    executable(&d.path().join(".claude/hooks/acre--mine.sh"));
    put(
        d.path(),
        ".claude/settings.local.json",
        r#"{"hooks":{"PostToolUse":[{"matcher":"Write","hooks":[{"type":"command","command":".claude/hooks/acre--mine.sh"}]}]}}"#,
    );
    let out = regen(d.path(), None, None);
    assert!(out.status.success(), "{}", text(&out));
    assert!(d.path().join(".claude/hooks/acre--mine.sh").exists());
    assert!(
        commands(d.path()).contains(&".claude/hooks/acre--mine.sh".to_string()),
        "{:?}",
        commands(d.path())
    );
}

#[test]
fn every_event_is_swept_of_homma_s_registrations_and_of_nothing_else() {
    let d = workspace();
    put(
        d.path(),
        ".claude/settings.local.json",
        r#"{"hooks":{
            "PostToolUse":[{"matcher":"Write","hooks":[
                {"type":"command","command":".claude/hooks/acre--old.sh"},
                {"type":"command","command":".claude/hooks/hand.sh"}
            ]}],
            "Stop":[{"hooks":[{"type":"command","command":".claude/hooks/acre--old2.sh"}]}],
            "Notification":[],
            "SessionStart":[{"matcher":"startup"}]
        }}"#,
    );
    let out = regen(d.path(), None, None);
    assert!(out.status.success(), "{}", text(&out));
    let v: serde_json::Value =
        serde_json::from_slice(&std::fs::read(local_file(d.path())).unwrap()).unwrap();
    assert_eq!(
        v["hooks"]["PostToolUse"],
        serde_json::json!([{"matcher":"Write","hooks":[{"type":"command","command":".claude/hooks/hand.sh"}]}]),
        "{v}"
    );
    assert!(
        v["hooks"].get("Stop").is_none(),
        "an event this sweep emptied stayed: {v}"
    );
    assert_eq!(
        v["hooks"]["Notification"],
        serde_json::json!([]),
        "an empty event somebody wrote was removed: {v}"
    );
    assert_eq!(
        v["hooks"]["SessionStart"],
        serde_json::json!([{"matcher":"startup"}]),
        "an entry homma cannot read was removed: {v}"
    );
}

/// The shared settings a clone tracks, parsed.
fn shared(root: &Path) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(root.join(".claude/settings.json")).unwrap()).unwrap()
}

#[test]
fn the_regen_sweeps_homma_s_registrations_out_of_the_shared_file_and_sets_nothing_there() {
    use std::os::unix::fs::MetadataExt;
    let d = workspace();
    // A file under a wrapper's name homma did not write, so it is somebody's.
    put(d.path(), ".claude/hooks/bran--mine.sh", "#!/bin/sh\n");
    executable(&d.path().join(".claude/hooks/bran--mine.sh"));
    put(
        d.path(),
        ".claude/settings.json",
        r#"{"theirs": 1, "hooks": {
            "PostToolUse": [{"matcher": "Write", "hooks": [
                {"type": "command", "command": ".claude/hooks/zed--old.sh"},
                {"type": "command", "command": ".claude/hooks/hand.sh"},
                {"type": "command", "command": ".claude/hooks/bran--mine.sh"}
            ]}],
            "Stop": [{"hooks": [
                {"type": "command", "command": "\"${CLAUDE_PROJECT_DIR}\"/.claude/hooks/acre--guard.sh"}
            ]}]
        }}"#,
    );
    let file = d.path().join(".claude/settings.json");
    let before = std::fs::metadata(&file).unwrap().ino();
    let out = regen(d.path(), None, None);
    assert!(out.status.success(), "{}", text(&out));
    let v = shared(d.path());
    assert_eq!(v["theirs"], 1, "{v}");
    assert_eq!(
        v["hooks"]["PostToolUse"],
        serde_json::json!([{"matcher": "Write", "hooks": [
            {"type": "command", "command": ".claude/hooks/hand.sh"},
            {"type": "command", "command": ".claude/hooks/bran--mine.sh"}
        ]}]),
        "{v}"
    );
    assert!(v["hooks"].get("Stop").is_none(), "{v}");
    let held = v.to_string();
    for prefix in ["acre--", "_declared--"] {
        assert!(!held.contains(prefix), "the regen set {prefix} there: {v}");
    }
    assert_ne!(
        std::fs::metadata(&file).unwrap().ino(),
        before,
        "not written by the replacing write"
    );
    assert!(registers(d.path(), "acre--"), "{:?}", commands(d.path()));
    let beside: Vec<String> = std::fs::read_dir(d.path().join(".claude"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .filter(|n| n.starts_with("settings"))
        .collect();
    let mut beside = beside;
    beside.sort();
    assert_eq!(
        beside,
        ["settings.json", "settings.local.json"],
        "{beside:?}"
    );

    let swept = std::fs::metadata(&file).unwrap().ino();
    let out = regen(d.path(), None, None);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(
        std::fs::metadata(&file).unwrap().ino(),
        swept,
        "a second sweep renamed the shared file"
    );
}

#[test]
fn a_shared_file_that_does_not_parse_leaves_both_files_as_they_were() {
    let d = regenerated();
    let local = std::fs::read(local_file(d.path())).unwrap();
    put(d.path(), ".claude/settings.json", "{\"hooks\": ,}\n");
    std::fs::remove_file(d.path().join(".claude/hooks/acre--guard.sh")).unwrap();
    let out = regen(d.path(), Some("bran"), None);
    assert!(!out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("settings.json"), "{}", text(&out));
    assert_eq!(std::fs::read(local_file(d.path())).unwrap(), local);
    assert_eq!(
        std::fs::read_to_string(d.path().join(".claude/settings.json")).unwrap(),
        "{\"hooks\": ,}\n"
    );
}

#[test]
fn a_row_reaches_the_settings_and_leaves_them_when_it_goes() {
    let d = regenerated();
    put(d.path(), "homma.toml", &support::minimal_config_toml());
    let out = regen(d.path(), None, None);
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        !registers(d.path(), "_declared--"),
        "{:?}",
        commands(d.path())
    );
    assert!(registers(d.path(), "acre--"), "{:?}", commands(d.path()));
}

#[test]
fn a_wrapper_over_a_file_homma_did_not_write_is_refused_by_path_and_the_regen_exits_one() {
    // A member's hook, the manifest's own row and the workspace's gate: each
    // wrapper the regen writes, by its name.
    for name in [
        "acre--guard.sh",
        "_declared--PreToolUse--scripts_guard.sh",
        "_workspace--mockspace-gate.sh",
    ] {
        let d = regenerated();
        let mut before = commands(d.path());
        before.sort();
        assert!(registers(d.path(), name), "{name}: {before:?}");
        let file = d.path().join(".claude/hooks").join(name);
        let mine = "#!/bin/sh\n# somebody's own\n";
        std::fs::write(&file, mine).unwrap();
        let out = regen(d.path(), None, None);
        let said = text(&out);
        assert_eq!(out.status.code(), Some(1), "{name}: {said}");
        assert!(
            said.contains(&format!(".claude/hooks/{name}"))
                && said.contains("not written by homma"),
            "{name}: {said}"
        );
        assert_eq!(std::fs::read_to_string(&file).unwrap(), mine, "{name}");
        // The file it names no longer carries homma's line, so the
        // registration is no longer homma's and is kept as it is, as every
        // other one is.
        let mut after = commands(d.path());
        after.sort();
        assert_eq!(after, before, "{name}");
    }
}

#[test]
fn a_member_s_registration_running_no_hook_file_of_its_own_registers_nothing_and_fails_nothing() {
    let d = workspace();
    // One command names a hook file the member does not hold, the other runs
    // nothing under the member's hooks.
    put(
        &d.path().join("acre"),
        ".claude/settings.json",
        r#"{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":".claude/hooks/guard.sh"},{"type":"command","command":".claude/hooks/absent.sh"},{"type":"command","command":"scripts/elsewhere --flag"}]}]}}"#,
    );
    let out = regen(d.path(), None, None);
    let said = text(&out);
    assert_eq!(out.status.code(), Some(0), "{said}");
    assert!(
        !said.contains("absent") && !said.contains("elsewhere"),
        "{said}"
    );
    let registered = commands(d.path());
    assert!(
        registered
            .iter()
            .all(|c| !c.contains("absent") && !c.contains("elsewhere")),
        "{registered:?}"
    );
    assert!(registers(d.path(), "acre--guard.sh"), "{registered:?}");
}

#[test]
fn a_failed_read_of_the_manifest_s_own_rows_leaves_the_settings_as_they_were() {
    let d = regenerated();
    let before = std::fs::read(local_file(d.path())).unwrap();
    let wrapper = d
        .path()
        .join(".claude/hooks/_declared--PreToolUse--scripts_guard.sh");
    std::fs::remove_file(&wrapper).unwrap();
    // A wrapper's name that leads out of the workspace: writing the row's
    // wrapper there is refused, so the rows are not read whole.
    let outside = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(outside.path().join("at-all"), &wrapper).unwrap();
    let out = regen(d.path(), None, None);
    assert!(!out.status.success(), "{}", text(&out));
    assert_eq!(
        std::fs::read(local_file(d.path())).unwrap(),
        before,
        "{}",
        text(&out)
    );
}
