//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface write` over a fixture of the present tables, an overlay,
//! a present writer's literals, hook rows of the user place, guarded lists and
//! the seat of one role, against the user settings file a present chain
//! would write for that role.

mod support;

use std::path::Path;

use support::seats::{put, run_git, seat, text};
use support::surface::{config, over};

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
