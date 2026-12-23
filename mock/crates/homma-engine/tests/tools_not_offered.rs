//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma tools uncovered` and its second question: a `homma` command a rule or a skill names that
//! the seat it is admitted for is not offered. A line is the seat, the kind, the name, the command
//! and `not offered`, apart by tabs, and the verb exits 1 on any.

mod support;

use std::path::Path;

use support::bin;
use support::seats::{IGNORED, MANIFEST, put, run_git, text};

/// The rows of the fixture: three tool rows, a denial of one verb by a line, three classes, four
/// seats and the roles that name them. The seat `shared_seat` is named by two roles, the seat
/// `unnamed_seat` by none, and the role `forming` forms a seat of a class of its own.
const ROWS: &str = r#"
[[tool]]
id = "checks"
description = "Checks."
verb = ["seat", "check"]
reach = "host"

[[tool]]
id = "given"
description = "Given."
verb = ["seat", "given"]
reach = "host"

[[tool]]
id = "denied"
description = "Denied."
verb = ["seat", "denied"]
reach = "host"

[[denial]]
id = "no_given"
reason = "r"
instead = "i"
lines = ["Bash(homma seat given)"]

[[seat_class]]
id = "offerer"
description = "Is offered the verbs, bar one."
tools = ["checks", "given", "denied"]
denies = ["no_given"]

[[seat_class]]
id = "lister"
description = "Is allowed a list and offered no verb."
lists = ["scripts"]

[[seat_class]]
id = "bare"
description = "Gives nothing."

[[seat]]
id = "offering_seat"
description = "Offered."
classes = ["offerer"]

[[seat]]
id = "shared_seat"
description = "Offered, named by two roles."
classes = ["offerer"]

[[seat]]
id = "listing_seat"
description = "Allowed a list."
classes = ["lister"]

[[seat]]
id = "unnamed_seat"
description = "Named by no role."
classes = ["bare"]

[[role]]
id = "offering"
description = "d"
seat = "offering_seat"

[[role]]
id = "first"
description = "d"
seat = "shared_seat"

[[role]]
id = "second"
description = "d"
seat = "shared_seat"

[[role]]
id = "listing"
description = "d"
seat = "listing_seat"

[[role]]
id = "forming"
description = "d"
classes = ["bare"]
"#;

/// The allow line of the guarded list the class `lister` holds: it covers `homma seat check` and
/// every verb after it, for the seat that holds it.
const LIST: &str = "{\"permissions\": {\"allow\": [\"Bash(homma seat check *)\"]}}\n";

/// A rule of the fixture: the audience lines, then the card, then the elaboration.
fn rule(name: &str, audience: &str, card: &str, elaboration: &str) -> String {
    format!(
        "---\ntopics: [{name}]\nfires: \"when it fires\"\nkind: reflex\n{audience}---\n\n# \
         {name}\n\n{card}\n\n<!-- elaboration -->\n\n{elaboration}\n"
    )
}

/// A skill of the fixture: its manifest holds `body`.
fn skill(name: &str, audience: &str, body: &str) -> String {
    format!("---\nname: {name}\ndescription: \"use {name}\"\n{audience}---\n\n# {name}\n\n{body}\n")
}

/// The fixture committed: the rows, the list, the host's shell tool named, and each of `files`
/// under the root.
fn fixture(files: &[(&str, String)]) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let root = d.path();
    let start = "\n[start]\nshell_tool = \"Bash\"\n";
    let surface = "\n[surface]\nlists = { scripts = \"lists/scripts.json\" }\n";
    put(root, "homma.toml", &format!("{MANIFEST}{start}{surface}"));
    put(root, "registry/rows.toml", ROWS);
    put(root, "lists/scripts.json", LIST);
    put(root, ".gitignore", IGNORED);
    for (rel, body) in files {
        put(root, rel, body);
    }
    run_git(root, &["init", "-q"]);
    run_git(root, &["add", "."]);
    run_git(root, &["commit", "-q", "-m", "rows"]);
    d
}

/// A fixture of rules, each `(name, audience, card, elaboration)`, and skills, each `(name,
/// audience, body)`.
fn over(rules: &[(&str, &str, &str, &str)], skills: &[(&str, &str, &str)]) -> tempfile::TempDir {
    let mut files = Vec::new();
    for (name, audience, card, elaboration) in rules {
        files.push((
            format!(".shared/rules/{name}.md.tmpl"),
            rule(name, audience, card, elaboration),
        ));
    }
    for (name, audience, body) in skills {
        files.push((
            format!(".shared/skills/{name}/SKILL.md.tmpl"),
            skill(name, audience, body),
        ));
    }
    let files: Vec<(&str, String)> = files.iter().map(|(p, b)| (p.as_str(), b.clone())).collect();
    fixture(&files)
}

/// What `tools uncovered` printed over `root`: its exit and the lines on standard output.
fn uncovered(root: &Path) -> (Option<i32>, Vec<String>) {
    let out = bin()
        .arg("--config")
        .arg(root.join("homma.toml"))
        .args(["tools", "uncovered"])
        .output()
        .unwrap();
    let lines = String::from_utf8(out.stdout.clone())
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect();
    assert!(
        out.status.code() == Some(0) || out.status.code() == Some(1),
        "{}",
        text(&out)
    );
    (out.status.code(), lines)
}

/// The line that names `command` of the item `name` of `kind` for `seat`.
fn line(seat: &str, kind: &str, name: &str, command: &str) -> String {
    format!("{seat}\t{kind}\t{name}\t{command}\tnot offered")
}

// Mutation that fails it: a question that names a verb the seat is offered (`homma seat check` of
// the offering seats), one that reads no deny line (`homma seat given` of them left out), or one
// that asks the seat no role names (`unnamed_seat` named); a span that is no `homma` command named
// (`git status`), a fenced command named, or a command of the same text named twice.
#[test]
fn not_offered_names_a_verb_the_seat_is_not_offered_per_seat_and_an_offered_one_is_not() {
    let card = "Run `homma seat check` and `homma seat given`, then `git status`; again `homma seat \
                given`.\n\n```\nhomma seat denied\n```";
    let d = over(&[("everyone", "", card, "")], &[]);
    let (code, said) = uncovered(d.path());
    assert_eq!(code, Some(1));
    let named = |seat, command| line(seat, "rule", "everyone", command);
    assert_eq!(said, [
        named("forming", "homma seat check"),
        named("forming", "homma seat given"),
        named("listing_seat", "homma seat check"),
        named("listing_seat", "homma seat given"),
        named("offering_seat", "homma seat given"),
        named("shared_seat", "homma seat given"),
    ]);
}

// Mutation that fails it: the allow line of a guarded list judged as offering the verb, which
// leaves the lines of `listing_seat` out, though the line covers `homma seat check` and the first
// question of the verb takes the command as covered.
#[test]
fn not_offered_holds_where_an_allow_line_of_a_guarded_list_covers_the_command() {
    let d = over(&[("everyone", "", "Run `homma seat check`.", "")], &[]);
    let (code, said) = uncovered(d.path());
    assert_eq!(code, Some(1));
    assert!(
        said.contains(&line(
            "listing_seat",
            "rule",
            "everyone",
            "homma seat check"
        )),
        "{said:?}"
    );
}

// Mutation that fails it: the audience of a rule not read, which names `leads` for every seat and
// not for `offering_seat` alone, or a rule's elaboration not read (`leads` names `given` in its
// elaboration only).
#[test]
fn not_offered_prints_nothing_for_a_seat_a_rule_is_withheld_from() {
    let d = over(
        &[
            (
                "leads",
                "roles: [offering]\n",
                "No command here.",
                "Run `homma seat given`.",
            ),
            (
                "quiet",
                "roles: [listing]\n",
                "Run `homma seat denied` first.",
                "",
            ),
        ],
        &[],
    );
    let (code, said) = uncovered(d.path());
    assert_eq!(code, Some(1));
    assert_eq!(said, [
        line("listing_seat", "rule", "quiet", "homma seat denied"),
        line("offering_seat", "rule", "leads", "homma seat given"),
    ]);
}

// Mutation that fails it: only the first of the roles that name a seat asked, which leaves the rule
// of the second role withheld from `shared_seat`, or only the last, which leaves out the first.
#[test]
fn not_offered_asks_a_seat_named_by_several_roles_what_any_of_them_admits() {
    let d = over(
        &[
            (
                "by_first",
                "roles: [first]\n",
                "Run `homma seat given`.",
                "",
            ),
            (
                "by_second",
                "roles: [second]\n",
                "Run `homma seat given`.",
                "",
            ),
        ],
        &[],
    );
    let (code, said) = uncovered(d.path());
    assert_eq!(code, Some(1));
    assert_eq!(said, [
        line("shared_seat", "rule", "by_first", "homma seat given"),
        line("shared_seat", "rule", "by_second", "homma seat given"),
    ]);
}

// Mutation that fails it: a role that names classes not asked for the seat it forms, which leaves
// the line of `forming` out, or a rule for another role asked of it.
#[test]
fn not_offered_asks_the_seat_a_role_forms_through_that_role() {
    let d = over(
        &[
            (
                "for_formed",
                "roles: [forming]\n",
                "Run `homma seat check`.",
                "",
            ),
            (
                "for_offering",
                "roles: [offering]\n",
                "Run `homma seat check`.",
                "",
            ),
        ],
        &[],
    );
    let (code, said) = uncovered(d.path());
    assert_eq!(code, Some(1));
    assert_eq!(said, [line(
        "forming",
        "rule",
        "for_formed",
        "homma seat check"
    )]);
}

// Mutation that fails it: the skills not read, which prints nothing of them; the audience of a
// skill not read, which names `lead` for every seat; or a skill's manifest read for its words and
// not its code spans, which names `homma` and `seat` apart.
#[test]
fn not_offered_asks_a_skill_as_a_rule_by_the_code_spans_of_its_manifest() {
    let d = over(&[("plain", "", "No command here.", "")], &[
        (
            "lead",
            "roles: [offering]\n",
            "Run `homma seat given` here.",
        ),
        (
            "anyone",
            "",
            "Run `homma seat check`, which `offering_seat` is offered.",
        ),
        ("other", "roles: [first]\n", "Run `homma seat given`."),
    ]);
    let (code, said) = uncovered(d.path());
    assert_eq!(code, Some(1));
    assert_eq!(said, [
        line("forming", "skill", "anyone", "homma seat check"),
        line("listing_seat", "skill", "anyone", "homma seat check"),
        line("offering_seat", "skill", "lead", "homma seat given"),
        line("shared_seat", "skill", "other", "homma seat given"),
    ]);
}

// Mutation that fails it: an exit 1 whatever the lines, or an item asked of a seat its audience
// leaves out: here the two seats that load the rule are offered the verb it names, and `forming`
// and `listing_seat`, which are not, load neither item.
#[test]
fn not_offered_prints_nothing_and_exits_0_where_every_seat_admitting_an_item_is_offered_it() {
    let d = over(
        &[(
            "fine",
            "roles: [offering, first]\n",
            "Run `homma seat check`.",
            "",
        )],
        &[("fine", "roles: [offering]\n", "Run `homma seat denied`.")],
    );
    assert_eq!(uncovered(d.path()), (Some(0), Vec::new()));
}

// Mutation that fails it: a span taken whole, which names nothing of one that begins with another
// command and names the whole span for its first.
#[test]
fn not_offered_asks_each_command_of_a_span() {
    let d = over(
        &[(
            "fine",
            "roles: [offering]\n",
            "Run `cd x && homma seat given | cat`, and `homma seat given <seat>`.",
            "",
        )],
        &[],
    );
    let (code, said) = uncovered(d.path());
    assert_eq!(code, Some(1));
    let said: Vec<&str> = said
        .iter()
        .filter(|l| l.ends_with("not offered"))
        .map(String::as_str)
        .collect();
    assert_eq!(said, [
        line("offering_seat", "rule", "fine", "homma seat given"),
        line("offering_seat", "rule", "fine", "homma seat given <seat>"),
    ]);
}
