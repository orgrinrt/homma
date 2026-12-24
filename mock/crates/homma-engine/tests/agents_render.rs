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

use support::seats::{
    CLASSES,
    IGNORED,
    MANIFEST,
    TEMPLATES,
    bind_as,
    put,
    record_path,
    run_git,
    text,
};
use support::start;

fn persona(name: &str) -> String {
    format!("---\nname: {name}\ndescription: The {name} persona.\n---\n\nBody of {{{{ name }}}}.\n")
}

/// The fixture's manifest and class rows, with the personas `names` authored, in a git work tree
/// where the seat of the role `coordinator` is bound: it dispatches the class `reviewer` and runs
/// the facet of the class `coordinator`, so it is given both files the fixture's classes name. The
/// two templates are authored for the bind, and the one `names` leaves out is taken away after it.
fn content(names: &[&str]) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "homma.toml", MANIFEST);
    put(d.path(), "registry/classes.toml", CLASSES);
    put(d.path(), ".gitignore", IGNORED);
    run_git(d.path(), &["init", "-q"]);
    for n in names.iter().chain(&["coordinating", "reviewing"]) {
        put(
            d.path(),
            &format!(".shared/agents/{n}.md.tmpl"),
            &persona(n),
        );
    }
    bind_as(d.path(), "coordinator");
    for n in ["coordinating", "reviewing"] {
        if !names.contains(&n) {
            fs::remove_file(d.path().join(format!(".shared/agents/{n}.md.tmpl"))).unwrap();
        }
    }
    d
}

fn render(root: &Path) -> std::process::Output {
    render_as(root, "human")
}

/// The same, answered in the output format `format`.
fn render_as(root: &Path, format: &str) -> std::process::Output {
    support::bin()
        .arg("--config")
        .arg(root.join("homma.toml"))
        .args(["--output", format, "agents", "render"])
        .output()
        .unwrap()
}

/// Holds a render at `root` to giving none of the templates that are there: exit 1, `why` in the first
/// line it prints and in its document., and beside it what gives one. What
/// the first printed is handed back.
fn none_rendered(root: &Path, why: &str) -> String {
    let out = render(root);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let said = text(&out);
    let first = said.lines().next().unwrap();
    assert!(
        first.starts_with("no agent file is given: ") && first.contains(why),
        "{said}"
    );
    let out = render_as(root, "json");
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let document: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(document["agents"], serde_json::json!([]));
    // A program prints the field alone, so it says what the line does.
    assert_eq!(document["none"].as_str(), Some(first), "{document}");
    assert!(document.get("error").is_none(), "{document}");
    let gives = if why.contains("no seat") {
        "`homma seat bind`"
    } else {
        "an agent facet of a class"
    };
    assert!(first.contains(gives), "{said}");
    said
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

// Mutation: a generation that gives every class's file whether or not a seat is bound writes both
// files for a session with no binding. Or a render of none that ends as a good one does.
#[test]
fn a_session_with_no_binding_is_written_no_agent_file_and_the_render_says_so_and_fails() {
    let d = content(&["coordinating", "reviewing", "loose"]);
    fs::remove_file(record_path(d.path())).unwrap();
    let said = none_rendered(d.path(), "no seat is bound here");
    assert!(said.contains("none of the 3 templates"), "{said}");
    // The one no class names is reported in this run as in any other.
    assert!(
        said.contains("named by no class, not generated: loose"),
        "{said}"
    );
    assert!(!d.path().join(".claude/agents").exists());
}

// Mutation that fails it: a render of none that ends before it takes away what another seat was given.
#[test]
fn a_render_of_none_takes_an_earlier_seat_s_files_away_all_the_same() {
    let d = content(&["coordinating", "reviewing"]);
    let out = render(d.path());
    assert!(out.status.success(), "{}", text(&out));
    put(d.path(), ".claude/agents/own.md", "by hand\n");
    fs::remove_file(record_path(d.path())).unwrap();
    let out = render(d.path());
    let said = text(&out);
    assert_eq!(out.status.code(), Some(1), "{said}");
    assert!(
        said.contains("taken away: coordinating, reviewing") && said.contains("left alone: own"),
        "{said}"
    );
    let agents = d.path().join(".claude/agents");
    assert!(!agents.join("coordinating.md").exists() && agents.join("own.md").is_file());
    // The run after it finds nothing moved, and gives none still.
    none_rendered(d.path(), "no seat is bound here");
}

// Mutation that fails it: no seat said where one is bound, or a start held to the exit of the verb.
#[test]
fn a_seat_that_is_given_none_is_told_so_and_a_start_goes_on_with_and_without_one() {
    for bound in [true, false] {
        let d = start::content(start::TABLE, "");
        for (rel, body) in TEMPLATES {
            put(d.path(), rel, body);
        }
        if !bound {
            start::without_a_role(d.path());
        }
        let out = start::at(d.path(), "startup");
        assert_eq!(out.status.code(), Some(0), "{}", start::said(&out));
        assert_eq!(start::bound(d.path()), bound);
        let why = if bound { "the bound seat is given none" } else { "no seat is bound here" };
        none_rendered(d.path(), why);
    }
}

// Mutation that fails it: a tree with no template held to giving one.
#[test]
fn a_render_with_no_template_there_is_a_good_one() {
    let d = start::content(start::TABLE, "");
    assert!(!d.path().join(".shared/agents").exists());
    let out = render(d.path());
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).starts_with("0 agent files"), "{}", text(&out));
}

#[test]
fn a_generated_file_whose_template_is_gone_is_named_and_left_alone() {
    let d = content(&["coordinating", "reviewing"]);
    put(d.path(), ".claude/agents/gone.md", "by hand\n");
    let out = render(d.path());
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        text(&out).contains("generated by no class, left alone: gone"),
        "{}",
        text(&out)
    );
    assert_eq!(
        fs::read_to_string(d.path().join(".claude/agents/gone.md")).unwrap(),
        "by hand\n"
    );
}

#[test]
fn a_file_generated_earlier_from_a_template_no_class_names_is_named_and_left_alone() {
    let d = content(&["coordinating", "reviewing", "loose"]);
    put(
        d.path(),
        ".claude/agents/loose.md",
        "generated before the classes\n",
    );
    let out = render(d.path());
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        text(&out).contains("generated by no class, left alone: loose"),
        "{}",
        text(&out)
    );
    assert_eq!(
        fs::read_to_string(d.path().join(".claude/agents/loose.md")).unwrap(),
        "generated before the classes\n"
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

// Mutation that fails it: a refusal answered by a document, which a caller could take for a render of none.
#[test]
fn a_render_that_is_refused_prints_no_document() {
    let refusals: [(&str, i32, fn(&Path)); 3] = [
        ("a binding record that does not read", 1, |root| {
            fs::write(record_path(root), "{").unwrap();
        }),
        ("class rows that do not load", 1, |root| {
            put(root, "registry/classes.toml", "[[class]]\nid = 5\n");
        }),
        ("a template that is not authored", 2, |root| {
            fs::remove_file(root.join(".shared/agents/reviewing.md.tmpl")).unwrap();
        }),
    ];
    for (what, exit, spoil) in refusals {
        let d = content(&["coordinating", "reviewing"]);
        spoil(d.path());
        let out = render_as(d.path(), "json");
        assert_eq!(out.status.code(), Some(exit), "{what}: {}", text(&out));
        assert!(!text(&out).trim().is_empty(), "{what}");
        assert!(
            serde_json::from_slice::<serde_json::Value>(&out.stdout).is_err(),
            "{what}: {}",
            text(&out)
        );
    }
}
