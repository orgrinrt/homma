//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Generating the cards of a rule corpus: what a card carries, which cards a
//! session loads, and what is done with a card no rule claims.

mod common;

use std::fs;
use std::path::PathBuf;

use common::{cards, fixture, session, write};
use homma_api::session::{Place, Session};
use homma_org::admit::admits;
use homma_org::rules::{Corpus, CorpusError};

/// A session that binds every rule that is not tied to a place it is not in.
fn every() -> Session {
    Session::every(Place::Local)
}

/// A generated card carries its rule's path gating.
///
/// The host reads `paths:` off the generated file to decide whether a rule is
/// injected always or only against matching files. A pass that renders the body
/// alone promotes every gated rule to always-loaded, and the only sign is a
/// count going up somewhere nobody was looking.
#[test]
fn a_gated_rule_keeps_its_gating_through_generation() {
    let dir = fixture();
    let src = dir.join("rules");
    fs::write(
        src.join("rust-only.md.tmpl"),
        "---\ntopics: [rust]\nfires: \"in rust\"\nkind: reflex\npaths: [\"**/*.rs\", \"build.rs\"]\n\
         ---\n\n# Rust only\n\nThe move.\n",
    )
    .unwrap();

    let out = dir.join("out");
    Corpus::load(&src)
        .unwrap()
        .render_cards(&out, &every())
        .unwrap();

    let card = fs::read_to_string(out.join("rust-only.md")).unwrap();
    assert_eq!(
        card,
        "---\npaths:\n  - \"**/*.rs\"\n  - \"build.rs\"\n---\n\n# Rust only\n\nThe move.\n"
    );

    // The control: a rule with no paths gets no block, else every card would
    // open with an empty one and the host would read that as gated on nothing.
    let plain = fs::read_to_string(out.join("writing-style.md")).unwrap();
    assert!(
        plain.starts_with("# writing-style"),
        "an ungated rule opens with its heading: {plain}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn renders_the_card_and_not_the_elaboration() {
    let d = fixture();
    let c = Corpus::load(&d.join("rules")).unwrap();
    let out = d.join("cards");
    assert_eq!(c.render_cards(&out, &every()).unwrap().len(), 3);

    let card = fs::read_to_string(out.join("writing-style.md")).unwrap();
    assert_eq!(
        card,
        "# writing-style\n\nThe absolute, stated once.\n\nFires before writing prose a human \
         reads.\n",
        "the trigger is rendered from the meta, the elaboration and another rule's meta stay out"
    );
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn a_generated_card_ends_with_exactly_one_newline() {
    // It is injected into a session next to others, so a missing trailing
    // newline runs two rules together and a pile of them adds blank lines.
    let d = fixture();
    let src = d.join("rules");
    fs::write(
        src.join("trailing.md.tmpl"),
        "---\ntopics: [t]\nfires: \"x\"\nkind: reflex\n---\n\n# T\n\nBody.\n\n\n\n",
    )
    .unwrap();
    let c = Corpus::load(&src).unwrap();
    let out = d.join("cards");
    c.render_cards(&out, &every()).unwrap();
    let card = fs::read_to_string(out.join("trailing.md")).unwrap();
    assert!(
        card.ends_with("Body.\n") && !card.ends_with("\n\n"),
        "{card:?}"
    );
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn a_template_can_say_which_variant_it_is_being_rendered_as() {
    // The few lines that differ: a card ends by naming the fetch, and that
    // sentence is noise in the full rule where the reader is already past it.
    let d = fixture();
    let src = d.join("rules");
    fs::write(
        src.join("writing-style.md.tmpl"),
        "---\ntopics: [writing]\nfires: \"x\"\nkind: reflex\n---\n\n# W\n\nBody.\n\
         {% if variant == \"card\" %}\nFetch the rest.\n{% endif %}\n\
         <!-- elaboration -->\n\nDepth.\n",
    )
    .unwrap();
    let c = Corpus::load(&src).unwrap();
    let r = c.rules.iter().find(|r| r.name == "writing-style").unwrap();
    let out = d.join("cards");
    c.render_cards(&out, &every()).unwrap();
    let card = fs::read_to_string(out.join("writing-style.md")).unwrap();
    assert!(card.contains("Fetch the rest"));
    assert!(!c.render_full(r).unwrap().contains("Fetch the rest"));
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn a_template_naming_something_the_meta_does_not_have_is_refused() {
    // Strict undefined handling is why the engine is configured that way: a
    // typo would otherwise render an empty string into every session, silently.
    let d = fixture();
    let src = d.join("rules");
    fs::write(
        src.join("writing-style.md.tmpl"),
        "---\ntopics: [a]\nfires: \"x\"\nkind: reflex\n---\n\n{{ nonexistent_field }}\n",
    )
    .unwrap();
    let c = Corpus::load(&src).unwrap();
    match c.render_cards(&d.join("cards"), &every()) {
        Err(CorpusError::Render {
            path,
            ..
        }) => assert!(path.ends_with("writing-style.md.tmpl"), "{path:?}"),
        other => panic!("expected a render refusal, got {other:?}"),
    }
    let _ = fs::remove_dir_all(&d);
}

/// A dot in a rule's name is part of the name, and the rule reaches a session.
#[test]
fn a_dot_in_a_rule_name_is_part_of_the_name() {
    let d = fixture();
    let src = d.join("rules");
    fs::write(
        src.join("no-legacy-shims-pre-1.0.md.tmpl"),
        "---\ntopics: [shims]\nfires: \"when removing a shape\"\nkind: reflex\n---\n\n\
         # No legacy shims\n\nDelete it.\n",
    )
    .unwrap();

    let c = Corpus::load(&src).expect("a version number in a name is still a name");
    assert!(
        c.rules.iter().any(|r| r.name == "no-legacy-shims-pre-1.0"),
        "loaded: {:?}",
        c.rules.iter().map(|r| &r.name).collect::<Vec<_>>()
    );
    let out = d.join("out");
    c.render_cards(&out, &every()).unwrap();
    assert!(
        out.join("no-legacy-shims-pre-1.0.md").is_file(),
        "an authored rule that generates no card governs nothing"
    );
    let _ = fs::remove_dir_all(&d);
}

/// Every authored template generates exactly one card, compared by name.
#[test]
fn every_authored_rule_generates_a_card() {
    let d = fixture();
    let src = d.join("rules");
    write(&src, "a-fourth", &["fourth"], "when there are four");
    let out = d.join("out");
    let c = Corpus::load(&src).unwrap();
    c.render_cards(&out, &every()).unwrap();
    assert_eq!(cards(&out), [
        "a-fourth.md",
        "branch-flow.md",
        "test-gate.md",
        "writing-style.md"
    ]);
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn a_card_no_rule_claims_is_reported_and_left_alone() {
    // The destination is the always-loaded set, so a card whose rule was
    // deleted or renamed keeps being injected into every session. Reported
    // rather than removed: on disk a card this pass wrote last time and a
    // document somebody put there on purpose are the same file.
    let d = fixture();
    let c = Corpus::load(&d.join("rules")).unwrap();
    let out = d.join("out");
    c.render_cards(&out, &every()).unwrap();
    assert!(c.unclaimed(&out).unwrap().is_empty());

    fs::write(out.join("a-rule-that-was-deleted.md"), "stale\n").unwrap();
    let stray = c.unclaimed(&out).unwrap();
    assert_eq!(stray, vec!["a-rule-that-was-deleted".to_string()]);

    // A second render does not remove it either.
    c.render_cards(&out, &every()).unwrap();
    assert_eq!(
        fs::read_to_string(out.join("a-rule-that-was-deleted.md")).unwrap(),
        "stale\n"
    );

    // And what is not a card is not reported as one.
    fs::write(out.join("notes.txt"), "x\n").unwrap();
    assert_eq!(c.unclaimed(&out).unwrap(), vec![
        "a-rule-that-was-deleted".to_string()
    ]);
    let _ = fs::remove_dir_all(&d);
}

/// The fixture with a coordinator's rule, a helper's, a local-only one and a
/// cloud-only one, the cells the session choice has to tell apart.
fn tagged() -> PathBuf {
    let d = fixture();
    let src = d.join("rules");
    for (name, extra) in [
        ("for-coordinator", "roles: [coordinator]"),
        ("for-helper", "roles: [helper]"),
        ("for-local", "where: local"),
        ("for-cloud", "where: cloud"),
    ] {
        fs::write(
            src.join(format!("{name}.md.tmpl")),
            format!(
                "---\ntopics: [{name}]\nfires: \"x\"\nkind: reflex\n{extra}\n---\n\n\
                 # {name}\n\nThe card.\n\n<!-- elaboration -->\n\nThe rest.\n"
            ),
        )
        .unwrap();
    }
    d
}

#[test]
fn a_card_follows_the_place() {
    let d = tagged();
    let c = Corpus::load(&d.join("rules")).unwrap();
    let cloud = d.join("cloud");
    c.render_cards(&cloud, &session(None, Place::Cloud))
        .unwrap();
    let got = cards(&cloud);
    assert!(got.contains(&"for-cloud.md".to_string()), "{got:?}");
    assert!(!got.contains(&"for-local.md".to_string()), "{got:?}");
    let local = d.join("local");
    c.render_cards(&local, &session(None, Place::Local))
        .unwrap();
    let got = cards(&local);
    assert!(got.contains(&"for-local.md".to_string()), "{got:?}");
    assert!(!got.contains(&"for-cloud.md".to_string()), "{got:?}");
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn a_card_written_for_another_role_is_removed_by_the_next_render() {
    let d = tagged();
    let c = Corpus::load(&d.join("rules")).unwrap();
    let out = d.join("out");
    c.render_cards(&out, &session(Some("coordinator"), Place::Cloud))
        .unwrap();
    assert!(out.join("for-coordinator.md").is_file());

    c.render_cards(&out, &session(Some("helper"), Place::Cloud))
        .unwrap();
    assert!(
        !out.join("for-coordinator.md").exists(),
        "the rule claims it and it is not for this session, so the stale copy goes"
    );
    assert!(out.join("for-helper.md").is_file());
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn a_card_no_rule_claims_survives_a_restricting_session() {
    let d = tagged();
    let c = Corpus::load(&d.join("rules")).unwrap();
    let out = d.join("out");
    fs::create_dir_all(&out).unwrap();
    fs::write(out.join("put-here-on-purpose.md"), "mine\n").unwrap();
    c.render_cards(&out, &session(Some("helper"), Place::Cloud))
        .unwrap();
    assert!(out.join("put-here-on-purpose.md").is_file());
    assert_eq!(c.unclaimed(&out).unwrap(), vec![
        "put-here-on-purpose".to_string()
    ]);
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn the_bytes_reported_are_the_bytes_written_and_the_withheld_are_named() {
    let d = tagged();
    let c = Corpus::load(&d.join("rules")).unwrap();
    let s = session(Some("helper"), Place::Cloud);
    let out = d.join("out");
    let written = c.render_cards(&out, &s).unwrap();

    let admitted: Vec<_> = c.rules.iter().filter(|r| admits(&s, &r.meta)).collect();
    let mut withheld: Vec<&str> = c.withheld(&s).map(|r| r.name.as_str()).collect();
    withheld.sort_unstable();
    assert_eq!(admitted.len(), written.len());
    assert_eq!(withheld, ["for-coordinator", "for-local"]);

    let total: usize = admitted.iter().map(|r| c.card_bytes(r).unwrap()).sum();
    let on_disk: u64 = written.iter().map(|p| fs::metadata(p).unwrap().len()).sum();
    assert_eq!(
        total as u64, on_disk,
        "the size reported is the size written"
    );
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn a_card_that_cannot_be_removed_is_refused_naming_it() {
    // A directory where the stale card would be: removing it as a file fails
    // with something other than "not found", which must not pass as success.
    let d = tagged();
    let c = Corpus::load(&d.join("rules")).unwrap();
    let out = d.join("out");
    fs::create_dir_all(out.join("for-coordinator.md")).unwrap();
    match c.render_cards(&out, &session(Some("helper"), Place::Cloud)) {
        Err(CorpusError::Write {
            path,
            ..
        }) => assert!(path.ends_with("for-coordinator.md"), "{path:?}"),
        other => panic!("expected a refused removal, got {other:?}"),
    }
    let _ = fs::remove_dir_all(&d);
}
