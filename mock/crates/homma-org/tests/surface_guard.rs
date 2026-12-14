//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The guard: every entry of homma's guarded list, and an entry a workspace
//! adds, refuses a row under it by its levels, compared exactly, and a
//! variable by its name; a row beside each passes. The list is a data file of
//! homma's naming the host version it was taken at.

use std::fs;
use std::path::Path;

use homma_api::SurfaceConfig;
use homma_org::seats::{self, Content, Rows};
use homma_org::surface_keys::{GUARDED, Guarded, refused_by};

/// The guarded list's data file, read as its text is written and not through
/// homma's code: its host version, its settings and its variables.
fn data() -> (String, Vec<Vec<String>>, Vec<String>) {
    let t: toml::Table = toml::from_str(GUARDED).unwrap();
    let version = t["host_version"].as_str().unwrap().to_string();
    let settings = t["settings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            e.as_array()
                .unwrap()
                .iter()
                .map(|l| l.as_str().unwrap().to_string())
                .collect()
        })
        .collect();
    let variables = t["variables"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    (version, settings, variables)
}

/// A `surface_key` row `probe` of `form` at `levels`.
fn row(form: &str, levels: &[String]) -> String {
    let key: Vec<String> = levels.iter().map(|l| format!("\"{l}\"")).collect();
    format!(
        "[[surface_key]]\nid = \"probe\"\nkey = [{}]\nform = \"{form}\"\nnumber = 1\n",
        key.join(", ")
    )
}

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// The rows of one key row of `form` at `levels`.
fn rows(form: &str, levels: &[String]) -> Rows {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "registry/keys.toml", &row(form, levels));
    seats::load(&Content::new(d.path(), Vec::new())).unwrap()
}

/// The guard's lines over one key row of `form` at `levels`.
fn lines(guarded: &Guarded, form: &str, levels: &[String]) -> Vec<String> {
    refused_by(guarded, &rows(form, levels))
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// The one line of the row at `levels` refused under `entry`.
fn refused_under(guarded: &Guarded, form: &str, levels: &[String], entry: &[String]) {
    let got = lines(guarded, form, levels);
    let want = format!(
        "refused {} (registry/keys.toml:1): it lies under {}; an allow line for a verb or a change \
         blessed by hand writes there, a surface row does not",
        levels.join("."),
        entry.join(".")
    );
    assert_eq!(got, [want], "{levels:?} under {entry:?}");
}

/// `levels` with its last level widened, so it lies beside and not under.
fn beside(levels: &[String]) -> Vec<String> {
    let mut b = levels.to_vec();
    let last = b.last_mut().unwrap();
    last.push_str("Beside");
    b
}

#[test]
fn the_guarded_list_names_its_host_version_and_holds_settings_and_variables() {
    let (version, settings, variables) = data();
    assert!(!version.is_empty());
    assert_eq!(Guarded::shipped().host_version(), version);
    assert!(settings.iter().any(|e| e == &["permissions"]));
    assert!(settings.iter().any(|e| e == &["hooks"]));
    assert!(variables.iter().any(|v| v == "ANTHROPIC_API_KEY"));
    let mut entries: Vec<Vec<String>> = Guarded::shipped()
        .entries()
        .iter()
        .map(|e| e.as_slice().to_vec())
        .collect();
    let mut expected = settings;
    expected.extend(variables.into_iter().map(|v| vec![v]));
    entries.sort();
    expected.sort();
    assert_eq!(entries, expected, "the guard holds the data file's entries");
}

#[test]
fn every_setting_entry_refuses_a_row_at_it_and_under_it_and_passes_one_beside_it() {
    let guarded = Guarded::shipped();
    let (_, settings, _) = data();
    for entry in &settings {
        refused_under(guarded, "setting", entry, entry);
        let mut under = entry.clone();
        under.push("deeper".into());
        refused_under(guarded, "setting", &under, entry);
        assert_eq!(
            lines(guarded, "setting", &beside(entry)),
            Vec::<String>::new(),
            "beside {entry:?}"
        );
    }
}

#[test]
fn every_variable_entry_refuses_a_variable_of_its_exact_name_only() {
    let guarded = Guarded::shipped();
    let (_, _, variables) = data();
    for v in &variables {
        let name = vec![v.clone()];
        refused_under(guarded, "variable", &name, &name);
        assert_eq!(
            lines(guarded, "variable", &beside(&name)),
            Vec::<String>::new(),
            "beside {v}"
        );
        let lower = vec![v.to_lowercase()];
        assert_eq!(
            lines(guarded, "variable", &lower),
            Vec::<String>::new(),
            "compared exactly: {v}"
        );
    }
}

#[test]
fn an_added_entry_refuses_a_row_under_it_and_takes_no_entry_away() {
    let surface: SurfaceConfig = toml::from_str("guarded = [[\"myTool\", \"grants\"]]\n").unwrap();
    let guarded = Guarded::shipped().with_added(&surface.guarded);
    let entry = &vec!["myTool".to_string(), "grants".to_string()];
    refused_under(&guarded, "setting", entry, entry);
    let mut under = entry.clone();
    under.push("x".into());
    refused_under(&guarded, "setting", &under, entry);
    assert!(lines(&guarded, "setting", &["myTool".to_string()]).is_empty());
    assert!(lines(&guarded, "setting", &beside(entry)).is_empty());
    assert_eq!(
        guarded.entries().len(),
        Guarded::shipped().entries().len() + 1
    );
    let permissions = vec!["permissions".to_string()];
    refused_under(&guarded, "setting", &permissions, &permissions);
}

#[test]
fn a_row_the_guard_passes_is_given_to_the_writer_with_its_levels() {
    let levels = vec!["effortLevel".to_string()];
    let rows = rows("setting", &levels);
    let key = &rows.keys()["probe"];
    let writable = Guarded::shipped().pass(key).expect("passed");
    assert_eq!(writable.levels().as_slice(), levels.as_slice());
}

/// `levels` under the `env` of a settings file.
fn in_env(levels: &[String]) -> Vec<String> {
    let mut at = vec!["env".to_string()];
    at.extend(levels.iter().cloned());
    at
}

#[test]
fn a_setting_under_env_naming_a_guarded_variable_is_refused() {
    let guarded = Guarded::shipped();
    let (_, _, variables) = data();
    let env = vec!["env".to_string()];
    for v in &variables {
        let at = in_env(std::slice::from_ref(v));
        refused_under(guarded, "setting", &at, &env);
        let mut deeper = at.clone();
        deeper.push("deeper".into());
        refused_under(guarded, "setting", &deeper, &env);
    }
    refused_under(guarded, "setting", &env, &env);
}

#[test]
fn every_setting_under_env_lies_under_env_whatever_it_names_and_a_variable_row_beside_it_passes() {
    let guarded = Guarded::shipped();
    let env = vec!["env".to_string()];
    let (_, settings, variables) = data();
    // No entry of homma's list names `env`: the refusal is the guard's own.
    assert!(!settings.iter().any(|e| e.first() == Some(&env[0])));
    assert!(!variables.contains(&env[0]));
    for at in [
        vec!["env".to_string()],
        in_env(&["FIXTURE_NOBODY_S".to_string()]),
        in_env(&["fixture.dotted".to_string(), "deeper".to_string()]),
    ] {
        refused_under(guarded, "setting", &at, &env);
    }
    let added: SurfaceConfig = toml::from_str("guarded = [[\"myTool\"]]\n").unwrap();
    refused_under(
        &guarded.with_added(&added.guarded),
        "setting",
        &in_env(&["FIXTURE_NOBODY_S".to_string()]),
        &env,
    );
    for beside in [&["envelope"][..], &["environment", "env"], &["FIXTURE_NOBODY_S"]] {
        let beside: Vec<String> = beside.iter().map(ToString::to_string).collect();
        assert_eq!(
            lines(guarded, "setting", &beside),
            Vec::<String>::new(),
            "{beside:?}"
        );
    }
    assert_eq!(
        lines(guarded, "variable", &["FIXTURE_NOBODY_S".to_string()]),
        Vec::<String>::new()
    );
}

#[test]
fn a_setting_under_env_beside_a_variable_row_of_that_name_is_refused() {
    let d = tempfile::tempdir().unwrap();
    put(
        d.path(),
        "registry/keys.toml",
        "[[surface_key]]\nid = \"own\"\nkey = [\"MY_OWN\"]\nform = \"variable\"\ntext = \
         \"a\"\n\n[[surface_key]]\nid = \"probe\"\nkey = [\"env\", \"MY_OWN\"]\nform = \
         \"setting\"\ntext = \"b\"\n",
    );
    let rows = seats::load(&Content::new(d.path(), Vec::new())).unwrap();
    let got: Vec<String> = refused_by(Guarded::shipped(), &rows)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(got, [
        "refused env.MY_OWN (registry/keys.toml:7): it lies under env; an allow line for a verb \
          or a change blessed by hand writes there, a surface row does not"
    ]);
    assert!(Guarded::shipped().pass(&rows.keys()["own"]).is_ok());
}
