//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The audience a rule, a skill and a mode declare: `roles` and `where`, read
//! by one reader and refused the same way for each.

use homma_api::frontmatter::FrontmatterError;
use homma_api::session::{Audience, Place, RoleName};
use homma_api::{mode, rule, skill};

const RULE: &str = "---\ntopics: [a]\nfires: \"when\"\nkind: reflex\n{AUDIENCE}---\n\nThe card.\n";
const SKILL: &str = "---\nname: s\ndescription: \"when\"\neffort: high\n{AUDIENCE}---\n\nBody.\n";
const MODE: &str = "---\ntype: m\neffort: high\nwhen: \"when\"\nskills: []\ntools: []\nends_turn: \
                    false\n{AUDIENCE}---\n\nBody.\n";

/// What one kind's parse gives of its audience: the roles and the place, or why it did not parse.
type AudienceRead = Result<(Vec<RoleName>, Option<Place>), FrontmatterError>;

/// The audience of each kind's text with `lines` written into its frontmatter.
fn audiences(lines: &str) -> [AudienceRead; 3] {
    let put = |t: &str| t.replace("{AUDIENCE}", lines);
    [
        rule::parse(&put(RULE)).map(|p| (p.meta.roles().to_vec(), p.meta.place())),
        skill::parse(&put(SKILL)).map(|p| (p.meta.roles().to_vec(), p.meta.place())),
        mode::parse(&put(MODE)).map(|p| (p.meta.roles().to_vec(), p.meta.place())),
    ]
}

fn role(word: &str) -> RoleName {
    RoleName::new(word).unwrap()
}

// Mutation: reading `roles` or `where` in one kind's parse and not in another's fails the kind
// left out, since each of the three is asserted to give the audience written.
#[test]
fn a_rule_a_skill_and_a_mode_read_the_audience_they_write_the_same_way() {
    for read in audiences("roles: [review, review, coordinator]\nwhere: cloud\n") {
        let (roles, place) = read.unwrap();
        assert_eq!(roles, [role("review"), role("review"), role("coordinator")]);
        assert_eq!(place, Some(Place::Cloud));
    }
    for read in audiences("") {
        assert_eq!(read.unwrap(), (Vec::new(), None));
    }
}

// Mutation: a refusal of a role word or a place word left out of the shared reader fails every
// kind at once; one kind given a reader of its own fails the kind whose refusal differs.
#[test]
fn a_role_word_and_a_place_word_that_are_none_are_refused_by_key_for_every_audience() {
    for read in audiences("roles: [Not A Role]\n") {
        assert!(
            matches!(read, Err(FrontmatterError::BadValue { ref key, .. }) if key == "roles"),
            "{read:?}"
        );
    }
    for read in audiences("where: nowhere\n") {
        assert!(
            matches!(read, Err(FrontmatterError::BadValue { ref key, .. }) if key == "where"),
            "{read:?}"
        );
    }
}

// Mutation: `roles` and `where` left in `extra` fails the assertion that a skill hands the host
// nothing of its audience, since `extra` is what passes into the rendered manifest.
#[test]
fn a_skills_audience_never_passes_into_what_the_host_reads() {
    let text = SKILL.replace("{AUDIENCE}", "roles: [review]\nwhere: local\n");
    let meta = skill::parse(&text).unwrap().meta;
    assert!(
        meta.extra.iter().all(|(k, _)| k != "roles" && k != "where"),
        "{:?}",
        meta.extra
    );
    assert!(
        meta.extra.iter().any(|(k, v)| k == "effort" && v == "high"),
        "the host's own keys still pass: {:?}",
        meta.extra
    );
}
