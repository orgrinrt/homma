//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The one function that admits an item of any corpus for a session, and what
//! the skill and the mode corpus do with it.

use std::fs;
use std::path::Path;

use homma_api::session::{Place, RoleName, Session};
use homma_api::{mode, rule, skill};
use homma_org::admit::admits;
use homma_org::modes::Modes;
use homma_org::rules::{Corpus, Principles};
use homma_org::skills::{Skills, SkillsError};

fn session(role: Option<&str>, place: Place) -> Session {
    Session {
        role: role.map(|r| RoleName::new(r).unwrap()),
        place,
    }
}

fn rule_text(audience: &str) -> String {
    format!("---\ntopics: [a]\nfires: \"when\"\nkind: reflex\n{audience}---\n\nThe card.\n")
}

fn skill_text(name: &str, audience: &str) -> String {
    format!("---\nname: {name}\ndescription: \"use {name}\"\n{audience}---\n\n# {name}\n")
}

fn mode_text(name: &str, audience: &str) -> String {
    format!(
        "---\ntype: {name}\neffort: high\nwhen: \"x\"\nskills: []\ntools: []\nends_turn: \
         false\n{audience}---\n\nBody.\n"
    )
}

/// Whether a rule, a skill and a mode that declare `audience` are admitted for
/// `session`, in that order.
fn admitted(audience: &str, session: &Session) -> [bool; 3] {
    [
        admits(session, &rule::parse(&rule_text(audience)).unwrap().meta),
        admits(
            session,
            &skill::parse(&skill_text("s", audience)).unwrap().meta,
        ),
        admits(
            session,
            &mode::parse(&mode_text("s", audience)).unwrap().meta,
        ),
    ]
}

// Mutation: the role test of `admits` taken out fails every row that names another role; the place
// test taken out fails every row whose `where` is not the session's place; the arm for a session
// no start bound taken out fails the rows of a session of no role; each fails for each of the three
// kinds, since they are asked through the one function.
#[test]
fn audience_admits_an_item_of_every_kind_by_its_roles_and_its_place() {
    use Place::{Cloud, Local};
    let rows: &[(Option<&str>, Place, &str, bool)] = &[
        (Some("review"), Local, "", true),
        (Some("review"), Cloud, "", true),
        (Some("review"), Local, "roles: []\n", true),
        (Some("review"), Local, "roles: [review]\n", true),
        (Some("review"), Local, "roles: [coordinator]\n", false),
        (
            Some("review"),
            Local,
            "roles: [coordinator, review]\n",
            true,
        ),
        (Some("review"), Local, "roles: [review, review]\n", true),
        (Some("review"), Cloud, "where: cloud\n", true),
        (Some("review"), Local, "where: cloud\n", false),
        (Some("review"), Local, "where: local\n", true),
        (Some("review"), Cloud, "where: local\n", false),
        (
            Some("review"),
            Local,
            "roles: [review]\nwhere: cloud\n",
            false,
        ),
        (
            Some("review"),
            Cloud,
            "roles: [coordinator]\nwhere: cloud\n",
            false,
        ),
        (
            Some("review"),
            Cloud,
            "roles: [review]\nwhere: cloud\n",
            true,
        ),
        (None, Local, "roles: [coordinator]\n", true),
        (None, Local, "roles: [coordinator]\nwhere: cloud\n", false),
        (None, Cloud, "where: cloud\n", true),
    ];
    for (role, place, audience, expect) in rows {
        assert_eq!(
            admitted(audience, &session(*role, *place)),
            [*expect; 3],
            "{role:?} at {place} against {audience:?}"
        );
    }
}

/// The names in `dir`, sorted.
fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn skills(entries: &[(&str, &str)]) -> (tempfile::TempDir, Skills) {
    let d = tempfile::tempdir().unwrap();
    for (name, audience) in entries {
        let dir = d.path().join("authored").join(name);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("SKILL.md.tmpl"), skill_text(name, audience)).unwrap();
    }
    fs::create_dir_all(d.path().join("authored")).unwrap();
    let corpus = Skills::load(&d.path().join("authored")).unwrap();
    (d, corpus)
}

// Mutation: the exclusion left out of `Skills::render` writes every skill, which fails the first
// listing; the removal of an earlier render's directory left out fails the listing after the
// session changes; removing every directory of the tree fails the one it did not write.
#[test]
fn audience_skill_render_writes_what_the_session_admits_and_takes_away_what_it_wrote() {
    let (d, corpus) =
        skills(&[("open", ""), ("lead", "roles: [coordinator]\n"), ("cloudy", "where: cloud\n")]);
    let out = d.path().join("out");
    fs::create_dir_all(out.join("foreign")).unwrap();

    corpus
        .render(&out, true, &session(Some("coordinator"), Place::Local))
        .unwrap();
    assert_eq!(names(&out), ["foreign", "lead", "open"]);

    corpus
        .render(&out, true, &session(Some("review"), Place::Local))
        .unwrap();
    assert_eq!(
        names(&out),
        ["foreign", "open"],
        "the skill the session now excludes is taken away, the directory nothing claims stays"
    );

    corpus
        .render(&out, true, &session(Some("review"), Place::Cloud))
        .unwrap();
    assert_eq!(names(&out), ["cloudy", "foreign", "open"]);
}

// Mutation: the audience written into the rendered manifest fails the assertion that neither key
// is in what a session reads.
#[test]
fn audience_is_not_written_into_the_rendered_skill() {
    let (d, corpus) = skills(&[("lead", "roles: [coordinator]\nwhere: local\n")]);
    let out = d.path().join("out");
    corpus
        .render(&out, true, &session(Some("coordinator"), Place::Local))
        .unwrap();
    let text = fs::read_to_string(out.join("lead/SKILL.md")).unwrap();
    assert!(text.contains("name: lead"), "{text}");
    assert!(!text.contains("roles") && !text.contains("where"), "{text}");
}

fn modes(entries: &[(&str, &str)]) -> (tempfile::TempDir, Modes) {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir_all(d.path().join("modes")).unwrap();
    for (name, audience) in entries {
        fs::write(
            d.path().join("modes").join(format!("{name}.md.tmpl")),
            mode_text(name, audience),
        )
        .unwrap();
    }
    let modes = Modes::load(&d.path().join("modes"), "mode-", 500).unwrap();
    (d, modes)
}

// Mutation: a mode rendered with no test of the session writes both skills in the second listing;
// the removal left out of the excluded arm keeps the earlier skill in the third.
#[test]
fn audience_mode_render_writes_what_the_session_admits_and_takes_away_what_it_wrote() {
    let (d, modes) = modes(&[("plain", ""), ("lead", "roles: [coordinator]\n")]);
    let out = d.path().join("out");

    let written = modes
        .render(&out, &session(Some("coordinator"), Place::Local))
        .unwrap();
    assert_eq!(names(&out), ["mode-lead", "mode-plain"]);
    for file in written {
        let text = fs::read_to_string(&file).unwrap();
        assert!(!text.contains("roles") && !text.contains("where"), "{text}");
    }

    modes
        .render(&out, &session(Some("review"), Place::Local))
        .unwrap();
    assert_eq!(names(&out), ["mode-plain"]);
}

// Mutation: a role that no row answers passed over, in either corpus, fails its refusal; the
// refusal without the file's path fails the assertion that it names the file.
#[test]
fn audience_a_skill_or_a_mode_naming_a_role_no_row_answers_is_refused_by_name() {
    let (_d, corpus) = skills(&[("lead", "roles: [nobody]\n")]);
    let err = corpus.check_roles(&["coordinator"]).unwrap_err();
    assert!(matches!(err, SkillsError::UnknownRole { .. }), "{err}");
    let said = err.to_string();
    assert!(
        said.contains("`nobody`")
            && said.contains("SKILL.md.tmpl")
            && said.contains("`coordinator`"),
        "{said}"
    );
    corpus.check_roles(&["nobody"]).unwrap();

    let (_d, modes) = modes(&[("lead", "roles: [nobody]\n")]);
    let said = modes.check_roles(&["coordinator"]).unwrap_err().to_string();
    assert!(
        said.contains("`nobody`") && said.contains("lead.md.tmpl"),
        "{said}"
    );
    modes.check_roles(&["nobody"]).unwrap();
}

// Mutation: a principle's cards taken out of the corpus the exclusion reads fails the listing of
// what the session does not load.
#[test]
fn audience_a_principle_is_admitted_by_the_same_function_as_a_rule() {
    let d = tempfile::tempdir().unwrap();
    let rules = d.path().join("rules");
    let principles = d.path().join("principles");
    fs::create_dir_all(&rules).unwrap();
    fs::create_dir_all(&principles).unwrap();
    fs::write(
        principles.join("stance.md.tmpl"),
        "---\ntopics: [a]\nfires: \"when\"\nkind: reflex\nroles: [coordinator]\n---\n\n# \
         Principle: stance\n\nThe stance.\n",
    )
    .unwrap();
    let mut corpus = Corpus::load(&rules).unwrap();
    corpus
        .load_principles(&principles, &Principles {
            card_prefix:  "principle-",
            title_prefix: "Principle: ",
        })
        .unwrap();
    let held =
        |s: &Session| -> Vec<String> { corpus.withheld(s).map(|r| r.name.clone()).collect() };
    assert_eq!(held(&session(Some("review"), Place::Local)), [
        "principle-stance"
    ]);
    assert!(held(&session(Some("coordinator"), Place::Local)).is_empty());
}
