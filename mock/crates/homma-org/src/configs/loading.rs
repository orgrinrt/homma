//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Tests for what the shared-configs directory loads, and what it refuses.
//!
//! Separate from the comparison tests beside them because they answer a
//! different question: those ask what a repo owes given a set of templates,
//! and these ask which templates there are at all. Everything here refuses
//! rather than deciding, which is the point: a directory that cannot be read
//! unambiguously must say so instead of quietly loading fewer templates than
//! somebody put there.

use super::tests::Fixture;
use super::*;

#[test]
fn the_readme_beside_the_templates_is_not_one() {
    let f = Fixture::new(&[
        ("", "README.md", "# the configs\n"),
        ("rust_required", "README.md", "# the rust ones\n"),
        ("rust_required", "deny.toml", "x\n"),
    ]);
    let names: Vec<_> = f
        .shared()
        .templates
        .into_iter()
        .map(|t| t.file_name)
        .collect();
    assert_eq!(names, vec!["deny.toml".to_string()]);
}

#[test]
fn a_directory_naming_an_unknown_ecosystem_is_refused_at_load() {
    // Not skipped and not treated as untagged. A tag directory somebody spelled
    // wrong would otherwise turn a required config into a silently unplaced
    // one, which is the failure this whole directory exists to prevent.
    let f = Fixture::new(&[("ruby_required", "gemfile", "a\n")]);
    assert!(matches!(
        Shared::read(&f.ws),
        Err(TemplateError::BadTag(..))
    ));
}

#[test]
fn a_directory_is_refused_where_the_workspace_has_no_row_for_it() {
    // Mutation: a name read without the file of the rows, so a workspace that
    // declares nothing is compared as if it did.
    let f = Fixture::new(&[("", ECOSYSTEMS_FILE, ""), ("rust_required", "deny.toml", "a\n")]);
    let Err(e @ TemplateError::BadTag(..)) = Shared::read(&f.ws) else {
        panic!("a directory with no row was read");
    };
    let line = e.to_string();
    assert!(line.contains("rust_required"), "{line}");
    assert!(line.contains(ECOSYSTEMS_FILE), "{line}");
    std::fs::remove_file(f.ws.join(CONFIGS_DIR).join(ECOSYSTEMS_FILE)).unwrap();
    assert!(matches!(
        Shared::read(&f.ws),
        Err(TemplateError::BadTag(..))
    ));
}

#[test]
fn the_rows_are_no_config_and_a_refused_one_refuses_the_load_by_its_file() {
    let f = Fixture::new(&[]);
    assert!(f.shared().is_empty(), "the rows were read as a config");
    let f = Fixture::new(&[("", ECOSYSTEMS_FILE, "[x]\nwithin = \"y\"\n")]);
    let Err(e @ TemplateError::BadRow(..)) = Shared::read(&f.ws) else {
        panic!("a row within nothing was read");
    };
    let line = e.to_string();
    assert!(line.contains(ECOSYSTEMS_FILE), "{line}");
    assert!(line.contains("`x` is within `y`"), "{line}");
}

#[test]
fn one_file_under_two_tag_directories_is_refused_at_load() {
    let f = Fixture::new(&[
        ("rust_required", "deny.toml", "a\n"),
        ("deno_suggested", "deny.toml", "b\n"),
    ]);
    assert!(matches!(
        Shared::read(&f.ws),
        Err(TemplateError::Conflict(..))
    ));
}

#[test]
fn a_file_of_a_set_and_of_a_narrower_one_loads_whichever_is_read_first() {
    // Mutation: the narrower set asked for in one order alone, so the load turns on the names of
    // the directories.
    for (wide, narrow) in [("rust_required", "rust_network_required"), ("rust", "rust_nightly")] {
        let f = Fixture::new(&[(wide, "deny.toml", "a\n"), (narrow, "deny.toml", "b\n")]);
        let bodies: Vec<_> = f.shared().templates.into_iter().map(|t| t.body).collect();
        assert_eq!(bodies.len(), 2, "{wide} and {narrow}");
    }
    // The controls: two parts of one set overlap with nothing to say which applies, and a
    // directory naming a set beside the narrower one is no part of the wider.
    for (one, other) in [
        ("rust_network", "rust_nightly"),
        ("rust", "rust_network+deno"),
        ("rust_network", "deno"),
    ] {
        let f = Fixture::new(&[(one, "deny.toml", "a\n"), (other, "deny.toml", "b\n")]);
        assert!(
            matches!(Shared::read(&f.ws), Err(TemplateError::Conflict(..))),
            "{one} and {other}"
        );
    }
}

#[test]
fn two_copies_neither_of_which_is_the_narrower_are_refused() {
    // Mutation: a variant asked for in one direction alone, so the copy of `b`
    // stands in for one whose directory names `c`, a part of `b`.
    let rows = "[a]\n[b]\nwithin = \"a\"\n[c]\nwithin = \"b\"\n";
    let load = |one: &str, other: &str| {
        let f = Fixture::new(&[
            ("", ECOSYSTEMS_FILE, rows),
            (one, "x.toml", "1\n"),
            (other, "x.toml", "2\n"),
        ]);
        Shared::read(&f.ws)
    };
    for (one, other) in [("a+c", "b"), ("a+b", "b"), ("a+b", "b_suggested"), ("b", "b_suggested")] {
        assert!(
            matches!(load(one, other), Err(TemplateError::Conflict(..))),
            "{one} and {other}"
        );
    }
    // The control: a part and a part of a part of one set are both narrower.
    assert!(load("a", "b+c").is_ok());
}

#[test]
fn a_tagged_file_conflicts_with_an_untagged_one_of_the_same_name() {
    let f = Fixture::new(&[("", "deny.toml", "a\n"), ("rust_required", "deny.toml", "b\n")]);
    assert!(matches!(
        Shared::read(&f.ws),
        Err(TemplateError::Conflict(..))
    ));
}

#[test]
fn one_directory_naming_an_ecosystem_twice_is_refused_at_load() {
    let f = Fixture::new(&[("rust_required+rust_suggested", "deny.toml", "a\n")]);
    assert!(matches!(
        Shared::read(&f.ws),
        Err(TemplateError::BadTag(..))
    ));
}

#[test]
fn a_missing_configs_directory_is_an_error_rather_than_an_empty_list() {
    // An empty list would make every repo pass, which is a check reporting
    // success because it could not run.
    let dir = tempfile::tempdir().unwrap();
    assert!(matches!(
        Shared::read(dir.path()),
        Err(TemplateError::Missing(_))
    ));
}

#[test]
fn a_well_formed_directory_loads_rather_than_refusing() {
    // The control on every refusal above. Without it, each of them would pass
    // against a loader that refused everything, and the suite would read as
    // careful while the mechanism was broken.
    let f = Fixture::new(&[
        ("rust_required", "deny.toml", "a\n"),
        ("deno_suggested", "deno-lint.json", "b\n"),
        ("any", "editorconfig", "c\n"),
        ("", "mystery.toml", "?\n"),
    ]);
    let loaded = Shared::read(&f.ws)
        .expect("a well-formed directory must load")
        .templates;
    let names: Vec<_> = loaded.iter().map(|t| t.file_name.as_str()).collect();
    assert_eq!(names, vec![
        "deno-lint.json",
        "deny.toml",
        "editorconfig",
        "mystery.toml"
    ]);
    // And the untagged one is carried rather than dropped, because it is
    // reported per repo rather than silently skipped here.
    let mystery = loaded
        .iter()
        .find(|t| t.file_name == "mystery.toml")
        .unwrap();
    assert!(mystery.tags.is_empty());
}

#[test]
fn the_shared_rustfmt_config_is_the_reason_the_nightly_set_exists() {
    // The hand check, kept and re-run rather than written down as a number. The
    // shared copy is not merely a config we happen to use on nightly: most of
    // what it sets does not exist on stable at all, so a stable repo given it
    // formats to the defaults and warns once per option while doing so. That is
    // a property of the file, and the only thing that knows which options are
    // unstable is rustfmt itself.
    //
    // Skipped where a stable rustfmt is not installed. The set's behaviour is
    // covered by the cases beside this one regardless; this is about the actual
    // file, and a machine without stable cannot ask it.
    let base = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../..")
        .join(CONFIGS_DIR);
    let Some(body) = ["rustfmt.toml", "rust_nightly_required/rustfmt.toml"]
        .iter()
        .find_map(|rel| std::fs::read(base.join(rel)).ok())
    else {
        return;
    };
    let probe = tempfile::tempdir().unwrap();
    std::fs::write(probe.path().join("rustfmt.toml"), &body).unwrap();
    std::fs::write(probe.path().join("x.rs"), "fn main() {}\n").unwrap();
    let Ok(out) = std::process::Command::new("rustfmt")
        .args(["+stable", "--check", "--edition", "2021", "x.rs"])
        .current_dir(probe.path())
        .output()
    else {
        return;
    };
    let complaints = String::from_utf8_lossy(&out.stderr);
    if complaints.contains("toolchain 'stable' is not installed")
        || complaints.contains("no such command")
    {
        return;
    }
    let unstable = complaints
        .lines()
        .filter(|l| l.contains("unstable features are only available in nightly"))
        .count();
    assert!(
        unstable >= 40,
        "only {unstable} of the shared rustfmt options are nightly-only, out of {}; if that is \
         real, a stable variant is now writable and the nightly set can go.\n{complaints}",
        String::from_utf8_lossy(&body)
            .lines()
            .filter(|l| !l.trim().is_empty() && !l.trim().starts_with('#'))
            .count()
    );
}
