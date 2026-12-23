//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the design states of a line and the cases beside this module do not hold: a flag given on both
//! sides of a verb, each value type's refusal, the groups that run bare, and what is on a screen.

use super::*;

#[test]
fn a_flag_read_below_and_given_on_both_sides_of_a_verb_is_given_twice() {
    for (args, flag) in [
        (&["--dir", "a", "status", "--dir", "b"][..], "--dir"),
        (&["--config", "a", "verify", "-c", "b"], "-c"),
        (&["--output", "json", "tools", "--output=human"], "--output"),
        (
            &["surface", "--format", "json", "guarded", "--format", "text"],
            "--format",
        ),
    ] {
        refused(args, &format!("homma: `{flag}` was given twice"));
    }
    // THE CONTROL: a flag that counts is counted on both sides.
    reads(&["-v", "verify", "-v"]);
}

#[test]
fn a_value_its_type_refuses_is_refused_in_the_types_words() {
    let role = "it is `king`, `hand`, `expert`, `general` or `journeyman`";
    let kind = "it is `tool`, `script`, `verb`, `mock`, `skill` or `rule`";
    for (args, expected) in [
        (
            &["surface", "guarded", "--format", "yaml"][..],
            "homma: `yaml` is no <format> for `--format`: it is `text` or `json`".to_string(),
        ),
        (
            &["org", "add", "x", "--role", "KING"],
            format!("homma: `KING` is no <role> for `--role`: {role}"),
        ),
        (
            &["what", "x", "--kind", "tools"],
            format!("homma: `tools` is no <kind> for `--kind`: {kind}"),
        ),
        (
            &["--config", "", "status"],
            "homma: `` is no <path> for `--config`: a path is never empty".to_string(),
        ),
    ] {
        refused(args, &expected);
    }
    for (args, opens) in [
        (
            &["rules", "render", "--role", "No Role"][..],
            "homma: `No Role` is no <role> for `--role`: ",
        ),
        (
            &["rules", "render", "--place", "moon"],
            "homma: `moon` is no <place> for `--place`: ",
        ),
        (
            &["capture", "--title", "x", "--since", "yesterday"],
            "homma: `yesterday` is no <instant> for `--since`: ",
        ),
        (
            &["release", "plan", "--version", "next"],
            "homma: `next` is no <version> for `--version`: ",
        ),
        (
            &["identity", "lease", "renew", "h", "--session", "s", "--minutes", "soon"],
            "homma: `soon` is no <n> for `--minutes`: ",
        ),
        (
            &["start", "run", "--queue", "one"],
            "homma: `one` is no <fd> for `--queue`: ",
        ),
        (
            &["milestone", "show", "r", "one"],
            "homma: `one` is no <n>: ",
        ),
    ] {
        refused_opening(args, opens);
    }
}

#[cfg(feature = "search")]
#[test]
fn a_flag_with_a_value_written_onto_it_never_takes_the_next_argument() {
    let ws = tempfile::tempdir().unwrap();
    std::fs::write(ws.path().join("homma.toml"), "[workspace]\nname = \"w\"\n").unwrap();
    let dir = ws.path().to_str().unwrap();
    let refusal = "`spoken` is `true` or `false`, and `maybe` is neither";
    let onto = line(&["--dir", dir, "search", "--spoken=maybe", "word"]);
    assert!(onto.err.contains(refusal), "{}", onto.err);
    let next = line(&["--dir", dir, "search", "--spoken", "maybe", "word"]);
    assert!(!next.err.contains(refusal), "{}", next.err);
}

#[test]
fn a_repository_named_before_a_verb_of_versions_leaves_no_verb() {
    refused(
        &["release", "versions", "r", "plan"],
        "homma: `plan` is one word too many",
    );
    // THE CONTROL: either alone is read.
    reads(&["release", "versions", "r"]);
    reads(&["release", "versions", "plan", "r"]);
}

#[test]
fn a_group_that_runs_bare_runs() {
    for args in [&["start"][..], &["release", "auth"], &["release", "versions"], &[
        "release", "estate",
    ]] {
        reads(args);
    }
    #[cfg(unix)]
    {
        let tools = nowhere(&["tools"]);
        assert_eq!(tools.code, 0, "{}", tools.err);
        assert!(tools.out.starts_with("no tools"), "{}", tools.out);
    }
}

#[test]
fn the_commands_the_engine_runs_as_its_children_are_read_and_refused_like_any_other() {
    reads(&["start", "run", "--queue", "3"]);
    reads(&["start", "removal", "x"]);
    reads(&["start", "found"]);
    refused(&["start", "removal"], "homma: <id> is missing");
    refused(&["start", "found", "x"], "homma: `x` is one word too many");
}

#[test]
fn what_stops_a_line_first_is_what_is_reported() {
    for args in [&["--help", "--nope"][..], &["status", "--help", "--nope"]] {
        let ran = nowhere(args);
        assert_eq!(ran.code, 0, "{args:?}: {}", ran.err);
        assert!(ran.out.starts_with("usage: homma"), "{args:?}: {}", ran.out);
    }
    refused(&["status", "--nope", "--help"], "homma: no flag `--nope`");
}

#[test]
fn both_spellings_of_help_print_one_screen() {
    for words in [&[][..], &["release"], &["release", "run"], &["start", "prompt"]] {
        let mut long = words.to_vec();
        long.push("--help");
        let mut short = words.to_vec();
        short.push("-h");
        let (long, short) = (nowhere(&long), nowhere(&short));
        assert_eq!(long.code, 0, "{words:?}: {}", long.err);
        assert_eq!(long.out, short.out, "{words:?}");
    }
}

#[test]
fn a_screen_shows_the_flag_that_must_be_given_and_the_flags_from_above() {
    let capture = nowhere(&["capture", "--help"]).out;
    assert!(
        capture.starts_with("usage: homma capture --title <text> [flags]\n"),
        "{capture}"
    );
    let guarded = nowhere(&["surface", "guarded", "--help"]).out;
    let (_, above) = guarded
        .split_once("\nflags from above:\n")
        .unwrap_or_else(|| panic!("{guarded}"));
    for flag in ["--format", "--config", "--dir", "--output", "--verbose"] {
        assert!(above.contains(flag), "no {flag}: {guarded}");
    }
    // A flag of a group alone is not read here, so it is not on this screen.
    let plan = nowhere(&["release", "versions", "plan", "--help"]).out;
    assert!(
        !plan.contains("--all") && !plan.contains("--version"),
        "{plan}"
    );
}

#[test]
fn a_flag_a_verb_spells_as_its_group_does_is_on_the_screens_of_the_verbs_that_read_it() {
    let verbs: [(&str, &str, &[&str], &[&str]); 2] = [
        ("versions", "--manifest", &["plan", "tag"], &["retag"]),
        ("auth", "--no-browser", &["fix"], &[
            "status", "forget", "expiry", "token", "npmrc", "env", "diagnose",
        ]),
    ];
    for (group, flag, reads, ignores) in verbs {
        for verb in reads {
            let screen = nowhere(&["release", group, verb, "--help"]).out;
            let (own, above) = screen
                .split_once("\nflags from above:\n")
                .unwrap_or_else(|| panic!("{screen}"));
            assert!(own.contains(flag) && !above.contains(flag), "{screen}");
        }
        for verb in ignores {
            let screen = nowhere(&["release", group, verb, "--help"]).out;
            assert!(screen.starts_with("usage: "), "{group} {verb}: {screen}");
            assert!(!screen.contains(flag), "{group} {verb}: {screen}");
        }
    }
}

#[test]
fn nothing_on_a_screen_is_cut_where_there_is_no_terminal() {
    for (args, summary) in [
        (
            &["--help"][..],
            "changelog, forge release and registry publish that carry the working trunk onto the \
             release line\n",
        ),
        (
            &["release", "--help"],
            "then the bump, the merge and tag, the forge release, the publishes and the badges\n",
        ),
        (
            &["capture", "--help"],
            "A path or repository the capture bears on, beyond those its words mention\n",
        ),
    ] {
        let text = nowhere(args).out;
        assert!(text.contains(summary), "{args:?} is cut: {text}");
    }
}

/// `args` under a workspace that is not there, with `COLUMNS` saying 40, its output and its standard
/// error both a pipe.
fn narrow(args: &[&str]) -> Ran {
    let out = bin()
        .env("COLUMNS", "40")
        .args(["--dir", "/no/such/workspace"])
        .args(args)
        .output()
        .expect("the binary runs");
    Ran {
        code: out.status.code().expect("a status"),
        out:  String::from_utf8(out.stdout).expect("text"),
        err:  String::from_utf8(out.stderr).expect("text"),
    }
}

#[test]
fn a_width_the_environment_says_cuts_nothing_that_goes_to_a_pipe() {
    let whole = nowhere(&["release", "--help"]);
    assert_eq!(narrow(&["release", "--help"]).out, whole.out);
    // The screen of a command named bare goes to standard error.
    let bare = nowhere(&["release"]);
    assert_eq!(narrow(&["release"]).err, bare.err);
    assert!(
        bare.err.contains("the publishes and the badges\n"),
        "{}",
        bare.err
    );
}

#[test]
fn a_closed_set_of_values_is_named_on_the_screen() {
    for (args, flag, values) in [
        (
            &["status", "--help"][..],
            "--output",
            &["human", "json"][..],
        ),
        (&["surface", "--help"], "--format", &["text", "json"]),
        (&["seat", "given", "--help"], "--format", &["text", "json"]),
        (&["seat", "offered", "--help"], "--format", &[
            "text", "json",
        ]),
        (&["tools", "rows", "--help"], "--format", &["text", "json"]),
        (&["what", "--help"], "--kind", &[
            "tool", "script", "verb", "mock", "skill", "rule",
        ]),
        (&["org", "add", "--help"], "--role", &[
            "king",
            "hand",
            "expert",
            "general",
            "journeyman",
        ]),
        (&["rules", "load", "--help"], "--place", &["cloud", "local"]),
        (&["release", "plan", "--help"], "--level", &[
            "patch", "minor", "major",
        ]),
        (&["status", "--help"], "--verbose", &[
            "info", "debug", "trace",
        ]),
    ] {
        let text = nowhere(args).out;
        let row = text
            .lines()
            .find(|l| l.contains(flag) && !l.starts_with("usage: "))
            .unwrap_or_else(|| panic!("{args:?} has no {flag}: {text}"));
        for value in values {
            assert!(row.contains(value), "{args:?} names no `{value}`: {row}");
        }
    }
}

#[test]
fn help_of_words_past_a_command_is_refused_and_runs_nothing() {
    for (args, word) in [
        (&["help", "hook", "run", "pre-commit"][..], "pre-commit"),
        (&["help", "identity", "launch", "someone"], "someone"),
        (&["help", "tools", "run", "echo"], "echo"),
        (&["help", "status", "--full"], "--full"),
        // A flag among the words names no command, and is not read as one of the line.
        (&["help", "hook", "-v", "run", "pre-commit"], "-v"),
        (&["help", "identity", "-v", "launch", "someone"], "-v"),
        (&["help", "--", "-v", "status"], "-v"),
        (&["help", "release", "--dir=x", "gate"], "--dir=x"),
    ] {
        refused(args, &format!("homma: `{word}` is one word too many"));
    }
    // The line is the reader's own for a word it has no place for.
    assert_eq!(
        line(&["help", "status", "x"]).err,
        line(&["status", "x"]).err
    );
    // THE CONTROL: the command itself has its screen.
    for args in [&["help", "hook", "run"][..], &["help", "identity", "launch"]] {
        let ran = nowhere(args);
        assert_eq!(ran.code, 0, "{args:?}: {}", ran.err);
        assert!(
            ran.out.starts_with("usage: homma "),
            "{args:?}: {}",
            ran.out
        );
    }
}

#[test]
fn what_an_operand_left_out_means_is_said_on_the_screen() {
    let here = "the working directory's when omitted";
    for (args, row, says) in [
        (
            &["release", "run", "--help"][..],
            "[<repo>]",
            "every repository with something unreleased when omitted",
        ),
        (
            &["release", "versions", "retag", "--help"],
            "[<repo>]",
            "every repository when omitted",
        ),
        (&["release", "check", "--help"], "[<repo>]", here),
        (&["release", "gate", "--help"], "[<repo>]", here),
        (&["release", "plan", "--help"], "[<repo>]", here),
        (&["release", "versions", "--help"], "[<repo>]", here),
        (&["release", "versions", "plan", "--help"], "[<repo>]", here),
        (&["release", "versions", "tag", "--help"], "[<repo>]", here),
        (
            &["surface", "changes", "--help"],
            "[<range>]",
            "none means the head and the commit being made",
        ),
        (
            &["start", "plan", "--help"],
            "[<name>]",
            "none means the bound seat",
        ),
        (&["what", "--help"], "--brief", "`-` for stdin"),
    ] {
        let text = nowhere(args).out;
        let shown = text
            .lines()
            .find(|l| {
                l.contains(row) && !l.starts_with("usage: ") && !l.starts_with("       homma")
            })
            .unwrap_or_else(|| panic!("{args:?} has no {row}: {text}"));
        assert!(shown.contains(says), "{args:?}: {shown}");
    }
}

// Mutation: a summary that says how the steps ended is printed and not that the exit says it leaves a
// caller of the screen with none of the four.
#[test]
fn the_screen_of_start_wait_names_its_four_codes() {
    let text = nowhere(&["start", "wait", "--help"]).out;
    let summary = text.lines().nth(2).unwrap_or_default();
    for code in [
        "0 where every step passed",
        "1 where one failed",
        "2 where the start stopped, was refused or never ran",
        "3 where they wait on a prompt",
    ] {
        assert!(summary.contains(code), "no `{code}`: {text}");
    }
}
