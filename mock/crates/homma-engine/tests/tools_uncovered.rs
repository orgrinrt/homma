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

// Mutation that fails it: a span taken whole, which covers the later command and the nested one by
// the line of the first, or names nothing of a span that begins with `cd`.
#[test]
fn a_span_of_several_commands_is_asked_of_each_nested_ones_among_them() {
    let covered = "`tools/lint/run --fast && homma drop now`, `homma drop now; rm x` and \
                   `tools/lint/run $(homma exact)`.";
    assert_eq!(run_over(covered), (Some(0), Vec::new()));
    let card = "`tools/lint/run --fast && tools/lint/other -a`, `homma drop $(homma one)`, `cd tools \
                && tools/lint/other -b`, `cd tools; homma two` and `if homma three; then ls; fi`.";
    let (code, said) = run_over(card);
    assert_eq!(code, Some(1));
    assert_eq!(said, [
        "one\thomma one",
        "one\thomma three",
        "one\thomma two",
        "one\ttools/lint/other -a",
        "one\ttools/lint/other -b",
    ]);
}

// Mutation that fails it: the span named in part, dropped or reported where it does not read as a
// call, or one that begins with a quote taken for a command.
#[test]
fn a_span_that_does_not_read_as_a_call_is_one_command_whole() {
    assert_eq!(
        run_over("`homma drop <name>`, `tools/lint/run [--fast] <file>` and `\"homma\" <name>`."),
        (Some(0), Vec::new())
    );
    let (code, said) = run_over("`homma unknown <name>`");
    assert_eq!(code, Some(1));
    assert_eq!(said, ["one\thomma unknown <name>"]);
    // Between two words a shell reads it as two redirections, and the span as the bare command, which
    // the line `Bash(homma exact)` covers.
    let (code, said) = run_over("`homma exact <name> now` and `homma unknown <name> --all`");
    assert_eq!(code, Some(1));
    assert_eq!(said, [
        "one\thomma exact <name> now",
        "one\thomma unknown <name> --all"
    ]);
}

// Mutation that fails it: an assignment left on, or a wrapper the table does not list taken off.
#[test]
fn a_command_behind_an_assignment_or_a_listed_wrapper_is_asked_for_as_itself() {
    let (code, said) = run_over("`FOO=1 tools/lint/other` and `timeout 5 homma unknown verb`");
    assert_eq!(code, Some(1));
    assert_eq!(said, ["one\ttools/lint/other"]);
    let d = fixture(
        &rule(
            "`timeout 5 homma unknown verb` and `timeout 5 homma drop x`",
            "",
        ),
        true,
    );
    put(
        d.path(),
        "homma.toml",
        &format!("{MANIFEST}{START}wrappers = [{{ word = \"timeout\", takes = 1 }}]\n{SURFACE}"),
    );
    let out = uncovered(d.path());
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert_eq!(lines(&out), ["one\thomma unknown verb"]);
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
