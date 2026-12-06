//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma agents render`: one agent file a class with an agent facet, from the
//! template the class names, run as the binary over the class rows of the
//! fixture under `tests/fixtures/seats/`.

use std::fs;
use std::path::Path;

mod support;

const MANIFEST: &str = include_str!("fixtures/seats/homma.toml");
const CLASSES: &str = include_str!("fixtures/seats/registry/classes.toml");

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn persona(name: &str) -> String {
    format!("---\nname: {name}\ndescription: The {name} persona.\n---\n\nBody of {{{{ name }}}}.\n")
}

/// The fixture's manifest and class rows, with the personas `names` authored.
fn content(names: &[&str]) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "homma.toml", MANIFEST);
    put(d.path(), "registry/classes.toml", CLASSES);
    for n in names {
        put(
            d.path(),
            &format!(".shared/agents/{n}.md.tmpl"),
            &persona(n),
        );
    }
    d
}

fn render(root: &Path) -> std::process::Output {
    support::bin()
        .arg("--config")
        .arg(root.join("homma.toml"))
        .args(["agents", "render"])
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

#[test]
fn render_writes_one_file_a_class_with_an_agent_facet_and_names_a_template_no_class_names() {
    let d = content(&["coordinating", "reviewing", "loose"]);
    let out = render(d.path());
    assert!(out.status.success(), "{}", text(&out));
    let agents = d.path().join(".claude/agents");
    assert_eq!(
        fs::read_to_string(agents.join("coordinating.md")).unwrap(),
        "---\nname: coordinating\ndescription: The coordinating persona.\n---\n\nBody of coordinating.\n"
    );
    assert!(agents.join("reviewing.md").is_file());
    assert!(!agents.join("loose.md").exists());
    assert!(
        text(&out).contains("named by no class, not generated: loose"),
        "{}",
        text(&out)
    );
}

#[test]
fn a_generated_file_whose_template_is_gone_is_named_and_left_alone() {
    let d = content(&["coordinating", "reviewing"]);
    put(d.path(), ".claude/agents/gone.md", "by hand\n");
    let out = render(d.path());
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        text(&out).contains("authored nowhere, left alone: gone"),
        "{}",
        text(&out)
    );
    assert_eq!(
        fs::read_to_string(d.path().join(".claude/agents/gone.md")).unwrap(),
        "by hand\n"
    );
}

#[test]
fn a_class_naming_a_template_that_is_not_authored_writes_nothing() {
    let d = content(&["coordinating"]);
    let out = render(d.path());
    assert!(!out.status.success(), "{}", text(&out));
    assert!(
        text(&out).contains(
            "the class `reviewer` names the template `reviewing`, and no persona of that name is \
             authored"
        ),
        "{}",
        text(&out)
    );
    assert!(!d.path().join(".claude/agents").exists());
}

#[test]
fn a_persona_of_an_identity_s_name_is_refused_before_anything_is_written() {
    let d = content(&["coordinating", "reviewing", "pike"]);
    put(
        d.path(),
        ".shared/hands/pike/character.md",
        "---\nname: pike\nrole: the hand\n---\n\n# pike\n",
    );
    let out = render(d.path());
    assert!(!out.status.success(), "{}", text(&out));
    assert!(
        text(&out).contains("`pike` is both an authored persona and an identity"),
        "{}",
        text(&out)
    );
    assert!(!d.path().join(".claude/agents/coordinating.md").exists());
}
