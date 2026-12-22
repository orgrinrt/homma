//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma rules load` over every corpus, and `homma skills render` writing only
//! what the session admits: the cards, the principles, the skills and the modes,
//! by the audience each declares.

use std::fs;
use std::path::Path;

mod support;

use support::bin;
use support::seats::{CLASSES, MANIFEST, SEATS, VAR, put, run_git, text};
use support::surface::config;

fn rule(name: &str, audience: &str) -> String {
    format!(
        "---\ntopics: [{name}]\nfires: \"when it fires\"\nkind: reflex\n{audience}---\n\n# \
         {name}\n\nThe card.\n"
    )
}

fn skill(name: &str, audience: &str) -> String {
    format!("---\nname: {name}\ndescription: \"use {name}\"\n{audience}---\n\n# {name}\n")
}

fn mode(name: &str, audience: &str) -> String {
    format!(
        "---\ntype: {name}\neffort: high\nwhen: \"x\"\nskills: []\ntools: []\nends_turn: \
         false\n{audience}---\n\nBody.\n"
    )
}

/// The options that name the principles, which `skills render` does not take.
const PRINCIPLES: [&str; 6] = [
    "--principles",
    ".shared/principles",
    "--principle-prefix",
    "principle-",
    "--principle-title",
    "Principle: ",
];

/// The options that name the modes, which `skills render` and `rules load` both
/// take.
fn modes_only() -> Vec<&'static str> {
    vec!["--modes", "modes", "--mode-prefix", "mode-", "--mode-body-max", "500"]
}

fn everything() -> Vec<&'static str> {
    let mut args: Vec<&str> = PRINCIPLES.to_vec();
    args.extend(modes_only());
    args
}

/// A content repository with a rule, a principle, three skills and two modes,
/// each for one role or for every role.
fn content() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "homma.toml", MANIFEST);
    put(d.path(), "registry/classes.toml", CLASSES);
    put(d.path(), "registry/seats.toml", SEATS);
    put(
        d.path(),
        ".gitignore",
        "homma.local.toml\n.claude/\nhost-config/\nhost-home/\n",
    );
    put(
        d.path(),
        ".shared/rules/everyone.md.tmpl",
        &rule("everyone", ""),
    );
    put(
        d.path(),
        ".shared/rules/leads.md.tmpl",
        &rule("leads", "roles: [coordinator]\n"),
    );
    put(
        d.path(),
        ".shared/principles/stance.md.tmpl",
        "---\ntopics: [stance]\nfires: \"when\"\nkind: reflex\nroles: [review]\n---\n\n# \
         Principle: stance\n\nThe stance.\n",
    );
    put(
        d.path(),
        ".shared/skills/open/SKILL.md.tmpl",
        &skill("open", ""),
    );
    put(
        d.path(),
        ".shared/skills/lead/SKILL.md.tmpl",
        &skill("lead", "roles: [coordinator]\n"),
    );
    put(
        d.path(),
        ".shared/skills/helper/SKILL.md.tmpl",
        &skill("helper", "roles: [review]\nwhere: local\n"),
    );
    put(d.path(), "modes/plain.md.tmpl", &mode("plain", ""));
    put(
        d.path(),
        "modes/lead.md.tmpl",
        &mode("lead", "roles: [coordinator]\n"),
    );
    for args in [&["init", "-q"][..], &["add", "."], &["commit", "-q", "-m", "rows and rules"]] {
        run_git(d.path(), args);
    }
    d
}

fn homma(root: &Path, args: &[&str]) -> std::process::Output {
    bin()
        .arg("--config")
        .arg(root.join("homma.toml"))
        .args(args)
        .env("CLAUDE_CONFIG_DIR", config(root))
        .env("HOME", root.join("host-home"))
        .env_remove(VAR)
        // The variable that says a session is in the cloud, taken off: a test of
        // a place says its place, and every other runs where nothing says one.
        .env_remove("CLAUSE_CLOUD")
        .output()
        .unwrap()
}

fn bind(root: &Path, role: &str) {
    let out = homma(root, &["seat", "bind", "--role", role]);
    assert!(out.status.success(), "{}", text(&out));
}

/// The rows of `rules load` with `args` as json.
fn load(root: &Path, args: &[&str]) -> Vec<serde_json::Value> {
    let mut all = vec!["--output", "json", "rules", "load"];
    all.extend(args);
    let out = homma(root, &all);
    assert!(out.status.success(), "{}", text(&out));
    let doc: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    doc["rows"].as_array().unwrap().clone()
}

/// The names a row of `kind` lists, in the order listed.
fn listed(rows: &[serde_json::Value], kind: &str) -> Vec<String> {
    let row = rows.iter().find(|r| r["kind"] == kind).unwrap();
    let mut names: Vec<String> = row["names"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|n| n["name"].as_str().unwrap().to_string())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

// Mutation: the skills left out of the rows fails the skill listing, the modes left out the mode
// listing, the principles counted with the cards moves `principle-stance` into the card listing;
// a row of a kind admitting without the one function fails the role-bound lists, since `lead` and
// `leads` are for another role.
#[test]
fn audience_rules_load_lists_a_row_a_kind_of_what_the_bound_role_loads() {
    let d = content();
    bind(d.path(), "review");
    let rows = load(d.path(), &everything());
    assert_eq!(
        rows.iter()
            .map(|r| r["kind"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["card", "principle", "skill", "mode"]
    );
    assert_eq!(listed(&rows, "card"), ["everyone"]);
    assert_eq!(listed(&rows, "principle"), ["principle-stance"]);
    assert_eq!(listed(&rows, "skill"), ["helper", "open"]);
    assert_eq!(listed(&rows, "mode"), ["mode-plain"]);
    let skill_row = rows.iter().find(|r| r["kind"] == "skill").unwrap();
    assert_eq!(
        skill_row["bytes"].as_u64().unwrap() as usize,
        "use open".len() + "use helper".len(),
        "a skill is charged by its description"
    );
    let mode_row = rows.iter().find(|r| r["kind"] == "mode").unwrap();
    assert_eq!(
        mode_row["bytes"].as_u64().unwrap() as usize,
        "mode: plain. Use when x.".len(),
        "a mode is charged by the description its skill carries"
    );
}

// Mutation: an admission that takes every role lists `leads` and `lead` for the review session and
// `stance` for the coordinator's; one that reads the audience of the cards alone fails the skills
// of both and the modes of the review session, the coordinator loading both modes either way.
#[test]
fn audience_two_roles_over_one_repository_each_load_their_own_of_every_kind() {
    let d = content();
    for (role, cards, principles, skills, modes) in [
        (
            "coordinator",
            &["everyone", "leads"][..],
            &[][..],
            &["lead", "open"][..],
            &["mode-lead", "mode-plain"][..],
        ),
        (
            "review",
            &["everyone"],
            &["principle-stance"],
            &["helper", "open"],
            &["mode-plain"],
        ),
    ] {
        bind(d.path(), role);
        let mut args = everything();
        args.extend(["--place", "local"]);
        let rows = load(d.path(), &args);
        for (kind, names) in
            [("card", cards), ("principle", principles), ("skill", skills), ("mode", modes)]
        {
            assert_eq!(listed(&rows, kind), names, "{role}: {kind}");
        }
    }
}

// Mutation: the place test left out lists `helper`, which is for a local session, in the cloud
// listing.
#[test]
fn audience_rules_load_takes_the_place_from_the_option_over_the_variable() {
    let d = content();
    bind(d.path(), "review");
    let local = load(d.path(), &["--place", "local"]);
    let cloud = load(d.path(), &["--place", "cloud"]);
    assert_eq!(listed(&local, "skill"), ["helper", "open"]);
    assert_eq!(listed(&cloud, "skill"), ["open"]);
}

// Mutation: `--no-effort` ignored lists `mode-plain`; the modes read in no case fails the control
// beside it.
#[test]
fn audience_rules_load_lists_no_mode_where_no_effort_leaves_no_mode_skill() {
    let d = content();
    bind(d.path(), "review");
    let with = load(d.path(), &modes_only());
    assert_eq!(listed(&with, "mode"), ["mode-plain"]);
    let mut args = modes_only();
    args.push("--no-effort");
    let without = load(d.path(), &args);
    assert!(listed(&without, "mode").is_empty());
}

// Mutation: a scoped count on a skill or a mode row fails the absence of the field; the scoped
// count taken off a principle row fails its presence there; a row left out of the table over every
// kind of session fails the count of rows.
#[test]
fn audience_rules_load_all_gives_a_row_a_kind_for_each_role_and_place() {
    let d = content();
    let mut args = vec!["--all"];
    args.extend(PRINCIPLES);
    let rows = load(d.path(), &args);
    // The role rows of the fixture and a session of no role, at two places, four kinds each.
    let roles = rows
        .iter()
        .map(|r| r["role"].as_str().unwrap().to_string())
        .collect::<std::collections::BTreeSet<_>>();
    assert!(roles.contains("any") && roles.len() >= 3, "{roles:?}");
    assert_eq!(rows.len(), roles.len() * 2 * 4);
    for r in &rows {
        let card = matches!(r["kind"].as_str().unwrap(), "card" | "principle");
        assert_eq!(r.get("scoped_cards").is_some(), card, "{r}");
        assert_eq!(r.get("scoped_bytes").is_some(), card, "{r}");
        assert!(r.get("names").is_none(), "{r}");
    }
    let any_local = |kind: &str| {
        rows.iter()
            .find(|r| r["role"] == "any" && r["place"] == "local" && r["kind"] == kind)
            .unwrap()["cards"]
            .as_u64()
            .unwrap()
    };
    assert_eq!(any_local("card"), 2);
    assert_eq!(any_local("principle"), 1);
    assert_eq!(any_local("skill"), 3);
}

// Mutation: the skill directory read with no test of its existence refuses a repository with no
// skills; a missing directory counted as anything but empty fails the zero.
#[test]
fn audience_rules_load_over_a_repository_with_no_skills_has_an_empty_skill_row() {
    let d = content();
    fs::remove_dir_all(d.path().join(".shared/skills")).unwrap();
    let rows = load(d.path(), &[]);
    let skill = rows.iter().find(|r| r["kind"] == "skill").unwrap();
    assert_eq!(skill["cards"], 0);
    assert_eq!(skill["bytes"], 0);
}

/// The names in `dir`, sorted.
fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .map(|it| {
            it.map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

// Mutation: a render verb that admits by a reader of its own differs from the listing for one role
// at one place; each corpus's names are compared as sets, so one listed and not written, or written
// and not listed, fails.
#[test]
fn audience_what_rules_load_lists_is_what_the_render_verbs_write() {
    let d = content();
    bind(d.path(), "coordinator");
    let rows = load(d.path(), &everything());
    let mut args = vec!["rules", "render"];
    args.extend(PRINCIPLES);
    let out = homma(d.path(), &args);
    assert!(out.status.success(), "{}", text(&out));
    let mut args = vec!["skills", "render"];
    args.extend(modes_only());
    let out = homma(d.path(), &args);
    assert!(out.status.success(), "{}", text(&out));

    let mut cards: Vec<String> = names(&d.path().join(".claude/rules"))
        .into_iter()
        .map(|n| n.trim_end_matches(".md").to_string())
        .collect();
    cards.sort();
    let mut listed_cards = listed(&rows, "card");
    listed_cards.extend(listed(&rows, "principle"));
    listed_cards.sort();
    assert_eq!(cards, listed_cards);

    let mut skills = listed(&rows, "skill");
    skills.extend(listed(&rows, "mode"));
    skills.sort();
    assert_eq!(names(&d.path().join(".claude/skills")), skills);
}

// Mutation: the exclusion left out of `skills render` keeps `lead` for the review session; the
// removal left out of it keeps the earlier directory; a removal of every directory fails
// `foreign`, which no skill claims.
#[test]
fn audience_skills_render_takes_away_what_an_earlier_render_wrote_for_another_role() {
    let d = content();
    bind(d.path(), "coordinator");
    let mut args = vec!["skills", "render"];
    args.extend(modes_only());
    let out = homma(d.path(), &args);
    assert!(out.status.success(), "{}", text(&out));
    fs::create_dir_all(d.path().join(".claude/skills/foreign")).unwrap();
    assert_eq!(names(&d.path().join(".claude/skills")), [
        "foreign",
        "lead",
        "mode-lead",
        "mode-plain",
        "open"
    ]);

    let mut args = vec!["skills", "render", "--role", "review"];
    args.extend(modes_only());
    let out = homma(d.path(), &args);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(names(&d.path().join(".claude/skills")), [
        "foreign",
        "helper",
        "mode-plain",
        "open"
    ]);
}

// Mutation: a role no row answers passed over by either verb fails its refusal naming the role
// and the file.
#[test]
fn audience_a_skill_naming_a_role_no_row_answers_is_refused_by_the_load_and_the_render() {
    let d = content();
    put(
        d.path(),
        ".shared/skills/odd/SKILL.md.tmpl",
        &skill("odd", "roles: [nobody]\n"),
    );
    for args in [&["rules", "load"][..], &["skills", "render"]] {
        let out = homma(d.path(), args);
        assert!(!out.status.success(), "{args:?}");
        let said = text(&out);
        assert!(said.contains("`nobody`") && said.contains("odd"), "{said}");
    }
}
