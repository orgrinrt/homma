//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat denied`: the call the host hands a hook on standard input, answered from the denials
//! of the bound seat by the lines with no parentheses. A refusal is one line on standard error
//! with exit 2, nothing and exit 0 where no such line refuses the call, and one line with exit 1
//! where the call, a key or the record does not read.

mod support;

use std::path::Path;

use support::seats::{MANIFEST, VAR, content, put, run_git, seat, text};

/// The reason and the allowed form of the denials, each a sentinel no other verb may print.
const REASON: &str = "REASONSENTINEL a fetch leaves the machine.";
const INSTEAD: &str = "INSTEADSENTINEL read the stored page.";

const DENIALS: &str = "[[denial]]\nid = \"no_fetch\"\nreason = \"REASONSENTINEL a fetch leaves the \
                       machine.\"\ninstead = \"INSTEADSENTINEL read the stored page.\"\ntool = \
                       \"WebFetch\"\n\n[[denial]]\nid = \"no_server\"\nreason = \"That server is \
                       closed.\"\ninstead = \"Use the other.\"\nlines = [\"mcp__closed\", \
                       \"Bash(rm:*)\"]\n\n[[denial]]\nid = \"no_restore\"\nreason = \"A restore \
                       loses work.\"\ninstead = \"Commit first.\"\nwords = [\"git\", \
                       \"restore\"]\n\n[[seat_class]]\nid = \"closer\"\ndescription = \"Denies \
                       calls.\"\ndenies = [\"no_fetch\", \"no_server\", \
                       \"no_restore\"]\n\n[[role]]\nid = \"closed\"\ndescription = \"Forms a seat \
                       that denies.\"\nclasses = [\"closer\", \"plain\"]\n\n[[role]]\nid = \
                       \"open\"\ndescription = \"Forms a seat that denies nothing.\"\nclasses = \
                       [\"plain\"]\n";

/// The key of the host's call, one level and then two.
const START: &str = "\n[start]\ncall_tool_field = [\"tool_name\"]\ncall_command_field = \
                     [\"tool_input\", \"command\"]\nshell_tool = \"Bash\"\n";

/// The fixture committed: the denials, the classes and roles that give them, and the host keys.
fn fixture(start: &str) -> tempfile::TempDir {
    let d = content(None);
    put(d.path(), "homma.toml", &format!("{MANIFEST}{start}"));
    put(d.path(), "registry/denials.toml", DENIALS);
    run_git(d.path(), &["add", "."]);
    run_git(d.path(), &["commit", "-q", "-m", "denials"]);
    d
}

/// The fixture with the role `role` bound.
fn bound(role: &str, start: &str) -> tempfile::TempDir {
    let d = fixture(start);
    let out = seat(d.path(), Some(role), &["bind"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    d
}

/// `homma seat denied` over `root`, `payload` on its standard input.
fn denied(root: &Path, payload: &str) -> std::process::Output {
    support::bin()
        .arg("--config")
        .arg(root.join("homma.toml"))
        .args(["seat", "denied"])
        .env_remove(VAR)
        .env("CLAUDE_CONFIG_DIR", root.join("host-config"))
        .write_stdin(payload)
        .output()
        .unwrap()
}

fn call(tool: &str) -> String {
    format!("{{\"tool_name\":\"{tool}\",\"tool_input\":{{\"command\":\"rm -rf x\"}}}}")
}

fn stderr(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stderr).to_string()
}

fn stdout(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stdout).to_string()
}

// Mutation that fails it: the exit 1 for a refusal (the host lets the call go on), the line on
// standard output, a line that lacks the denial's id, reason or allowed form, or more than one line.
#[test]
fn a_call_a_line_with_no_parentheses_refuses_exits_2_with_one_line_on_standard_error() {
    let d = bound("closed", START);
    let out = denied(d.path(), &call("WebFetch"));
    assert_eq!(out.status.code(), Some(2), "{}", text(&out));
    assert_eq!(stdout(&out), "");
    assert_eq!(stderr(&out), format!("`no_fetch` {REASON} {INSTEAD}\n"));
    // A server's name refuses every tool of that server.
    let out = denied(d.path(), &call("mcp__closed__read"));
    assert_eq!(out.status.code(), Some(2), "{}", text(&out));
    assert!(stderr(&out).starts_with("`no_server` "), "{}", stderr(&out));
}

// Mutation that fails it: a line printed or an exit other than 0 where no line refuses the call, a
// line of one word before a colon matched against the call, or the denials of every row looked at where the
// seat's classes give some.
#[test]
fn a_call_no_line_with_no_parentheses_refuses_exits_0_and_prints_nothing() {
    let d = bound("closed", START);
    // The tool itself is no line's, and `Bash(rm:*)` refuses the shell call at the host.
    for tool in ["Read", "WebSearch", "Bash", "mcp__closed2__read"] {
        let out = denied(d.path(), &call(tool));
        assert_eq!(out.status.code(), Some(0), "{tool}: {}", text(&out));
        assert_eq!(text(&out), "", "{tool}");
    }
    // A seat whose classes give no denial refuses no call, the rows holding the denials as they do.
    let open = bound("open", START);
    let out = denied(open.path(), &call("WebFetch"));
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert_eq!(text(&out), "");
}

// Mutation that fails it: a seat read where none is bound, which prints a line or exits non-zero
// over a call or a payload that does not read.
#[test]
fn with_no_seat_bound_it_prints_nothing_and_exits_0() {
    let d = fixture(START);
    for payload in [call("WebFetch"), "not json".to_string(), String::new()] {
        let out = denied(d.path(), &payload);
        assert_eq!(out.status.code(), Some(0), "{payload}: {}", text(&out));
        assert_eq!(text(&out), "", "{payload}");
    }
}

/// The ids of the denial rows the binding record under `root` holds, sorted.
fn recorded_denials(root: &Path) -> Vec<String> {
    let held: toml::Table =
        toml::from_str(&support::seats::record(root).expect("a binding record")).unwrap();
    let mut ids: Vec<String> = held["denials"]
        .as_array()
        .expect("the record holds its denials")
        .iter()
        .map(|d| d["id"].as_str().unwrap().to_string())
        .collect();
    ids.sort();
    ids
}

// Mutation that fails it: `bind` recording every denial row of the content repository, the one of
// a class the seat does not have among them.
#[test]
fn the_binding_record_holds_the_denial_rows_of_the_seat_s_classes_and_no_other() {
    let d = fixture(START);
    put(
        d.path(),
        "registry/other.toml",
        "[[denial]]\nid = \"no_search\"\nreason = \"A search leaves the machine.\"\ninstead = \
         \"Read the stored page.\"\ntool = \"WebSearch\"\n\n[[seat_class]]\nid = \
         \"other\"\ndescription = \"Denies a search.\"\ndenies = [\"no_search\"]\n",
    );
    run_git(d.path(), &["add", "."]);
    run_git(d.path(), &[
        "commit",
        "-q",
        "-m",
        "a class the seat has not",
    ]);
    let out = seat(d.path(), Some("closed"), &["bind"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert_eq!(recorded_denials(d.path()), [
        "no_fetch",
        "no_restore",
        "no_server"
    ]);
    let out = seat(d.path(), Some("open"), &["bind"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert!(recorded_denials(d.path()).is_empty());
}

// Mutation that fails it: a payload that does not read answered with exit 2 or 0, a line that holds
// the payload's text, or a field read as text where it is a number or an object.
#[test]
fn a_call_that_does_not_read_prints_one_line_naming_the_field_and_exits_1() {
    let d = bound("closed", START);
    for payload in [
        "not json",
        "[1]",
        "{\"tool_input\":{}}",
        "{\"tool_name\":3,\"secret\":\"PAYLOADSENTINEL\"}",
        "{\"tool_name\":{\"x\":\"PAYLOADSENTINEL\"}}",
    ] {
        let out = denied(d.path(), payload);
        assert_eq!(out.status.code(), Some(1), "{payload}: {}", text(&out));
        assert_eq!(stdout(&out), "");
        assert_eq!(stderr(&out).lines().count(), 1, "{}", stderr(&out));
        assert!(stderr(&out).contains("`tool_name`"), "{}", stderr(&out));
        assert!(!text(&out).contains("PAYLOADSENTINEL"), "{}", text(&out));
    }
}

// Mutation that fails it: a key unset read as a default field, which answers a call without the
// key, or a line that does not name the key.
#[test]
fn a_key_the_verb_needs_unset_prints_one_line_naming_it_and_exits_1() {
    let d = bound("closed", "\n[start]\nshell_tool = \"Bash\"\n");
    let out = denied(d.path(), &call("WebFetch"));
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert_eq!(stderr(&out).lines().count(), 1, "{}", stderr(&out));
    assert!(
        stderr(&out).contains("`[start] call_tool_field`"),
        "{}",
        stderr(&out)
    );
}

// Mutation that fails it: the levels of the field read at the first level alone, which answers no
// call of a host that nests the tool's name.
#[test]
fn the_tool_s_name_is_read_at_the_levels_the_key_names() {
    let d = bound(
        "closed",
        "\n[start]\ncall_tool_field = [\"call\", \"tool\"]\nshell_tool = \"Bash\"\n",
    );
    let out = denied(d.path(), "{\"call\":{\"tool\":\"WebFetch\"}}");
    assert_eq!(out.status.code(), Some(2), "{}", text(&out));
    let out = denied(d.path(), "{\"tool\":\"WebFetch\"}");
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
}

/// `homma <args>` over `root`, `stdin` on its standard input where one is given, the host's config
/// directory under the root and no role in the environment.
fn homma(root: &Path, args: &[&str], stdin: Option<&str>) -> std::process::Output {
    std::fs::create_dir_all(root.join("host-config")).unwrap();
    let mut cmd = support::bin();
    cmd.arg("--config")
        .arg(root.join("homma.toml"))
        .args(args)
        .env_remove(VAR)
        .env("CLAUDE_CONFIG_DIR", root.join("host-config"));
    if let Some(stdin) = stdin {
        cmd.write_stdin(stdin);
    }
    cmd.output().unwrap()
}

/// The verbs of `homma <family>`, as its help names them.
fn verbs_of(root: &Path, family: &str) -> Vec<String> {
    let out = homma(root, &[family, "--help"], None);
    assert!(out.status.success(), "{}", text(&out));
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .skip_while(|l| !l.starts_with("commands:"))
        .skip(1)
        .take_while(|l| l.starts_with("  "))
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_string)
        .collect()
}

/// Every run of `homma <family> <verb>` the test makes, each its arguments after the verb; none for
/// `seat denied`, the one verb that prints the two.
fn runs(family: &str, verb: &str) -> Vec<Vec<&'static str>> {
    match (family, verb) {
        ("seat", "denied") => vec![],
        ("seat", "bind") => vec![vec!["--role", "closed"]],
        ("seat", "check") => vec![vec![], vec!["closed"]],
        ("seat", "may-dispatch") => vec![vec!["reviewer"]],
        ("seat", "given") => vec![vec![], vec!["closed"], vec!["--against", "against.json"]],
        ("seat", "offered") => vec![vec![], vec!["--denied"], vec!["closed"]],
        ("seat", "identity") => vec![vec![], vec!["--address"]],
        ("surface", "guarded" | "by-hand" | "write" | "check") => vec![vec![]],
        ("surface", "show") => vec![vec![], vec!["no_fetch"]],
        ("surface", "put") => vec![vec!["handed"]],
        ("surface", "unlisted") => vec![vec!["vendor-keys.txt"]],
        ("surface", "changes") => vec![vec!["HEAD~1..HEAD"], vec![]],
        (family, other) => panic!("the test names no run of `{family} {other}`; add one"),
    }
}

// Mutation that fails it: another verb that prints a denial's reason or allowed form, which
// carries the sentinels; or `seat denied` that prints neither. Seen red with `surface check`, a
// verb this test holds that the one before it did not, printing the reason of each denial the
// binding record holds.
#[test]
fn no_other_verb_prints_a_denial_s_reason_or_form() {
    let d = bound("closed", START);
    let root = d.path();
    let refused = denied(root, &call("WebFetch"));
    assert!(
        stderr(&refused).contains("REASONSENTINEL"),
        "{}",
        text(&refused)
    );
    assert!(
        stderr(&refused).contains("INSTEADSENTINEL"),
        "{}",
        text(&refused)
    );
    // `changes` reads committed rows: the denial's two texts changed, still carrying the sentinels.
    put(
        root,
        "registry/denials.toml",
        &DENIALS
            .replace("REASONSENTINEL", "REASONSENTINEL later")
            .replace("INSTEADSENTINEL", "INSTEADSENTINEL later"),
    );
    run_git(root, &["commit", "-qam", "the denial's texts changed"]);
    put(root, "against.json", "{}");
    put(root, "vendor-keys.txt", "# 2.0.0\nmodel\n");
    // `rules` and `tools uncovered` read the corpus of the rules.
    std::fs::create_dir_all(root.join(".shared/rules")).unwrap();
    let mut all: Vec<Vec<String>> = [["rules", "render"], ["rules", "load"], ["tools", "rows"], [
        "tools",
        "uncovered",
    ]]
    .iter()
    .map(|run| run.iter().map(ToString::to_string).collect())
    .collect();
    for family in ["seat", "surface"] {
        let verbs = verbs_of(root, family);
        assert!(
            verbs.iter().any(|v| v == "given" || v == "show"),
            "{verbs:?}"
        );
        for verb in &verbs {
            for args in runs(family, verb) {
                let mut run = vec![family.to_string(), verb.clone()];
                // The file `--against` names lies under the root; `unlisted` reads its own there.
                run.extend(args.iter().map(|a| {
                    if *a == "against.json" {
                        root.join(a).display().to_string()
                    } else {
                        a.to_string()
                    }
                }));
                all.push(run.clone());
                if family == "surface" || verb == "given" {
                    run.extend(["--format".to_string(), "json".to_string()]);
                    all.push(run);
                }
            }
        }
    }
    for run in &all {
        let args: Vec<&str> = run.iter().map(String::as_str).collect();
        let stdin = (args[1] == "put").then_some("4321");
        let out = homma(root, &args, stdin);
        // A line that is refused, or that names a group bare, ends with exit 2 and a `homma:` line or
        // a usage screen on standard error, which holds no sentinel, and never reaches the verb. A
        // verb's own exit 2 says `error:`.
        let err = stderr(&out);
        assert!(
            !(out.status.code() == Some(2)
                && (err.starts_with("homma: ") || err.starts_with("usage: "))),
            "{run:?} was refused at argument parsing and never reached its verb: {}",
            text(&out)
        );
        for sentinel in ["REASONSENTINEL", "INSTEADSENTINEL"] {
            assert!(!text(&out).contains(sentinel), "{run:?}: {}", text(&out));
        }
    }
}
