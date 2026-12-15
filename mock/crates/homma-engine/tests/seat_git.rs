//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat bind` run with the variables git hands a hook of another
//! repository: it binds the clone it names and reads nothing of the other.

mod support;

use support::seats::{VAR, content, put, record, run_git, text};

#[test]
fn bind_with_another_repository_s_variables_set_binds_the_clone_it_names() {
    let ours = content(Some("coordinator"));
    let other = content(Some("coordinator"));
    // The other repository stages a row file its head does not hold, which
    // its head check would refuse.
    put(
        other.path(),
        "registry/more.toml",
        "[[seat_class]]\nid = \"more\"\n",
    );
    run_git(other.path(), &["add", "registry/more.toml"]);
    let other_git = other.path().join(".git");
    let out = support::bin()
        .arg("--config")
        .arg(ours.path().join("homma.toml"))
        .args(["seat", "bind"])
        .env_remove(VAR)
        .env("CLAUDE_CONFIG_DIR", ours.path().join("host-config"))
        .env("GIT_DIR", &other_git)
        .env("GIT_WORK_TREE", other.path())
        .env("GIT_INDEX_FILE", other_git.join("index"))
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", text(&out));
    let r: toml::Table = record(ours.path())
        .expect("a record of the clone named")
        .parse()
        .unwrap();
    assert_eq!(r["seat"].as_str(), Some("coord"));
    assert_eq!(record(other.path()), None, "nothing written to the other");
}
