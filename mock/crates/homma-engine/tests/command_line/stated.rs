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
        (
            &["release", "auth", "--no-browser", "status", "--no-browser"],
            "--no-browser",
        ),
        (
            &["release", "versions", "--manifest", "a", "plan", "--manifest", "b"],
            "--manifest",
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
    let plan = nowhere(&["release", "versions", "plan", "--help"]).out;
    let (_, above) = plan
        .split_once("\nflags from above:\n")
        .unwrap_or_else(|| panic!("{plan}"));
    for flag in ["--manifest", "--config", "--dir", "--output", "--verbose"] {
        assert!(above.contains(flag), "no {flag}: {plan}");
    }
    // A flag of a group alone is not read here, so it is not on this screen.
    assert!(
        !plan.contains("--all") && !plan.contains("--version"),
        "{plan}"
    );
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
