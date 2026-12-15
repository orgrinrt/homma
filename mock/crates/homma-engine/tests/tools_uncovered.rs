//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma tools uncovered` over a content repository of two seats and a rule: a command a tool row
//! covers, a path one seat's allow line covers and a command the other seat's deny line covers
//! pass; one nothing covers is named with its rule, whether it stands in the card or in the
//! elaboration, and a fixture of covered commands prints nothing.

mod support;

use std::path::Path;

use support::bin;
use support::seats::{MANIFEST, content, put, run_git, text};

const CLASSES: &str = "[[denial]]\nid = \"no_drop\"\nreason = \"A drop loses work.\"\ninstead = \
                       \"Keep it.\"\nwords = [\"homma\", \"drop\"]\n\n[[denial]]\nid = \
                       \"no_exact\"\nreason = \"Only the bare one.\"\ninstead = \"Say more.\"\n\
                       lines = [\"Bash(homma exact)\"]\n\n[[seat_class]]\nid = \"allowing\"\n\
                       description = \"Is allowed a script.\"\nlists = [\"scripts\"]\n\n\
                       [[seat_class]]\nid = \"denying\"\ndescription = \"Is denied commands.\"\n\
                       denies = [\"no_drop\", \"no_exact\"]\n";

const SEATS: &str = "[[seat]]\nid = \"one\"\ndescription = \"Allowed.\"\nclasses = \
                     [\"allowing\"]\n\n[[seat]]\nid = \"two\"\ndescription = \"Denied.\"\nclasses \
                     = [\"denying\"]\n";

const ROWS: &str = "[[tool]]\nid = \"checks\"\ndescription = \"Checks.\"\nverb = [\"seat\", \
                    \"check\"]\nreach = \"host\"\n";

const START: &str = "\n[start]\nshell_tool = \"Bash\"\n";

const SURFACE: &str = "\n[surface]\nlists = { scripts = \"lists/scripts.json\" }\n";

/// A rule of the fixture: its card, then its elaboration.
fn rule(card: &str, elaboration: &str) -> String {
    format!(
        "---\ntopics: [one]\nfires: \"when it fires\"\nkind: reflex\n---\n\n# one\n\n{card}\n\n\
         <!-- elaboration -->\n\n{elaboration}\n"
    )
}

/// The fixture committed: two seats, a tool row, a script under `tools/` that is executable and
/// one that is not, the host's shell tool named unless `keys` is false, and `rule` as the rule.
fn fixture(rule: &str, keys: bool) -> tempfile::TempDir {
    let d = content(None);
    let root = d.path();
    let start = if keys { START } else { "" };
    put(root, "homma.toml", &format!("{MANIFEST}{start}{SURFACE}"));
    // The denial of leading words is written under the shell tool, so with the key unset only the
    // seat that names a denial of lines is composed.
    let classes = if keys {
        CLASSES.to_string()
    } else {
        CLASSES.replace(
            "denies = [\"no_drop\", \"no_exact\"]",
            "denies = [\"no_exact\"]",
        )
    };
    put(root, "registry/classes.toml", &classes);
    put(root, "registry/seats.toml", SEATS);
    put(root, "registry/tool_rows.toml", ROWS);
    put(
        root,
        "lists/scripts.json",
        "{\"permissions\": {\"allow\": [\"Bash(tools/lint/run *)\"]}}\n",
    );
    for script in ["tools/lint/run", "tools/lint/other"] {
        put(root, script, "#!/bin/sh\n");
        make_executable(&root.join(script));
    }
    put(root, "tools/notes.txt", "notes\n");
    put(root, ".shared/rules/one.md.tmpl", rule);
    run_git(root, &["add", "."]);
    run_git(root, &["commit", "-q", "-m", "rules and rows"]);
    d
}

#[cfg(unix)]
fn make_executable(file: &Path) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o755)).unwrap();
}

#[cfg(not(unix))]
fn make_executable(_file: &Path) {}

fn uncovered(root: &Path) -> std::process::Output {
    bin()
        .arg("--config")
        .arg(root.join("homma.toml"))
        .args(["tools", "uncovered"])
        .output()
        .unwrap()
}

/// The lines a run printed on standard output.
fn lines(out: &std::process::Output) -> Vec<String> {
    String::from_utf8(out.stdout.clone())
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect()
}

const COVERED: &str = "Run `homma seat check --quiet` first and `tools/lint/run --fast` after; \
                       `homma drop now` is denied; `homma exact` is bare.\n\nSee \
                       `git status`, `tools/notes.txt`, `\"homma nothing\"` and a fence:\n\n```\n\
                       homma fenced\n```";

// Mutation that fails it: the tool rows not looked at (`homma seat check --quiet` named), a seat's
// allow lines not looked at (`tools/lint/run --fast` named), a seat's deny lines not looked at
// (`homma exact` named).
#[test]
fn a_fixture_of_covered_commands_prints_nothing_and_exits_0() {
    let d = fixture(&rule(COVERED, "More in `homma seat check`."), true);
    let out = uncovered(d.path());
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert_eq!(lines(&out), Vec::<String>::new(), "{}", text(&out));
}

// Mutation that fails it: the rule's elaboration not read (`tools/lint/other` goes unnamed), the
// matcher replaced by a prefix test (`homma exact now` goes unnamed, covered by the line
// `Bash(homma exact)` that matches the bare command alone), or a command named without its rule.
#[test]
fn a_command_nothing_covers_is_named_with_its_rule_and_exits_1() {
    let card = "Use `homma unknown verb` and `homma exact now`, and `homma drop now`.";
    let elaboration = "Or `tools/lint/other --all`, `tools/lint/run`, and `tools/lint/other --all` \
                       again.";
    let d = fixture(&rule(card, elaboration), true);
    let out = uncovered(d.path());
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert_eq!(
        lines(&out),
        ["one\thomma exact now", "one\thomma unknown verb", "one\ttools/lint/other --all",],
        "{}",
        text(&out)
    );
}

/// The lines `uncovered` printed over a fixture whose one rule has the card `card`, and its exit.
fn run_over(card: &str) -> (Option<i32>, Vec<String>) {
    let d = fixture(&rule(card, ""), true);
    let out = uncovered(d.path());
    (out.status.code(), lines(&out))
}

// Mutation that fails it: a span cut to its first word or at a separator, which names the span
// covered by the line of its leading words for want of the rest, or covers the span that begins
// with a command no line covers because a later one is.
#[test]
fn a_span_of_two_commands_or_with_a_substitution_is_covered_where_its_whole_text_is() {
    // The whole text begins with the words of the allow line `Bash(tools/lint/run *)` and of the
    // deny line `Bash(homma drop *)`, so the later command and the substitution are no matter.
    let covered = "`tools/lint/run --fast && tools/lint/other`, `homma drop now; rm x`, \
                   `tools/lint/run $(tools/lint/other)` and `homma drop $(git status)`.";
    assert_eq!(run_over(covered), (Some(0), Vec::new()));
    // The whole text is matched by no line, though its later command is the one a line covers.
    let (code, said) = run_over("`tools/lint/other && tools/lint/run --fast`");
    assert_eq!(code, Some(1));
    assert_eq!(said, ["one\ttools/lint/other && tools/lint/run --fast"]);
}

// Mutation that fails it: an assignment or a wrapper taken off the span before it is matched, which
// covers the span behind the wrapper by the line of the command behind it.
#[test]
fn a_span_behind_a_wrapper_is_matched_as_written() {
    // `tools/lint/other` is a path under the root, so the span is a command, and the allow line
    // covers `tools/lint/run --fast`, which is the text only behind that wrapper.
    let (code, said) = run_over("`tools/lint/other tools/lint/run --fast`");
    assert_eq!(code, Some(1));
    assert_eq!(said, ["one\ttools/lint/other tools/lint/run --fast"]);
    // The same text with the allowed command first is covered as written.
    assert_eq!(
        run_over("`tools/lint/run tools/lint/other`"),
        (Some(0), Vec::new())
    );
}

// Mutation that fails it: the first word of a span not looked at, which names a span that begins
// with `cd` or with an assignment, whatever command follows it.
#[test]
fn a_span_beginning_with_cd_or_an_assignment_names_nothing() {
    let card = "`cd tools && tools/lint/other`, `cd tools; homma unknown verb`, `FOO=1 \
                tools/lint/other` and `timeout 5 homma unknown verb`.";
    assert_eq!(run_over(card), (Some(0), Vec::new()));
}

// Mutation that fails it: the key not looked at, which leaves the command no tool row covers
// named or covered by no line at all, and the line that names the key missing.
#[test]
fn an_unset_shell_tool_is_one_line_naming_the_key_where_a_command_needs_a_match() {
    let d = fixture(
        &rule("Run `homma seat check` and `homma unknown verb`.", ""),
        false,
    );
    let out = uncovered(d.path());
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let said = lines(&out);
    assert_eq!(said.len(), 1, "{}", text(&out));
    assert!(said[0].contains("[start] shell_tool"), "{}", said[0]);
    let covered = fixture(&rule("Run `homma seat check` alone.", ""), false);
    let out = uncovered(covered.path());
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
}
