//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `[start]`: the keys a start reads, each optional, and the one refusal made where the table is read.

use homma_api::StartConfig;

const EVERY_KEY: &str = r#"
source_field = "source"
prompt_field = "prompt"
role_field = "role"
sources = ["startup", "resume", "clear"]
binds = ["startup", "clear"]
host_version = ["host", "--version"]
file = ["file-a-miss"]
ask_seconds = 20
kept_lines = 40
reach_seconds = 90
attach = "attach it by the host's own way"
"#;

fn table(text: &str) -> Result<StartConfig, toml::de::Error> {
    toml::from_str(text)
}

fn words(items: &[&str]) -> Option<Vec<String>> {
    Some(items.iter().map(|s| (*s).to_string()).collect())
}

#[test]
fn a_start_table_reads_every_key_the_design_names() {
    let t = table(EVERY_KEY).unwrap();
    assert_eq!(t.source_field.as_deref(), Some("source"));
    assert_eq!(t.prompt_field.as_deref(), Some("prompt"));
    assert_eq!(t.role_field.as_deref(), Some("role"));
    assert_eq!(t.sources, words(&["startup", "resume", "clear"]));
    assert_eq!(t.binds, words(&["startup", "clear"]));
    assert_eq!(t.host_version, words(&["host", "--version"]));
    assert_eq!(t.file, words(&["file-a-miss"]));
    assert_eq!(t.ask_seconds, Some(20));
    assert_eq!(t.kept_lines, Some(40));
    assert_eq!(t.reach_seconds, Some(90));
    assert_eq!(t.attach.as_deref(), Some("attach it by the host's own way"));
}

#[test]
fn a_reach_of_zero_seconds_is_refused_naming_the_key() {
    // Mutation: a key read as it is written reads zero, which would end every reach before it
    // began.
    let err = table("reach_seconds = 0\n").unwrap_err();
    let line = err.message().to_string();
    assert!(line.contains("`[start] reach_seconds`"), "{line}");
    assert!(!line.contains('\n'), "one line: {line:?}");
    // The control: a whole number above zero reads, and the key left out reads as none.
    assert_eq!(table("reach_seconds = 1\n").unwrap().reach_seconds, Some(1));
    assert_eq!(table("").unwrap().reach_seconds, None);
    assert!(table("reach_seconds = -5\n").is_err());
}

#[test]
fn a_start_table_with_no_key_set_holds_none_of_them() {
    let t = table("").unwrap();
    assert_eq!(t.source_field, None);
    assert_eq!(t.prompt_field, None);
    assert_eq!(t.role_field, None);
    assert_eq!(t.sources, None);
    assert_eq!(t.binds, None);
    assert_eq!(t.host_version, None);
    assert_eq!(t.file, None);
    assert_eq!(t.ask_seconds, None);
    assert_eq!(t.kept_lines, None);
    assert_eq!(t.reach_seconds, None);
    assert_eq!(t.attach, None);
    assert_eq!(t, StartConfig::default());
}

// Mutation: a key read into the wrong field, or an accessor that ignores the key, fails the first
// two assertions; an accessor with no name for an unset key, or one with a different name than the
// host's, fails the last two.
#[test]
fn the_variable_keys_read_and_each_names_the_hosts_variable_where_unset() {
    let set = table("session_variable = \"GLADE_SESSION\"\nproject_variable = \"GLADE_PROJECT\"\n")
        .unwrap();
    assert_eq!(set.session_variable(), "GLADE_SESSION");
    assert_eq!(set.project_variable(), "GLADE_PROJECT");
    // The keys read as none where unset, as every key of the table does, and name the host's
    // variables through the accessors.
    let unset = table("").unwrap();
    assert_eq!(unset.session_variable, None);
    assert_eq!(unset.project_variable, None);
    assert_eq!(unset.session_variable(), "CLAUDE_CODE_SESSION_ID");
    assert_eq!(unset.project_variable(), "CLAUDE_PROJECT_DIR");
}

#[test]
fn a_variable_no_program_can_be_handed_is_refused_naming_its_key() {
    // Mutation: either key left out of the check, or any one of the three names let through.
    for key in ["session_variable", "project_variable"] {
        for name in ["", "A=B", "=", "A\\u0000B"] {
            let err = table(&format!("{key} = \"{name}\"\n")).unwrap_err();
            assert!(err.to_string().contains(key), "{key} {name:?}: {err}");
        }
        // The control: a name with nothing of these reads.
        assert!(table(&format!("{key} = \"GLADE\"\n")).is_ok());
    }
}

#[test]
fn a_start_table_refuses_a_key_it_does_not_know_naming_it() {
    // `rows` among them: no key says where registry rows lie. `source_fields` is one letter from a key.
    for key in ["rows", "source_fields", "bind", "ask"] {
        let err = table(&format!("{key} = \"x\"\n")).unwrap_err();
        assert!(err.to_string().contains(key), "{key}: {err}");
    }
    // The control: a key it knows reads.
    assert!(table("attach = \"x\"\n").is_ok());
}

#[test]
fn a_binds_word_the_sources_do_not_list_is_refused_naming_the_word() {
    let err = table("sources = [\"startup\"]\nbinds = [\"startup\", \"resume\"]\n").unwrap_err();
    let line = err.message().to_string();
    assert!(line.contains("resume"), "{line}");
    assert!(
        !line.contains("startup"),
        "names the word and not the ones it lists: {line}"
    );
    assert!(!line.contains('\n'), "one line: {line:?}");
}

#[test]
fn a_binds_word_is_read_where_sources_lists_it_and_where_sources_is_unset() {
    let listed = table("sources = [\"startup\", \"resume\"]\nbinds = [\"resume\"]\n").unwrap();
    assert_eq!(listed.binds, words(&["resume"]));
    // With the key unset a source is taken as given, so no `binds` word is refused.
    let unset = table("binds = [\"anything\"]\n").unwrap();
    assert_eq!(unset.binds, words(&["anything"]));
    // A `sources` that is set and empty lists nothing, so a `binds` word is refused.
    let err = table("sources = []\nbinds = [\"startup\"]\n").unwrap_err();
    assert!(err.message().contains("startup"), "{err}");
}

#[test]
fn a_start_key_of_the_wrong_type_is_refused() {
    for text in [
        "sources = \"startup\"\n",
        "ask_seconds = \"twenty\"\n",
        "kept_lines = -1\n",
        "host_version = \"host --version\"\n",
    ] {
        assert!(table(text).is_err(), "{text}");
    }
}
