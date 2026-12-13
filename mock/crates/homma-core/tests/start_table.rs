//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `[start]` is read with the manifest's other tables, and a refusal of it refuses the manifest.

use homma_core::Config;

const MANIFEST: &str = r#"
[workspace]
name = "glade-root"

[session]
role_var = "GLADE_ROLE"

[surface]
blessing = "blessed"

[start]
source_field = "source"
prompt_field = "prompt"
role_field = "role"
sources = ["startup", "resume"]
binds = ["startup"]
kept_lines = 12
"#;

#[test]
fn a_start_table_is_read_with_the_manifests_other_tables() {
    let cfg = Config::parse(MANIFEST).unwrap();
    assert_eq!(cfg.session.role_var.as_deref(), Some("GLADE_ROLE"));
    assert_eq!(cfg.surface.blessing.as_deref(), Some("blessed"));
    assert_eq!(cfg.start.source_field.as_deref(), Some("source"));
    assert_eq!(cfg.start.prompt_field.as_deref(), Some("prompt"));
    assert_eq!(cfg.start.role_field.as_deref(), Some("role"));
    assert_eq!(cfg.start.kept_lines, Some(12));
    assert_eq!(
        cfg.start.binds.as_deref(),
        Some(&["startup".to_string()][..])
    );
}

#[test]
fn a_manifest_with_no_start_table_holds_the_table_with_no_key_set() {
    let cfg = Config::parse("[workspace]\nname = \"glade-root\"\n").unwrap();
    assert_eq!(cfg.start, homma_api::StartConfig::default());
}

#[test]
fn a_binds_word_the_sources_do_not_list_refuses_the_manifest_naming_the_word() {
    let text = MANIFEST.replace("binds = [\"startup\"]", "binds = [\"startup\", \"clear\"]");
    let err = homma_core::resolve::chain(&Config::parse(&text).unwrap_err());
    assert!(err.contains("clear"), "{err}");
    assert!(err.contains("[start] binds"), "{err}");
}

#[test]
fn a_reach_of_zero_seconds_refuses_the_manifest_naming_the_key_and_one_above_zero_reads() {
    // Mutation: a `[start]` table read without the refusal reads the zero.
    let text = MANIFEST.replace("kept_lines = 12", "reach_seconds = 0");
    let err = homma_core::resolve::chain(&Config::parse(&text).unwrap_err());
    assert!(err.contains("[start] reach_seconds"), "{err}");
    let ok = MANIFEST.replace("kept_lines = 12", "reach_seconds = 5");
    assert_eq!(Config::parse(&ok).unwrap().start.reach_seconds, Some(5));
}

#[test]
fn a_check_bound_of_zero_seconds_refuses_the_manifest_naming_the_key_and_one_above_zero_reads() {
    // Mutation: a `[start]` table whose check bound is read without the refusal reads the zero.
    let text = MANIFEST.replace("kept_lines = 12", "check_seconds = 0");
    let err = homma_core::resolve::chain(&Config::parse(&text).unwrap_err());
    assert!(err.contains("[start] check_seconds"), "{err}");
    let ok = MANIFEST.replace("kept_lines = 12", "check_seconds = 5");
    assert_eq!(Config::parse(&ok).unwrap().start.check_seconds, Some(5));
}

#[test]
fn a_file_budget_of_zero_seconds_refuses_the_manifest_naming_the_key_and_one_above_zero_reads() {
    // Mutation: a `[start]` table whose file budget is read without the refusal reads the zero.
    let text = MANIFEST.replace("kept_lines = 12", "file_seconds = 0");
    let err = homma_core::resolve::chain(&Config::parse(&text).unwrap_err());
    assert!(err.contains("[start] file_seconds"), "{err}");
    let ok = MANIFEST.replace("kept_lines = 12", "file_seconds = 5");
    assert_eq!(Config::parse(&ok).unwrap().start.file_seconds, Some(5));
}

#[test]
fn a_session_field_of_start_is_read_with_the_manifest_and_none_where_unwritten() {
    // Mutation: a key the `[start]` table does not carry is refused as one it does not know, so the
    // parse fails; one read into another field fails the second assertion.
    let text = MANIFEST.replace("kept_lines = 12", "session_field = \"session_id\"");
    let cfg = Config::parse(&text).unwrap();
    assert_eq!(cfg.start.session_field.as_deref(), Some("session_id"));
    assert_eq!(cfg.start.source_field.as_deref(), Some("source"));
    assert_eq!(Config::parse(MANIFEST).unwrap().start.session_field, None);
}

#[test]
fn a_key_of_start_the_manifest_does_not_know_refuses_it_naming_the_key() {
    let text = MANIFEST.replace("kept_lines = 12", "kept_line = 12");
    let err = homma_core::resolve::chain(&Config::parse(&text).unwrap_err());
    assert!(err.contains("kept_line"), "{err}");
}
