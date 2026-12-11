//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat check`: every seat and every role naming classes composed, or
//! those named, one line a refusal, run as the binary over a content repository
//! committed from the fixture under `tests/fixtures/seats/`.

mod support;

use support::seats::{MANIFEST, content, one_line, put, seat, text};

#[test]
fn check_prints_nothing_and_exits_0_on_a_clean_fixture() {
    let d = content(None);
    let out = seat(d.path(), None, &["check"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert_eq!(text(&out), "");
}

#[test]
fn seat_check_refuses_a_class_naming_a_template_that_is_not_authored() {
    let d = content(None);
    let template = d.path().join(".shared/agents/reviewing.md.tmpl");
    std::fs::remove_file(&template).unwrap();
    let out = seat(d.path(), None, &["check"]);
    // Mutation: a check that does not read the corpus accepts the class, exits 0 and prints nothing.
    one_line(&out, &["`reviewer`", "template", "not authored"]);
    // The template is no row's id and is not printed.
    assert!(!text(&out).contains("reviewing"), "{}", text(&out));
    // Mutation: a corpus read from another directory than the one `homma agents` reads holds
    // nothing, and refuses the class that is authored.
    put(
        d.path(),
        ".shared/agents/reviewing.md.tmpl",
        support::seats::TEMPLATES[1].1,
    );
    let authored = seat(d.path(), None, &["check"]);
    assert_eq!(authored.status.code(), Some(0), "{}", text(&authored));
    assert_eq!(text(&authored), "");
}

#[test]
fn seat_check_refuses_every_class_when_the_corpus_is_absent() {
    let d = content(None);
    std::fs::remove_dir_all(d.path().join(".shared/agents")).unwrap();
    let out = seat(d.path(), None, &["check"]);
    // Mutation: an absent corpus read as no class naming a template exits 0.
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let said = text(&out);
    assert!(
        said.contains("`coordinator`") && said.contains("`reviewer`"),
        "{said}"
    );
}

/// `homma seat check <names>` over the fixture with `extra` beside its rows.
fn check_with(extra: &str, manifest: Option<&str>, names: &[&str]) -> std::process::Output {
    let d = content(None);
    put(d.path(), "registry/extra.toml", extra);
    if let Some(m) = manifest {
        put(d.path(), "homma.toml", &format!("{MANIFEST}\n{m}"));
    }
    let mut args = vec!["check"];
    args.extend(names);
    seat(d.path(), None, &args)
}

#[test]
fn check_prints_a_clash_as_one_line_and_exits_1() {
    let out = check_with(
        "[[seat]]\nid = \"pair\"\ndescription = \"Two facets.\"\nclasses = [\"coordinator\", \
         \"reviewer\"]\n",
        None,
        &[],
    );
    one_line(&out, &[
        "`pair`",
        "`coordinator` gives text",
        "`reviewer` gives text",
    ]);
}

/// Rows of a seat running one step that runs at the source `resume`.
const STEP_AT_RESUME: &str = "\
[[start_step]]
id = \"greet\"
description = \"Greets.\"
run = [\"true\"]
when = [\"resume\"]

[[seat_class]]
id = \"greeter\"
description = \"Greets.\"
steps = [\"greet\"]

[[seat]]
id = \"greeting\"
description = \"Greets.\"
classes = [\"greeter\"]
";

#[test]
fn check_reads_the_sources_the_manifest_lists_for_a_step_s_when_word() {
    // Listed: nothing to refuse.
    let listed = check_with(
        STEP_AT_RESUME,
        Some("[start]\nsources = [\"startup\", \"resume\"]\n"),
        &[],
    );
    assert_eq!(listed.status.code(), Some(0), "{}", text(&listed));
    assert_eq!(text(&listed), "");
    // Set and not listing the word: refused naming the step and the word.
    let unlisted = check_with(
        STEP_AT_RESUME,
        Some("[start]\nsources = [\"startup\"]\n"),
        &[],
    );
    one_line(&unlisted, &["`greet`", "resume"]);
    // The key unset: every `when` word is refused.
    let unset = check_with(STEP_AT_RESUME, None, &[]);
    one_line(&unset, &["`greet`", "resume"]);
}

#[test]
fn check_prints_a_reference_no_row_answers() {
    let out = check_with(
        "[[role]]\nid = \"lost\"\ndescription = \"Names no seat there is.\"\nseat = \"nowhere\"\n",
        None,
        &[],
    );
    // The name no row answers is not printed; the row and the field are.
    one_line(&out, &["`lost`", "`seat`", "no row answers"]);
    assert!(!text(&out).contains("nowhere"), "{}", text(&out));
}

#[test]
fn check_prints_a_field_a_higher_layer_retyped() {
    let out = check_with(
        "",
        Some(
            "[[registry.namespace]]\nkey = \"seat\"\n\n[[registry.namespace.field]]\nname = \
             \"description\"\ntype = \"integer\"\nrequired = true\n",
        ),
        &[],
    );
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("`seat`") && text(&out).contains("`description`"),
        "{}",
        text(&out)
    );
}

#[test]
fn check_refuses_an_identity_that_is_the_king_s_by_the_seat_s_id_and_prints_no_identity() {
    let out = check_with(
        "[[seat]]\nid = \"crowned\"\ndescription = \"The king's.\"\nclasses = [\"plain\"]\nidentity \
         = \"oz\"\n",
        None,
        &[],
    );
    one_line(&out, &["`crowned`", "king"]);
    assert!(!text(&out).contains("`oz`"), "{}", text(&out));
}

#[test]
fn check_of_a_named_seat_composes_that_seat_alone() {
    let out = check_with(
        "[[seat]]\nid = \"pair\"\ndescription = \"Two facets.\"\nclasses = [\"coordinator\", \
         \"reviewer\"]\n",
        None,
        &["coord", "review"],
    );
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert_eq!(text(&out), "");
}

#[test]
fn check_of_a_name_no_seat_or_role_row_answers_is_refused_in_one_line() {
    let out = check_with("", None, &["coord", "cord"]);
    // The name no row answers is not printed.
    one_line(&out, &[
        "no seat row and no role row answers a name given",
        "`coord`",
        "`coordinator`",
    ]);
    assert!(!text(&out).contains("`cord`"), "{}", text(&out));
}
