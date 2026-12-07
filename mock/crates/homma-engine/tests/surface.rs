//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface`, run over a content repository.

mod support;

use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use homma_org::surface_keys::{GUARDED, Guarded};
use support::seats::{content, put, run_git, seat, text};
use support::surface::{config, over};

/// Rows of every value field a write lays, a key only classes give, and a
/// variable copied from the person's place.
const KEYS: &str = r#"
[[surface_key]]
id = "model"
key = ["model"]
form = "setting"
text = "row-model"

[[surface_key]]
id = "servers"
key = ["enabledServers"]
form = "setting"
items = ["a", "b"]
item_field = "serverName"

[[surface_key]]
id = "turns"
key = ["limits", "maxTurns"]
form = "setting"
number = 7

[[surface_key]]
id = "quiet"
key = ["quiet"]
form = "setting"
flag = false

[[surface_key]]
id = "effort"
key = ["effortLevel"]
form = "setting"

[[surface_key]]
id = "threshold"
key = ["HOMMA_SURFACE_THRESHOLD"]
form = "variable"
number = 40

[[surface_key]]
id = "region"
key = ["HOMMA_SURFACE_REGION"]
form = "variable"
text = "north"
by_hand = ["env_dialog"]
miss = "report"

[[surface_value]]
id = "coordinating_effort"
key = "effort"
text = "high"
"#;

/// The fixture's classes, the coordinator's giving the effort.
fn classes() -> String {
    support::seats::CLASSES.replace(
        "dispatches = [\"reviewer\"]",
        "dispatches = [\"reviewer\"]\nvalues = [\"coordinating_effort\"]",
    )
}

/// The seat fixture with the rows above committed and the role `coordinator`
/// bound.
fn bound_seat() -> tempfile::TempDir {
    let d = content(None);
    put(d.path(), "registry/keys.toml", KEYS);
    put(d.path(), "registry/classes.toml", &classes());
    run_git(d.path(), &["add", "."]);
    run_git(d.path(), &["commit", "-q", "-m", "surface rows"]);
    let out = seat(d.path(), Some("coordinator"), &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    d
}

/// The two places the generator writes, and the records beside them.
fn written(root: &Path) -> [PathBuf; 4] {
    [
        config(root).join("settings.json"),
        root.join(".claude/settings.local.json"),
        config(root).join("homma/written.toml"),
        root.join(".git/homma/written.toml"),
    ]
}

#[test]
fn a_fixture_seat_written_twice_holds_the_same_bytes_and_the_second_renames_nothing() {
    let d = bound_seat();
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    let first: Vec<(Vec<u8>, u64)> = written(d.path())
        .iter()
        .map(|p| {
            let bytes = std::fs::read(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            (bytes, std::fs::metadata(p).unwrap().ino())
        })
        .collect();
    let user: serde_json::Value = serde_json::from_slice(&first[0].0).unwrap();
    assert_eq!(user["model"], "row-model", "{user}");
    assert_eq!(user["effortLevel"], "high", "a class's value: {user}");
    assert_eq!(user["limits"]["maxTurns"], 7, "{user}");
    assert_eq!(user["quiet"], false, "{user}");
    assert_eq!(
        user["enabledServers"],
        serde_json::json!([{ "serverName": "a" }, { "serverName": "b" }])
    );
    assert_eq!(user["env"]["HOMMA_SURFACE_THRESHOLD"], "40", "{user}");
    assert_eq!(user["env"]["HOMMA_SURFACE_REGION"], "north", "{user}");
    assert_eq!(first[0].0, first[1].0, "both places hold one seat");

    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    for ((bytes, ino), path) in first.iter().zip(written(d.path())) {
        assert_eq!(&std::fs::read(&path).unwrap(), bytes, "{}", path.display());
        assert_eq!(
            std::fs::metadata(&path).unwrap().ino(),
            *ino,
            "the second run renamed {}",
            path.display()
        );
    }
}

/// `homma surface <args>` over a manifest holding `extra` after the smallest
/// one.
fn surface(extra: &str, args: &[&str]) -> std::process::Output {
    let d = tempfile::tempdir().unwrap();
    let manifest = d.path().join("homma.toml");
    std::fs::write(&manifest, support::minimal_config_toml() + extra).unwrap();
    support::bin()
        .arg("--config")
        .arg(&manifest)
        .arg("surface")
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn guarded_prints_the_host_version_and_every_entry_and_every_added_one() {
    let out = surface("\n[surface]\nguarded = [[\"myTool\", \"grants\"]]\n", &[
        "guarded",
    ]);
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let version: toml::Table = toml::from_str(GUARDED).unwrap();
    let version = version["host_version"].as_str().unwrap();
    assert!(
        lines[0].contains(version),
        "the first line names the host version: {text}"
    );
    let mut entries: Vec<String> = Guarded::shipped()
        .entries()
        .iter()
        .map(|e| e.as_slice().join("."))
        .collect();
    entries.push("myTool.grants".into());
    assert_eq!(
        lines[1 .. lines.len() - 1],
        entries.iter().map(String::as_str).collect::<Vec<_>>()[..]
    );
    assert_eq!(
        lines[lines.len() - 1],
        "every setting under env is refused, since a variable is a row of its own form",
        "the refusal under `env` is printed with the list: {text}"
    );
}

#[test]
fn a_write_with_no_binding_takes_away_every_key_the_records_hold_and_nothing_else() {
    let d = support::surface::present();
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    let own = serde_json::json!({
        "ownKey": 1,
        "view": { "other": "kept" },
        "env": { "OWN_VARIABLE": "kept" },
        "hooks": { "Stop": [{ "hooks": [{ "type": "command", "command": "/elsewhere/own" }] }] }
    });
    let user_file = config(d.path()).join("settings.json");
    let local_file = d.path().join(".claude/settings.local.json");
    for file in [&user_file, &local_file] {
        let mut held: serde_json::Value =
            serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
        for (k, v) in own.as_object().unwrap() {
            match (held.get_mut(k), v) {
                (Some(serde_json::Value::Object(at)), serde_json::Value::Object(add)) => {
                    at.extend(add.clone());
                },
                _ => held[k] = v.clone(),
            }
        }
        std::fs::write(file, serde_json::to_string_pretty(&held).unwrap()).unwrap();
    }
    std::fs::remove_file(support::seats::record_path(d.path())).unwrap();
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    for file in [&user_file, &local_file] {
        let held: serde_json::Value =
            serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
        assert_eq!(held, own, "{}", file.display());
    }
    for record in [
        config(d.path()).join("homma/written.toml"),
        d.path().join(".git/homma/written.toml"),
    ] {
        let held: toml::Table = toml::from_str(&std::fs::read_to_string(&record).unwrap()).unwrap();
        assert_eq!(
            held.get("keys")
                .and_then(toml::Value::as_array)
                .map(Vec::len),
            Some(0),
            "{}",
            record.display()
        );
    }
}
