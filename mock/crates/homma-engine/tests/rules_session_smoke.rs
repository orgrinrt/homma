//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma rules render` and `load` by the role the binding record names, a
//! command's `--role` over it, every card for a session no start bound, and the
//! report of what each kind of session loads naming the role rows there are.

use std::fs;
use std::path::Path;

mod support;

use support::{bin, git};

const MANIFEST: &str = include_str!("fixtures/seats/homma.toml");
const CLASSES: &str = include_str!("fixtures/seats/registry/classes.toml");
const SEATS: &str = include_str!("fixtures/seats/registry/seats.toml");
const VAR: &str = "HOMMA_SEAT_TEST_ROLE";

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn rule(name: &str, roles: &str) -> String {
    format!(
        "---\ntopics: [{name}]\nfires: \"when it fires\"\nkind: reflex\n{roles}---\n\n# \
         {name}\n\nThe card.\n"
    )
}

/// The fixture's content repository, committed, with a rule for each role and
/// one for every role.
fn content(roles_of_helps: &str) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "homma.toml", MANIFEST);
    put(d.path(), "registry/classes.toml", CLASSES);
    put(d.path(), "registry/seats.toml", SEATS);
    put(d.path(), ".gitignore", "homma.local.toml\n.claude/\n");
    put(
        d.path(),
        ".shared/rules/leads.md.tmpl",
        &rule("leads", "roles: [coordinator]\n"),
    );
    put(
        d.path(),
        ".shared/rules/helps.md.tmpl",
        &rule("helps", &format!("roles: [{roles_of_helps}]\n")),
    );
    put(
        d.path(),
        ".shared/rules/everyone.md.tmpl",
        &rule("everyone", ""),
    );
    for args in [&["init", "-q"][..], &["add", "."], &["commit", "-q", "-m", "rows and rules"]] {
        let out = git()
            .arg("-C")
            .arg(d.path())
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
    }
    d
}

fn homma(root: &Path, args: &[&str]) -> std::process::Output {
    bin()
        .arg("--config")
        .arg(root.join("homma.toml"))
        .args(args)
        .env_remove(VAR)
        .output()
        .unwrap()
}

fn text(out: &std::process::Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

fn cards(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(root.join(".claude/rules"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn render_writes_the_cards_of_the_bound_role() {
    let d = content("review");
    let bound = homma(d.path(), &["seat", "bind", "--role", "coordinator"]);
    assert!(bound.status.success(), "{}", text(&bound));
    let out = homma(d.path(), &["rules", "render"]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(cards(d.path()), ["everyone.md", "leads.md"]);
}

#[test]
fn the_option_overrides_the_bound_role_for_the_command() {
    let d = content("review");
    assert!(
        homma(d.path(), &["seat", "bind", "--role", "coordinator"])
            .status
            .success()
    );
    let out = homma(d.path(), &["rules", "render", "--role", "review"]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(cards(d.path()), ["everyone.md", "helps.md"]);
}

#[test]
fn a_session_no_start_bound_loads_every_card() {
    let d = content("review");
    let out = homma(d.path(), &["rules", "render"]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(cards(d.path()), ["everyone.md", "helps.md", "leads.md"]);
}

#[test]
fn a_rule_naming_a_role_no_row_answers_is_refused_by_name() {
    let d = content("nobody");
    let out = homma(d.path(), &["rules", "render"]);
    assert!(!out.status.success());
    assert!(
        text(&out).contains("`nobody`") && text(&out).contains("helps.md.tmpl"),
        "{}",
        text(&out)
    );
}

#[test]
fn the_report_of_what_each_session_loads_names_the_role_rows_and_a_session_of_no_role() {
    let d = content("review");
    let out = homma(d.path(), &["rules", "load", "--all"]);
    assert!(out.status.success(), "{}", text(&out));
    let said = text(&out);
    for role in ["coordinator", "review", "any"] {
        assert!(
            said.lines().any(|l| l.starts_with(&format!("{role} "))),
            "`{role}` in {said}"
        );
    }
}

#[test]
fn load_counts_the_cards_of_the_bound_role() {
    let d = content("review");
    assert!(
        homma(d.path(), &["seat", "bind", "--role", "review"])
            .status
            .success()
    );
    let out = homma(d.path(), &["rules", "load"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        text(&out).starts_with("review ") && text(&out).contains("2 cards"),
        "{}",
        text(&out)
    );
}

#[test]
fn discovery_still_finds_a_rule_the_session_does_not_load() {
    let d = content("review");
    assert!(
        homma(d.path(), &["seat", "bind", "--role", "coordinator"])
            .status
            .success()
    );
    let out = homma(d.path(), &["rules", "render"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(!cards(d.path()).contains(&"helps.md".to_string()));
    let out = homma(d.path(), &["rules", "about", "helps"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("helps"), "{}", text(&out));
}

/// The rows of `rules load --all` as json.
fn load_all(root: &Path) -> Vec<serde_json::Value> {
    let out = homma(root, &["--output", "json", "rules", "load", "--all"]);
    assert!(out.status.success(), "{}", text(&out));
    let doc: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    doc["rows"].as_array().unwrap().clone()
}

#[test]
fn a_gated_card_is_counted_apart_from_the_loaded_ones() {
    let d = content("review");
    put(
        d.path(),
        ".shared/rules/gated.md.tmpl",
        "---\ntopics: [gated]\nfires: \"in rust\"\nkind: reflex\npaths: [\"**/*.rs\"]\n---\n\n# \
         gated\n\nThe card.\n",
    );
    let rows = load_all(d.path());
    assert!(!rows.is_empty());
    for r in &rows {
        assert_eq!(r["scoped_cards"], 1, "{r}");
        assert!(r["scoped_bytes"].as_u64().unwrap() > 0, "{r}");
    }
    // The control: without the gated rule nothing is reported scoped.
    fs::remove_file(d.path().join(".shared/rules/gated.md.tmpl")).unwrap();
    let rows = load_all(d.path());
    assert!(!rows.is_empty());
    assert!(rows.iter().all(|r| r["scoped_cards"] == 0), "{rows:?}");
}
