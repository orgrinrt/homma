//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The second question of `homma tools uncovered` over the principles and the modes: a `homma`
//! command one names that the seat it is admitted for is not offered, read where `rules load`
//! reads them, by the options it takes for them.

mod support;

use std::path::Path;

use support::bin;
use support::seats::{IGNORED, MANIFEST, put, run_git, text};

/// The rows of the fixture: one tool row, two classes, two seats and the role of each. The seat
/// `offering_seat` is offered `homma seat given` and `bare_seat` is offered no verb.
const ROWS: &str = r#"
[[tool]]
id = "given"
description = "Given."
verb = ["seat", "given"]
reach = "host"

[[seat_class]]
id = "offerer"
description = "Is offered the verb."
tools = ["given"]

[[seat_class]]
id = "bare"
description = "Gives nothing."

[[seat]]
id = "offering_seat"
description = "Offered."
classes = ["offerer"]

[[seat]]
id = "bare_seat"
description = "Offered nothing."
classes = ["bare"]

[[role]]
id = "offering"
description = "d"
seat = "offering_seat"

[[role]]
id = "bare"
description = "d"
seat = "bare_seat"
"#;

/// The options that name the principles.
const PRINCIPLES: [&str; 6] = [
    "--principles",
    ".shared/principles",
    "--principle-prefix",
    "principle-",
    "--principle-title",
    "Principle: ",
];

/// The options that name the modes.
const MODES: [&str; 6] = ["--modes", "modes", "--mode-prefix", "mode-", "--mode-body-max", "500"];

/// A principle of the fixture: the audience lines, then the card.
fn principle(name: &str, audience: &str, card: &str) -> String {
    format!(
        "---\ntopics: [{name}]\nfires: \"when\"\nkind: reflex\n{audience}---\n\n# Principle: \
         {name}\n\n{card}\n"
    )
}

/// A mode of the fixture: the audience lines, then the body.
fn mode(name: &str, audience: &str, body: &str) -> String {
    format!(
        "---\ntype: {name}\neffort: high\nwhen: \"x\"\nskills: []\ntools: []\nends_turn: \
         false\n{audience}---\n\n{body}\n"
    )
}

/// The fixture committed: the rows, a rule that names no command, the host's shell tool named, and
/// each of `files` under the root.
fn fixture(files: &[(&str, String)]) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let root = d.path();
    put(
        root,
        "homma.toml",
        &format!("{MANIFEST}\n[start]\nshell_tool = \"Bash\"\n"),
    );
    put(root, "registry/rows.toml", ROWS);
    put(root, ".gitignore", IGNORED);
    put(
        root,
        ".shared/rules/plain.md.tmpl",
        "---\ntopics: [plain]\nfires: \"when\"\nkind: reflex\n---\n\n# plain\n\nNo command \
         here.\n",
    );
    for (rel, body) in files {
        put(root, rel, body);
    }
    run_git(root, &["init", "-q"]);
    run_git(root, &["add", "."]);
    run_git(root, &["commit", "-q", "-m", "rows"]);
    d
}

/// What `tools uncovered` printed over `root` with `options`: its exit and the lines on standard
/// output.
fn uncovered(root: &Path, options: &[&str]) -> (Option<i32>, Vec<String>) {
    let out = bin()
        .arg("--config")
        .arg(root.join("homma.toml"))
        .args(["tools", "uncovered"])
        .args(options)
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

// Mutation that fails it: the principles not read, which prints nothing of them; the audience of a
// principle not read, which also names `lead` for `bare_seat`, which the principle is withheld from;
// or the card's code spans not read, which leaves the lines out. With no option given the principles
// are not read, and nothing of them is printed.
#[test]
fn not_offered_names_a_verb_a_principle_names_that_its_seat_is_not_offered() {
    let d = fixture(&[
        (
            ".shared/principles/lead.md.tmpl",
            principle(
                "lead",
                "roles: [offering]\n",
                "Run `homma seat check`, which is offered no seat.",
            ),
        ),
        (
            ".shared/principles/fine.md.tmpl",
            principle("fine", "", "Run `homma seat given`."),
        ),
    ]);
    let (code, said) = uncovered(d.path(), &PRINCIPLES);
    assert_eq!(code, Some(1), "{said:?}");
    assert_eq!(said, [
        line(
            "bare_seat",
            "principle",
            "principle-fine",
            "homma seat given"
        ),
        line(
            "offering_seat",
            "principle",
            "principle-lead",
            "homma seat check"
        ),
    ]);
    // The options not given, the principles are not read.
    let (code, said) = uncovered(d.path(), &[]);
    assert_eq!((code, said), (Some(0), Vec::new()));
}

// Mutation that fails it: the modes not read, which prints nothing of the mode `lead`; the audience
// of a mode not read, which also names `lead` for `bare_seat`; the spans of the body as authored
// and not as the skill the render writes holds them, which names `homma seat {{ name }}`;
// `--no-effort` ignored, which leaves the lines in the last run.
#[test]
fn not_offered_names_a_verb_a_mode_names_that_its_seat_is_not_offered() {
    let d = fixture(&[
        (
            "modes/lead.md.tmpl",
            mode(
                "lead",
                "roles: [offering]\n",
                "Run `homma seat check`, which is offered no seat.",
            ),
        ),
        (
            "modes/fine.md.tmpl",
            mode("fine", "", "Run `homma seat {{ name }}`."),
        ),
    ]);
    let (code, said) = uncovered(d.path(), &MODES);
    assert_eq!(code, Some(1), "{said:?}");
    assert_eq!(said, [
        line("bare_seat", "mode", "mode-fine", "homma seat fine"),
        line("offering_seat", "mode", "mode-fine", "homma seat fine"),
        line("offering_seat", "mode", "mode-lead", "homma seat check"),
    ]);
    // The options not given, the modes are not read.
    let (code, said) = uncovered(d.path(), &[]);
    assert_eq!((code, said), (Some(0), Vec::new()));
    // A change of effort that leaves no mode skill leaves no mode to ask.
    let mut options = MODES.to_vec();
    options.push("--no-effort");
    let (code, said) = uncovered(d.path(), &options);
    assert_eq!((code, said), (Some(0), Vec::new()));
}
