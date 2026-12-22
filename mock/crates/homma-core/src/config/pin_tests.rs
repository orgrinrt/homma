//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital

//! The words said of an unread entry, by the pin the launcher library reads from the manifest and
//! its layers, and the manifest type that accepts the pin keys and the table of built files and
//! reads none of them.

use std::path::Path;

use crate::config::{Config, ConfigError};

const TABLES: &str = "[workspace]\nname = \"w\"\n[later]\nx = 1\n";

const ROW: &str = "[homma_built.x86_64-unknown-linux-gnu]\nrev = \
                   \"0123456789abcdef0123456789abcdef01234567\"\nurl = \
                   \"https://example.invalid/homma\"\nsha256 = \
                   \"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\"\n";

/// A directory holding the manifest, `pins` its top-level lines, and `homma.local.toml` where
/// `local` is given, with the config loaded from the manifest's path.
fn loaded(dir: &Path, pins: &str, local: Option<&str>) -> Config {
    std::fs::write(dir.join("homma.toml"), format!("{pins}{TABLES}")).unwrap();
    if let Some(local) = local {
        std::fs::write(dir.join("homma.local.toml"), local).unwrap();
    }
    Config::from_path(&dir.join("homma.toml")).expect("the manifest loads")
}

/// The words said of an unread entry, which only a target with the launcher library says.
#[cfg(unix)]
fn said(pins: &str, local: Option<&str>) -> String {
    let dir = tempfile::tempdir().unwrap();
    loaded(dir.path(), pins, local)
        .unread_note()
        .expect("an unread entry is said")
}

#[cfg(unix)]
#[test]
fn a_branch_or_a_range_is_moved_by_pin_update_and_a_tag_or_a_version_by_engine_pin() {
    let branch = said("homma_branch = \"dev\"\n", None);
    assert!(branch.contains("the branch `dev`"), "{branch}");
    assert!(branch.contains("`homma pin update`"), "{branch}");
    assert!(!branch.contains("`homma engine pin`"), "{branch}");

    let range = said("homma_version = \"^0.4\"\n", None);
    assert!(range.contains("the range `^0.4`"), "{range}");
    assert!(range.contains("`homma pin update`"), "{range}");
    assert!(!range.contains("`homma engine pin`"), "{range}");

    let tag = said("homma_tag = \"0.4.0\"\n", None);
    assert!(tag.contains("`homma_tag = \"0.4.0\"`"), "{tag}");
    assert!(tag.contains("`homma engine pin`"), "{tag}");
    assert!(!tag.contains("`homma pin update`"), "{tag}");

    let version = said("homma_version = \"0.4.0\"\n", None);
    assert!(version.contains("`homma_version = \"0.4.0\"`"), "{version}");
    assert!(version.contains("`homma engine pin`"), "{version}");
    assert!(!version.contains("`homma pin update`"), "{version}");
}

#[cfg(unix)]
#[test]
fn a_revision_is_moved_by_neither_verb_and_no_pin_says_none_is_set() {
    let rev = said("homma_rev = \"abc1234\"\n", None);
    assert!(rev.contains("`homma_rev = \"abc1234\"`"), "{rev}");
    assert!(!rev.contains("`homma pin update`"), "{rev}");
    assert!(!rev.contains("`homma engine pin`"), "{rev}");

    let none = said("", None);
    assert!(none.contains("pins no engine"), "{none}");
    assert!(!none.contains("`homma pin update`"), "{none}");
    // Failing control: a pin of any form is not read as none.
    assert!(!rev.contains("pins no engine"));
}

#[cfg(unix)]
#[test]
fn a_pin_of_the_local_file_over_the_manifests_is_the_one_named() {
    let over = said("homma_tag = \"0.4.0\"\n", Some("homma_tag = \"0.5.0\"\n"));
    assert!(over.contains("`homma_tag = \"0.5.0\"`"), "{over}");
    assert!(!over.contains("0.4.0"), "{over}");

    // a pin the manifest does not hold at all, held by the local file alone
    let alone = said("", Some("homma_branch = \"dev\"\n"));
    assert!(alone.contains("the branch `dev`"), "{alone}");
    assert!(!alone.contains("pins no engine"), "{alone}");

    // Failing control: without the local file the manifest's own is named.
    let base = said("homma_tag = \"0.4.0\"\n", None);
    assert!(base.contains("`homma_tag = \"0.4.0\"`"), "{base}");
}

#[cfg(unix)]
#[test]
fn the_form_named_is_the_one_the_launcher_reads_when_a_manifest_holds_several() {
    // `Header::of_keys` takes a revision before a tag, a tag before a branch, a branch before a
    // version, each key from the highest layer holding it, whatever layer the form is in.
    let tag_over_branch = said("homma_tag = \"0.4.0\"\n", Some("homma_branch = \"dev\"\n"));
    assert!(
        tag_over_branch.contains("`homma_tag = \"0.4.0\"`"),
        "{tag_over_branch}"
    );
    assert!(!tag_over_branch.contains("the branch"), "{tag_over_branch}");

    let rev_over_tag = said("homma_tag = \"0.4.0\"\nhomma_rev = \"abc1234\"\n", None);
    assert!(
        rev_over_tag.contains("`homma_rev = \"abc1234\"`"),
        "{rev_over_tag}"
    );
    assert!(!rev_over_tag.contains("homma_tag"), "{rev_over_tag}");
}

#[cfg(unix)]
#[test]
fn a_manifest_the_launcher_library_refuses_names_no_pin_form() {
    let refused = said("homma_branch = \"dev\"\n", Some("this is = not [ toml\n"));
    assert!(
        refused.contains("Move the manifest's engine pin"),
        "{refused}"
    );
    assert!(!refused.contains("the branch"), "{refused}");
    // Failing control: the same manifest with a local file that reads names its pin.
    let read = said("homma_branch = \"dev\"\n", Some("homma_tag = \"0.4.0\"\n"));
    assert!(read.contains("homma_tag"), "{read}");
}

#[test]
fn a_config_built_from_a_string_names_no_pin_form() {
    let cfg = Config::parse(&format!("homma_branch = \"dev\"\n{TABLES}")).unwrap();
    let said = cfg.unread_note().expect("an unread entry is said");
    assert!(said.contains("Move the manifest's engine pin"), "{said}");
    assert!(!said.contains("the branch"), "{said}");
}

#[cfg(not(unix))]
#[test]
fn where_the_launcher_library_does_not_build_no_pin_form_is_named() {
    let dir = tempfile::tempdir().unwrap();
    let said = loaded(dir.path(), "homma_branch = \"dev\"\n", None)
        .unread_note()
        .expect("an unread entry is said");
    assert!(said.contains("Move the manifest's engine pin"), "{said}");
    assert!(!said.contains("the branch"), "{said}");
}

#[test]
fn the_table_of_built_files_is_accepted_beside_each_pin_form_and_read_by_nothing() {
    for pin in [
        "homma_version = \"0.4.0\"\n",
        "homma_version = \"^0.4\"\n",
        "homma_tag = \"0.4.0\"\n",
        "homma_rev = \"0123456789abcdef0123456789abcdef01234567\"\n",
        "homma_branch = \"dev\"\n",
        "",
    ] {
        let text = format!("{pin}[workspace]\nname = \"w\"\n{ROW}");
        let cfg = Config::parse(&text)
            .unwrap_or_else(|e| panic!("the engine refuses the table beside `{pin}`: {e}"));
        assert!(cfg.unread.is_empty(), "{pin}: {:?}", cfg.unread);
        assert!(cfg.homma_built.is_some(), "{pin}");
    }
}

#[test]
fn a_misspelt_table_of_built_files_is_refused() {
    let text = format!(
        "[workspace]\nname = \"w\"\n{}",
        ROW.replace("homma_built", "homma_bulit")
    );
    let Err(ConfigError::Parse(e)) = Config::parse(&text) else {
        panic!("a misspelt `homma_bulit` was taken");
    };
    assert!(e.to_string().contains("homma_bulit"), "{e}");
    // Failing control: the same text spelt right is read.
    assert!(Config::parse(&format!("[workspace]\nname = \"w\"\n{ROW}")).is_ok());
}
