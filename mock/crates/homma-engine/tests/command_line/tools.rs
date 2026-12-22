//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the command line does where a workspace has tools: a word handed on, the `Tools:` section of
//! the root's screen, and `help`.

use super::*;

/// A workspace with a promoted tool `echo`, a tool `rules` sharing a group's name, both printing
/// each word they are given on a line, and a tool whose descriptor cannot be read.
fn workspace() -> tempfile::TempDir {
    let ws = tempfile::tempdir().unwrap();
    std::fs::write(ws.path().join("homma.toml"), "[workspace]\nname = \"w\"\n").unwrap();
    for name in ["echo", "rules"] {
        let tool = ws.path().join("tools").join(name);
        std::fs::create_dir_all(&tool).unwrap();
        std::fs::write(
            tool.join("tool.toml"),
            format!(
                "[tool]\nname=\"{name}\"\nsummary=\"prints what {name} is given\"\n\
                 backend=\"local\"\npromote=true\n[tool.source]\npath={{path=\"tools/{name}\"}}\n\
                 [[tool.commands]]\nname=\"{name}\"\nsummary=\"s\"\nrun=\"print\"\n"
            ),
        )
        .unwrap();
        homma_fixture::script(
            &tool.join("print"),
            "#!/bin/sh\nfor word in \"$@\"; do printf '%s\\n' \"$word\"; done\n",
            0o755,
        );
    }
    let wrecked = ws.path().join("tools/wrecked");
    std::fs::create_dir_all(&wrecked).unwrap();
    std::fs::write(wrecked.join("tool.toml"), "[tool]\nname=\"x\"\n").unwrap();
    ws
}

/// `args` under the workspace at `ws` ran a tool, which printed `words`.
fn handed(ws: &tempfile::TempDir, args: &[&str], words: &[&str]) {
    let mut all = vec!["--dir", ws.path().to_str().unwrap()];
    all.extend_from_slice(args);
    let ran = line(&all);
    assert_eq!(ran.code, 0, "{args:?}: {}", ran.err);
    assert_eq!(ran.out.lines().collect::<Vec<_>>(), words, "{args:?}");
}

#[test]
fn a_word_handed_on_takes_everything_after_it_as_written() {
    let ws = workspace();
    let after = ["--output", "json", "--dir", "x", "--help", "-v", "--", "-h"];
    let mut args = vec!["echo"];
    args.extend_from_slice(&after);
    handed(&ws, &args, &after);
    // A group hands the word on with what follows it, the word included.
    let mut args = vec!["rules", "show"];
    args.extend_from_slice(&after);
    let mut words = vec!["show"];
    words.extend_from_slice(&after);
    handed(&ws, &args, &words);
    // The flags before the word are this line's.
    handed(&ws, &["rules", "--output", "json", "show"], &["show"]);
    refused_opening(&["rules", "--nope", "show"], "homma: no flag `--nope`");
}

#[test]
fn a_tail_after_an_operand_is_taken_as_written() {
    let ws = workspace();
    handed(
        &ws,
        &["tools", "run", "echo", "--dir", "x", "--help", "--", "y"],
        &["--dir", "x", "--help", "--", "y"],
    );
    let ran = line(&[
        "--dir",
        ws.path().to_str().unwrap(),
        "hook",
        "run",
        "pre-commit",
        "--dir",
        "/no/such/w",
    ]);
    assert!(!ran.err.contains("given twice"), "{}", ran.err);
    assert!(!ran.err.contains("/no/such/w"), "{}", ran.err);
}

#[test]
fn a_flag_of_a_group_alone_before_a_tools_verb_is_refused() {
    refused(
        &["start", "--role", "x", "zzz"],
        "homma: `--role` is not read once a command is named",
    );
    refused(
        &["--version", "echo"],
        "homma: `--version` is not read once a command is named",
    );
}

/// The usage screen `args` asks for, which ends with status 0.
fn screen(args: &[&str]) -> String {
    let ran = line(args);
    assert_eq!(ran.code, 0, "{args:?}: {}", ran.err);
    ran.out
}

#[test]
fn the_roots_screen_ends_with_the_tools_of_the_workspace_the_line_names() {
    let ws = workspace();
    let dir = ws.path().to_str().unwrap();
    let by_file = format!("--config={}", ws.path().join("homma.toml").display());
    for args in [
        &["--dir", dir, "--help"][..],
        &["--dir", dir, "-h"],
        &["--dir", dir, "help"],
        &["help", "--dir", dir],
        &[&by_file, "--help"],
    ] {
        let text = screen(args);
        let tools = text
            .find("Tools:")
            .unwrap_or_else(|| panic!("{args:?}: {text}"));
        assert!(tools > text.find("commands:").unwrap(), "{text}");
        assert!(
            text[tools ..].contains("echo     prints what echo is given"),
            "{text}"
        );
        assert!(text[tools ..].contains("wrecked  BROKEN:"), "{text}");
    }
    assert!(!screen(&["--dir", dir, "status", "--help"]).contains("Tools:"));
    let empty = tempfile::tempdir().unwrap();
    let text = screen(&["--dir", empty.path().to_str().unwrap(), "--help"]);
    assert!(
        text.contains("commands:") && !text.contains("Tools:"),
        "{text}"
    );
    assert!(!screen(&["--dir", "/no/such/workspace", "--help"]).contains("Tools:"));
}

#[test]
fn help_of_words_is_the_screen_those_words_print_with_help() {
    let ws = workspace();
    let dir = ws.path().to_str().unwrap();
    for words in [
        &[][..],
        &["status"],
        &["release"],
        &["release", "versions"],
        &["repo", "config", "check"],
        &["help"],
        &["echo"],
    ] {
        let mut asked = vec!["--dir", dir, "help"];
        asked.extend_from_slice(words);
        let mut flagged = vec!["--dir", dir];
        flagged.extend_from_slice(words);
        flagged.push("--help");
        let (asked, flagged) = (screen(&asked), screen(&flagged));
        assert!(!asked.is_empty(), "{words:?}");
        assert_eq!(asked, flagged, "{words:?}");
    }
}

#[test]
fn a_bare_homma_prints_the_roots_screen_with_the_tools_and_ends_with_2() {
    let ws = workspace();
    let ran = line(&["--dir", ws.path().to_str().unwrap()]);
    assert_eq!(ran.code, 2);
    assert_eq!(ran.out, "");
    assert!(ran.err.starts_with("usage: homma <command>"), "{}", ran.err);
    assert!(ran.err.contains("Tools:"), "{}", ran.err);
}

#[test]
fn help_of_a_tool_named_past_its_command_does_not_run_it() {
    let ws = workspace();
    let dir = ws.path().to_str().unwrap();
    refused(
        &["--dir", dir, "help", "tools", "run", "echo"],
        "homma: `echo` is one word too many",
    );
    for (words, flag) in [
        (&["tools", "-v", "run", "echo"][..], "-v"),
        (&["tools", "--output", "json", "run", "echo"], "--output"),
        (&["--", "-v", "tools", "run", "echo"], "-v"),
        (&["echo", "-v"], "-v"),
    ] {
        let mut args = vec!["--dir", dir, "help"];
        args.extend_from_slice(words);
        refused(&args, &format!("homma: `{flag}` is one word too many"));
    }
    // THE CONTROL: the tool is there and runs by that name.
    handed(&ws, &["tools", "run", "echo", "x"], &["x"]);
}

#[test]
fn a_separator_and_help_after_an_operand_are_the_tails() {
    let ws = workspace();
    handed(&ws, &["tools", "run", "echo", "--", "-x"], &["--", "-x"]);
    handed(&ws, &["tools", "run", "echo", "--help"], &["--help"]);
}

#[test]
fn a_format_only_a_groups_verbs_read_is_refused_before_a_tools_word() {
    let ws = workspace();
    let dir = ws.path().to_str().unwrap();
    refused(
        &["--dir", dir, "surface", "--format", "json", "zzz"],
        "homma: `--format` is not read by a verb of a tool",
    );
}

#[test]
fn a_directory_named_after_help_is_not_read() {
    let ws = workspace();
    let dir = ws.path().to_str().unwrap();
    assert!(screen(&["--dir", dir, "--help"]).contains("prints what echo is given"));
    assert!(!screen(&["--help", "--dir", dir]).contains("prints what echo is given"));
}
