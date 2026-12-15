//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The engine's manifest: its dev-dependencies are those of every platform, and the one a test
//! needs on unix alone sits under the target table by itself, so a header put in the middle of the
//! list does not move the entries after it under it.

fn manifest() -> toml::Table {
    toml::from_str(include_str!("../Cargo.toml")).unwrap()
}

fn names(table: &toml::Table, path: &[&str]) -> Vec<String> {
    let mut at = table;
    for key in path {
        at = at.get(*key).and_then(toml::Value::as_table).unwrap();
    }
    at.keys().cloned().collect()
}

#[test]
fn the_dev_dependencies_every_platform_builds_are_not_under_the_unix_table() {
    let m = manifest();
    let all = names(&m, &["dev-dependencies"]);
    for name in ["assert_cmd", "predicates", "homma-fixture", "rusqlite", "homma"] {
        assert!(
            all.iter().any(|n| n == name),
            "`{name}` is a dev-dependency of every platform: {all:?}"
        );
    }
}

#[test]
fn the_unix_dev_dependencies_are_the_pseudo_terminal_alone() {
    let m = manifest();
    let unix = names(&m, &["target", "cfg(unix)", "dev-dependencies"]);
    assert_eq!(unix, ["rustix"]);
}
