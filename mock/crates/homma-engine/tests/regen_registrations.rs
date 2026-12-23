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
    regen_with(root, repo, cargo, &[])
}

/// [`regen`] with `extra` flags beside the ones it gives.
fn regen_with(
    root: &Path,
    repo: Option<&str>,
    cargo: Option<&Path>,
    extra: &[&str],
) -> std::process::Output {
    let mut cmd = bin();
    cmd.arg("--config").arg(root.join("homma.toml")).args([
        "agent",
        "regen",
        "--skip-configs",
        "--skip-surfaces",
    ]);
    cmd.args(extra);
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

// Mutation that fails it: the fields of a row's handler dropped between the wrapper's line and the
// registration built from it, or put on the registration of a row that gives none.
#[test]
fn the_handler_of_a_row_is_written_onto_its_registration_and_onto_no_other() {
    let d = workspace();
    let manifest = std::fs::read_to_string(d.path().join("homma.toml")).unwrap();
    put(
        d.path(),
        "homma.toml",
        &format!(
            "{manifest}handler = {{ timeout = 5, onFailure = \"block\" }}\n\n[[agent.hooks.Stop]]\n\
             run = \"scripts/guard\"\n"
        ),
    );
    let out = regen(d.path(), None, None);
    assert!(out.status.success(), "{}", text(&out));
    let held: serde_json::Value =
        serde_json::from_slice(&std::fs::read(local_file(d.path())).unwrap()).unwrap();
    let of = |event: &str, matcher: &str| {
        held["hooks"][event]
            .as_array()
            .unwrap()
            .iter()
            .find(|g| g["matcher"] == matcher)
            .unwrap()["hooks"][0]
            .clone()
    };
    let guard = of("PreToolUse", "Edit");
    assert_eq!(guard["type"], "command", "{guard}");
    assert_eq!(guard["timeout"], 5, "{guard}");
    assert_eq!(guard["onFailure"], "block", "{guard}");
    let plain = of("Stop", "*");
    assert_eq!(plain.as_object().unwrap().len(), 2, "{plain}");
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
    // Mutation: a run that sweeps without the flag is the one the test below refuses.
    let out = regen_with(d.path(), None, None, &["--sweep-shared"]);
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
    let out = regen_with(d.path(), None, None, &["--sweep-shared"]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(
        std::fs::metadata(&file).unwrap().ino(),
        swept,
        "a second sweep renamed the shared file"
    );
}

const SHARED_WITH_REGISTRATIONS: &str = r#"{"theirs": 1, "hooks": {
    "PostToolUse": [{"matcher": "Write", "hooks": [
        {"type": "command", "command": ".claude/hooks/zed--old.sh"},
        {"type": "command", "command": ".claude/hooks/hand.sh"}
    ]}],
    "Stop": [{"hooks": [
        {"type": "command", "command": "\"${CLAUDE_PROJECT_DIR}\"/.claude/hooks/acre--guard.sh"}
    ]}]
}}"#;

#[test]
fn the_regen_without_the_flag_leaves_the_shared_file_and_names_each_registration() {
    use std::os::unix::fs::MetadataExt;
    let d = workspace();
    put(d.path(), ".claude/settings.json", SHARED_WITH_REGISTRATIONS);
    let file = d.path().join(".claude/settings.json");
    let (bytes, ino) = (
        std::fs::read(&file).unwrap(),
        std::fs::metadata(&file).unwrap().ino(),
    );
    let out = regen(d.path(), None, None);
    assert!(out.status.success(), "{}", text(&out));
    // Mutation: a sweep that runs without the flag changes the bytes or replaces the file.
    assert_eq!(
        std::fs::read(&file).unwrap(),
        bytes,
        "the shared file was written"
    );
    assert_eq!(
        std::fs::metadata(&file).unwrap().ino(),
        ino,
        "the shared file was renamed"
    );
    // Mutation: a run that names nothing leaves the person to find them.
    let said = text(&out);
    for named in ["acre--guard.sh", "zed--old.sh"] {
        let lines: Vec<&str> = said.lines().filter(|l| l.contains(named)).collect();
        assert_eq!(lines.len(), 1, "{named} named once: {said}");
        assert!(lines[0].contains("--sweep-shared"), "{}", lines[0]);
    }
    // A handler of a person's is no registration of the regen's and is not named.
    assert!(!said.contains("hand.sh"), "{said}");
    // The local file takes the registrations all the same.
    assert!(registers(d.path(), "acre--"), "{:?}", commands(d.path()));
}

/// The wrappers the regen wrote under `.claude/hooks/`: the files whose names carry the mark of a
/// side, each with its inode, its modification time and its mode.
fn wrappers(root: &Path) -> std::collections::BTreeMap<String, (u64, i64, i64, u32)> {
    use std::os::unix::fs::MetadataExt;
    std::fs::read_dir(root.join(".claude/hooks"))
        .unwrap()
        .map(|e| e.unwrap())
        .filter(|e| e.file_name().to_string_lossy().contains("--"))
        .map(|e| {
            let m = e.metadata().unwrap();
            let name = e.file_name().to_string_lossy().to_string();
            (name, (m.ino(), m.mtime(), m.mtime_nsec(), m.mode() & 0o777))
        })
        .collect()
}

#[test]
fn a_second_regen_leaves_every_wrapper_byte_for_byte_and_its_time() {
    let d = regenerated();
    let first = wrappers(d.path());
    assert!(
        first.len() >= 3,
        "the wrappers of both members and the declared row: {first:?}"
    );
    let out = regen(d.path(), None, None);
    assert!(out.status.success(), "{}", text(&out));
    // Mutation: a wrapper written again without a difference moves its inode and its time.
    assert_eq!(wrappers(d.path()), first);
}

#[test]
fn a_wrapper_whose_mode_differs_is_written_again_at_the_mode_given() {
    let d = regenerated();
    let before = wrappers(d.path());
    let name = before.keys().next().unwrap().clone();
    let file = d.path().join(".claude/hooks").join(&name);
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
    let out = regen(d.path(), None, None);
    assert!(out.status.success(), "{}", text(&out));
    // Mutation: a comparison of the bytes alone leaves the wrapper at 0644, and a run that
    // changes the other wrappers moves their inodes.
    let after = wrappers(d.path());
    assert_eq!(after[&name].3, 0o755, "{name}");
    assert_ne!(
        after[&name].0, before[&name].0,
        "{name} was not written again"
    );
    for (other, held) in &before {
        if *other != name {
            assert_eq!(
                &after[other], held,
                "{other} was written without a difference"
            );
        }
    }
}

#[test]
fn the_regen_names_nothing_where_the_shared_file_holds_no_registration_of_its_own() {
    let d = workspace();
    put(
        d.path(),
        ".claude/settings.json",
        r#"{"hooks": {"Stop": [{"hooks": [
        {"type": "command", "command": ".claude/hooks/hand.sh"}]}]}}"#,
    );
    let out = regen(d.path(), None, None);
    assert!(out.status.success(), "{}", text(&out));
    // Mutation: a line naming every handler of the file, or one where none is the regen's.
    assert!(!text(&out).contains("--sweep-shared"), "{}", text(&out));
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
