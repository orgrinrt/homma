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

/// The host's config directory of a run over `root`.
fn config(root: &Path) -> PathBuf {
    root.join("host-config")
}

/// `homma surface <args>` over the content repository at `root`, the host's
/// config directory under it.
fn over(root: &Path, args: &[&str]) -> std::process::Output {
    std::fs::create_dir_all(config(root)).unwrap();
    support::bin()
        .arg("--config")
        .arg(root.join("homma.toml"))
        .arg("surface")
        .args(args)
        .env("CLAUDE_CONFIG_DIR", config(root))
        .output()
        .unwrap()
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

/// The fixture of `tests/fixtures/surface/`: the rows of its tables, its
/// overlay and a present writer's literals, its hook rows of the user place,
/// its guarded lists, and the classes and the seat of the role `builder`.
const PRESENT: &[(&str, &str)] = &[
    ("homma.toml", include_str!("fixtures/surface/homma.toml")),
    (
        "registry/tables.toml",
        include_str!("fixtures/surface/registry/tables.toml"),
    ),
    (
        "registry/overlay.toml",
        include_str!("fixtures/surface/registry/overlay.toml"),
    ),
    (
        "registry/literals.toml",
        include_str!("fixtures/surface/registry/literals.toml"),
    ),
    (
        "registry/values.toml",
        include_str!("fixtures/surface/registry/values.toml"),
    ),
    (
        "registry/classes.toml",
        include_str!("fixtures/surface/registry/classes.toml"),
    ),
    (
        "lists/base.json",
        include_str!("fixtures/surface/lists/base.json"),
    ),
    (
        "lists/building.json",
        include_str!("fixtures/surface/lists/building.json"),
    ),
];

/// The user settings file the present chain wrote for the role `builder` on
/// an empty home, its workspace root written as `{root}`.
const CHAIN: &str = include_str!("fixtures/surface/chain/builder.json");

/// The four keys of the fixture each given by a class, with the literal the
/// present writer held for it, which the class's value differs from.
const BY_CLASS: [(&[&str], &str); 4] = [
    (&["effort"], r#""light""#),
    (&["voice", "tone"], r#""lively""#),
    (&["env", "FIXTURE_TURNS"], r#""20""#),
    (&["shownTools"], r#"["read"]"#),
];

/// The arrays of the user settings that are sets: the permission lines and
/// every list of the fixture's guarded lists that is one.
const SETS: [&[&str]; 3] =
    [&["permissions", "allow"], &["permissions", "deny"], &["enabledMcpjsonServers"]];

/// The fixture committed, with the role `builder` bound.
fn present() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    for (rel, text) in PRESENT {
        put(d.path(), rel, text);
    }
    run_git(d.path(), &["init", "-q"]);
    run_git(d.path(), &["add", "."]);
    run_git(d.path(), &["commit", "-q", "-m", "rows"]);
    let out = seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    d
}

/// The chain's file for the fixture at `root`, parsed.
fn chain(root: &Path) -> serde_json::Value {
    serde_json::from_str(&CHAIN.replace("{root}", &root.display().to_string())).unwrap()
}

/// The user settings a run over `root` wrote, parsed.
fn user(root: &Path) -> serde_json::Value {
    let path = config(root).join("settings.json");
    serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap()
}

/// Every path at which `got` and `want` differ, each printed with no value: a
/// set of `SETS` compared as a set, every other array by position.
fn differing(got: &serde_json::Value, want: &serde_json::Value) -> Vec<String> {
    let mut paths = Vec::new();
    differ(&mut Vec::new(), got, want, &mut paths);
    paths
}

fn differ(
    at: &mut Vec<String>,
    got: &serde_json::Value,
    want: &serde_json::Value,
    paths: &mut Vec<String>,
) {
    use serde_json::Value;
    match (got, want) {
        (Value::Object(g), Value::Object(w)) => {
            let keys: std::collections::BTreeSet<&String> = g.keys().chain(w.keys()).collect();
            for k in keys {
                at.push(k.clone());
                match (g.get(k), w.get(k)) {
                    (Some(g), Some(w)) => differ(at, g, w, paths),
                    _ => paths.push(at.join(".")),
                }
                at.pop();
            }
        },
        (Value::Array(g), Value::Array(w)) if SETS.iter().any(|s| *s == at.as_slice()) => {
            let set = |a: &Vec<Value>| -> std::collections::BTreeSet<String> {
                a.iter().map(Value::to_string).collect()
            };
            if set(g) != set(w) {
                paths.push(at.join("."));
            }
        },
        (Value::Array(g), Value::Array(w)) => {
            if g.len() != w.len() {
                paths.push(at.join("."));
                return;
            }
            for (i, (g, w)) in g.iter().zip(w).enumerate() {
                at.push(i.to_string());
                differ(at, g, w, paths);
                at.pop();
            }
        },
        (g, w) => {
            if g != w {
                paths.push(at.join("."));
            }
        },
    }
}

/// The value at `path` in `v`.
fn at<'a>(v: &'a serde_json::Value, path: &[&str]) -> &'a serde_json::Value {
    path.iter().fold(v, |v, k| &v[*k])
}

#[test]
fn the_comparison_names_each_differing_path_and_no_value() {
    let want = serde_json::json!({
        "permissions": { "allow": ["a", "b"] },
        "shownTools": ["a", "b"],
        "voice": { "tone": "SENTINEL_one" },
    });
    let got = serde_json::json!({
        "permissions": { "allow": ["b", "a"] },
        "shownTools": ["b", "a"],
        "voice": { "tone": "SENTINEL_two" },
        "extra": 1,
    });
    let paths = differing(&got, &want);
    assert_eq!(paths, [
        "extra",
        "shownTools.0",
        "shownTools.1",
        "voice.tone"
    ]);
    assert!(!format!("{paths:?}").contains("SENTINEL"));
}

#[test]
fn the_fixture_seat_of_a_role_is_equal_to_the_seat_the_present_chain_wrote() {
    let d = present();
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    let got = user(d.path());
    let want = chain(d.path());
    let paths = differing(&got, &want);
    assert!(paths.is_empty(), "the paths that differ: {paths:?}");
    for (path, literal) in BY_CLASS {
        let literal: serde_json::Value = serde_json::from_str(literal).unwrap();
        assert_eq!(at(&got, path), at(&want, path), "{path:?}");
        assert_ne!(
            at(&got, path),
            &literal,
            "{path:?} holds the writer's literal"
        );
    }
}

/// Keys the present chain wrote into a seat that no row of the fixture gives:
/// one at the top, one beside a row's key under its object, and a variable.
const CHAIN_ONLY: [(&[&str], &str); 3] = [
    (&["fixtureSeenTips"], "3"),
    (&["view", "zoom"], "2"),
    (&["env", "FIXTURE_LEGACY"], r#""1""#),
];

#[test]
fn a_seat_the_present_chain_wrote_is_written_over_to_the_generator_s_seat_with_its_own_keys_kept() {
    let d = present();
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    let mut want = user(d.path());

    std::fs::remove_dir_all(config(d.path())).unwrap();
    std::fs::create_dir_all(config(d.path())).unwrap();
    let mut wrote = chain(d.path());
    for (path, value) in CHAIN_ONLY {
        let value: serde_json::Value = serde_json::from_str(value).unwrap();
        set(&mut wrote, path, value.clone());
        set(&mut want, path, value);
    }
    std::fs::write(
        config(d.path()).join("settings.json"),
        serde_json::to_string_pretty(&wrote).unwrap(),
    )
    .unwrap();

    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    let got = user(d.path());
    assert_eq!(
        got,
        want,
        "the paths that differ: {:?}",
        differing(&got, &want)
    );
}

/// Set `value` at `path` in `v`.
fn set(v: &mut serde_json::Value, path: &[&str], value: serde_json::Value) {
    let (last, above) = path.split_last().unwrap();
    let mut at = v;
    for k in above {
        at = &mut at[*k];
    }
    at[*last] = value;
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
        lines[1 ..],
        entries.iter().map(String::as_str).collect::<Vec<_>>()[..]
    );
}
