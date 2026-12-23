//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma tools uncovered` and its third question: a flag a rule or a skill gives a command of homma
//! that the command does not declare. A line is the item's kind and name, the command as written and
//! the reader's line for the flag, apart by tabs, and the verb exits 1 on any.

mod support;

use std::path::Path;

use support::bin;
use support::seats::{IGNORED, MANIFEST, put, run_git, text};

/// The rows of the fixture: the verbs its texts name, each offered to the one seat, so the verb's
/// first two questions find nothing and what is printed is the third's.
const ROWS: &str = r#"
[[tool]]
id = "rows"
description = "The rows."
verb = ["tools", "rows"]
reach = "host"

[[tool]]
id = "ask"
description = "Asks."
verb = ["ask"]
reach = "host"

[[tool]]
id = "status"
description = "The state."
verb = ["status"]
reach = "host"

[[seat_class]]
id = "offerer"
description = "Is offered the verbs."
tools = ["rows", "ask", "status"]

[[seat]]
id = "one"
description = "Offered."
classes = ["offerer"]

[[role]]
id = "worker"
description = "d"
seat = "one"
"#;

/// A skill of the fixture, its manifest holding `body`.
fn skill(body: &str) -> String {
    format!("---\nname: lister\ndescription: \"use lister\"\n---\n\n# lister\n\n{body}\n")
}

/// A rule of the fixture, its card holding `card`.
fn rule(card: &str) -> String {
    format!(
        "---\ntopics: [one]\nfires: \"when it fires\"\nkind: reflex\n---\n\n# one\n\n{card}\n\n<!-- \
         elaboration -->\n\nNothing more.\n"
    )
}

/// The fixture committed, with each of `files` under its root.
fn fixture(files: &[(&str, String)]) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let root = d.path();
    let start = "\n[start]\nshell_tool = \"Bash\"\n";
    put(root, "homma.toml", &format!("{MANIFEST}{start}"));
    put(root, "registry/rows.toml", ROWS);
    put(root, ".gitignore", IGNORED);
    put(root, RULE, &rule("Nothing is named here."));
    for (rel, body) in files {
        put(root, rel, body);
    }
    run_git(root, &["init", "-q"]);
    run_git(root, &["add", "."]);
    run_git(root, &["commit", "-q", "-m", "rows"]);
    d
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

const SKILL: &str = ".shared/skills/lister/SKILL.md.tmpl";
const RULE: &str = ".shared/rules/one.md.tmpl";

// Mutation that fails it: the third question left out of the verb, so a skill goes on naming a
// flag after the flag is gone and the commit hook that runs the verb passes.
#[test]
fn a_skill_line_naming_a_flag_the_verb_does_not_declare_fails() {
    let d = fixture(&[(
        SKILL,
        skill("List them with `homma tools rows --fromat json`."),
    )]);
    let (code, said) = uncovered(d.path());
    assert_eq!(code, Some(1), "{said:?}");
    assert_eq!(said.len(), 1, "{said:?}");
    let fields: Vec<&str> = said[0].split('\t').collect();
    assert_eq!(fields[.. 3], [
        "skill",
        "lister",
        "homma tools rows --fromat json"
    ]);
    assert!(fields[3].starts_with("homma: "), "{}", fields[3]);
    assert!(
        fields[3].contains("--fromat") && fields[3].contains("--format"),
        "{}",
        fields[3]
    );
}

// Mutation that fails it: a span taken whole where its first word is `homma`, which asks neither
// the command after a separator nor the one inside a substitution; or the asking carried past a
// pipe in a span that is taken whole for its placeholder.
#[test]
fn each_command_of_a_span_is_asked_and_a_span_taken_whole_only_to_the_shells_first_character() {
    let body = "`cd x && homma tools rows --fromat json`, `echo $(homma status --quick)` and `homma \
                tools rows <x> | grep -i y`.";
    let d = fixture(&[(SKILL, skill(body))]);
    let (code, said) = uncovered(d.path());
    assert_eq!(code, Some(1), "{said:?}");
    let commands: Vec<&str> = said
        .iter()
        .map(|line| line.split('\t').nth(2).unwrap())
        .collect();
    assert_eq!(
        commands,
        ["homma status --quick", "homma tools rows --fromat json"],
        "{said:?}"
    );
}

// Mutation that fails it: a rule's spans not asked, which the first test's skill does not show.
#[test]
fn a_rule_naming_such_a_flag_fails_the_same_way() {
    let d = fixture(&[(RULE, rule("Run `homma status --quick` first."))]);
    let (code, said) = uncovered(d.path());
    assert_eq!(code, Some(1), "{said:?}");
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].starts_with("rule\tone\thomma status --quick\thomma: "),
        "{}",
        said[0]
    );
}

// Mutation that fails it: a flag the command has, one read from above, a flag that wants its value,
// a flag of another program or one after `--` named as unknown; or the line of a span run, under
// which `homma ask -- x` fails here for want of a summarising pass.
#[test]
fn a_text_naming_flags_the_commands_have_prints_nothing_and_exits_0() {
    let body = "`homma tools rows --format json`, `homma tools rows --dir /w`, `homma status \
                --output json`, `homma tools rows --format`, `homma tools rows | grep -i x`, `homma \
                ask -- --bogus`, `homma ask 'why is -x refused'`, `homma tools rows \
                --format=<fmt>` and `homma status 2>&1`.";
    let d = fixture(&[(SKILL, skill(body)), (RULE, rule("Run `homma status -v`."))]);
    let (code, said) = uncovered(d.path());
    assert_eq!((code, said), (Some(0), Vec::new()));
    // A span that was run would say so here: `ask` with no summarising pass says why on standard
    // error, and `status` over this fixture its own lines.
    let out = bin()
        .arg("--config")
        .arg(d.path().join("homma.toml"))
        .args(["tools", "uncovered"])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stderr), "", "{}", text(&out));
}
