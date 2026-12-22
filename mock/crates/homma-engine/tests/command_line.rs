//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The command line through the built binary: what a line reads as, how it is refused, the usage
//! screen and what is handed on.

use assert_cmd::Command;

fn bin() -> Command {
    let mut c = Command::cargo_bin("homma-engine").expect("binary built");
    c.env_remove("RUST_LOG");
    c.env_remove("COLUMNS");
    c
}

/// What a line ended with: its status, its output and what it said on standard error.
struct Ran {
    code: i32,
    out:  String,
    err:  String,
}

fn line(args: &[&str]) -> Ran {
    let out = bin().args(args).output().expect("the binary runs");
    Ran {
        code: out.status.code().expect("a status"),
        out:  String::from_utf8(out.stdout).expect("text"),
        err:  String::from_utf8(out.stderr).expect("text"),
    }
}

/// A line under a workspace that is not there, so what gets past the reader stops at the manifest.
fn nowhere(args: &[&str]) -> Ran {
    let mut all = vec!["--dir", "/no/such/workspace"];
    all.extend_from_slice(args);
    line(&all)
}

/// `args` is read and run, and stops where the manifest is loaded.
fn reads(args: &[&str]) {
    let ran = nowhere(args);
    assert!(
        ran.err.contains("loading config from"),
        "{args:?} did not get as far as the manifest: {}",
        ran.err
    );
}

/// `args` is refused with exactly the line `expected`, and exit 2.
fn refused(args: &[&str], expected: &str) {
    let ran = line(args);
    assert_eq!(ran.err, format!("{expected}\n"), "{args:?}");
    assert_eq!(ran.code, 2, "{args:?}");
    assert_eq!(ran.out, "", "{args:?}");
}

/// `args` is refused with a line opening `opens`, and exit 2.
fn refused_opening(args: &[&str], opens: &str) {
    let ran = line(args);
    assert!(ran.err.starts_with(opens), "{args:?}: {}", ran.err);
    assert_eq!(ran.err.lines().count(), 1, "{args:?}: {}", ran.err);
    assert_eq!(ran.code, 2, "{args:?}");
}

#[test]
fn the_config_flag_is_read_in_both_spellings_glued_with_an_equals_sign_and_apart() {
    let path = "/no/such/manifest.toml";
    for flag in [
        vec!["--config".to_string(), path.to_string()],
        vec![format!("--config={path}")],
        vec!["-c".to_string(), path.to_string()],
        vec![format!("-c={path}")],
        vec![format!("-c{path}")],
    ] {
        let mut args: Vec<&str> = flag.iter().map(String::as_str).collect();
        args.push("verify");
        let ran = line(&args);
        assert!(
            ran.err.contains(&format!("loading config from {path}")),
            "{args:?}: {}",
            ran.err
        );
        assert_eq!(ran.code, 2, "{args:?}");
    }
}

#[test]
fn the_roots_flags_are_read_before_and_after_a_verb() {
    for args in [
        &["--dir", "/no/such/w", "verify"][..],
        &["--dir=/no/such/w", "verify"],
        &["verify", "--dir", "/no/such/w"],
        &["verify", "--dir=/no/such/w"],
    ] {
        let ran = line(args);
        assert!(
            ran.err
                .contains("loading config from /no/such/w/homma.toml"),
            "{args:?}: {}",
            ran.err
        );
    }
    for args in [&["--output", "json", "-vv", "--verbose", "tools"][..], &[
        "tools",
        "--output=json",
        "-v",
    ]] {
        let mut all = vec!["--dir", "/no/such/w"];
        all.extend_from_slice(args);
        let ran = line(&all);
        #[cfg(unix)]
        assert!(
            ran.out.trim_start().starts_with('{'),
            "{args:?}: {}",
            ran.out
        );
        #[cfg(not(unix))]
        assert!(ran.err.contains("unix only"), "{args:?}: {}", ran.err);
    }
}

#[test]
fn a_groups_flag_read_below_is_read_before_and_after_its_verb() {
    let ws = tempfile::tempdir().unwrap();
    std::fs::write(ws.path().join("homma.toml"), "[workspace]\nname = \"w\"\n").unwrap();
    let dir = ws.path().to_str().unwrap();
    let before = line(&["--dir", dir, "surface", "--format", "json", "guarded"]);
    let after = line(&["--dir", dir, "surface", "guarded", "--format=json"]);
    assert_eq!(before.code, 0, "{}", before.err);
    assert!(before.out.starts_with('['), "{}", before.out);
    assert_eq!(before.out, after.out);
    // THE CONTROL: without the flag the lines are text.
    assert!(
        !line(&["--dir", dir, "surface", "guarded"])
            .out
            .starts_with('[')
    );

    reads(&["release", "auth", "--no-browser", "status"]);
    reads(&["release", "auth", "status", "--no-browser"]);
    reads(&["release", "versions", "--manifest", "m", "plan"]);
    reads(&["release", "versions", "plan", "--manifest", "m"]);
}

#[test]
fn a_groups_flag_alone_is_refused_before_a_verb_and_unknown_after_one() {
    for (args, flag) in [
        (&["start", "--role", "x", "plan"][..], "role"),
        (&["release", "versions", "--all", "plan"], "all"),
        (&["release", "estate", "--json", "x", "jumps"], "json"),
        (&["--version", "status"], "version"),
    ] {
        refused(
            args,
            &format!("homma: `--{flag}` is not read once a command is named"),
        );
    }
    refused_opening(&["start", "plan", "--role", "x"], "homma: no flag `--role`");
    refused_opening(
        &["release", "versions", "plan", "--all"],
        "homma: no flag `--all`",
    );
    refused_opening(
        &["release", "estate", "jumps", "--json", "x"],
        "homma: no flag `--json`",
    );
    // The same spelling, declared by the verb, is the verb's.
    reads(&["start", "prompt", "--role", "x", "--text"]);
    reads(&["release", "run", "r", "--version", "1.0.0"]);
}

#[cfg(unix)]
mod tools {
    use super::*;

    /// A workspace with a promoted tool `echo`, a tool `rules` sharing a group's name, both printing
    /// each word they are given on a line, and a tool whose descriptor cannot be read.
    pub fn workspace() -> tempfile::TempDir {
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
}

#[test]
fn each_refusal_is_one_line_and_exit_2() {
    refused(
        &["status", "--ful"],
        "homma: no flag `--ful`; did you mean `--full`?",
    );
    refused(
        &["tools", "lis"],
        "homma: no command `lis`; did you mean `list`?",
    );
    refused(&["status", "--dir"], "homma: `--dir` wants a value");
    refused(
        &["--config", "a", "status", "--config", "b"],
        "homma: `--config` was given twice",
    );
    refused(
        &["--dir", "a", "--dir=b", "--help"],
        "homma: `--dir` was given twice",
    );
    refused(&["capture"], "homma: `--title` is missing");
    refused(&["migrate", "--to", "x"], "homma: <repo> is missing");
    refused(&["status", "x"], "homma: `x` is one word too many");
    refused(&["status", "--full=yes"], "homma: `--full` takes no value");
    refused_opening(
        &["--output", "yaml", "status"],
        "homma: `yaml` is no <format> for `--output`: ",
    );
    refused_opening(
        &["what", "x", "--limit", "0"],
        "homma: `0` is no <count> for `--limit`: ",
    );
    refused_opening(
        &["release", "plan", "--level", "huge"],
        "homma: `huge` is no <level> for `--level`: ",
    );
}

#[test]
fn a_name_that_is_no_built_in_and_no_tool_keeps_the_tools_refusal() {
    let ran = nowhere(&["statsu"]);
    assert!(
        ran.err
            .starts_with("error: there is no command or tool named `statsu`;"),
        "{}",
        ran.err
    );
    #[cfg(unix)]
    assert!(ran.err.contains("`homma status`"), "{}", ran.err);
    assert_eq!(ran.code, 2);
}

#[test]
fn each_rule_between_flags_is_refused_with_its_line() {
    let whole = |a: &str, b: &str, c: &str| {
        format!("homma: `--{a}`, `--{b}` and `--{c}` are given together or not at all")
    };
    let both = |a: &str, b: &str| format!("homma: {a} and {b} cannot both be given");
    let only = |a: &str, b: &str| format!("homma: {a} is read only with {b}");
    for (args, expected) in [
        (
            &["release", "plan", "--level", "patch", "--version", "1.0.0"][..],
            both("`--level`", "`--version`"),
        ),
        (
            &["release", "gate", "--hook", "--sha", "x"],
            both("`--hook`", "`--sha`"),
        ),
        (
            &["release", "gate", "--hook", "--post", "x"],
            both("`--hook`", "`--post`"),
        ),
        (
            &["release", "gate", "--post", "a", "--sha", "b"],
            both("`--post`", "`--sha`"),
        ),
        (
            &["release", "gate", "--await"],
            only("`--await`", "`--post`"),
        ),
        (
            &["rules", "load", "--all", "--role", "x"],
            both("`--all`", "`--role`"),
        ),
        (
            &["rules", "load", "--all", "--place", "cloud"],
            both("`--all`", "`--place`"),
        ),
        (
            &["rules", "render", "--principles", "p"],
            whole("principles", "principle-prefix", "principle-title"),
        ),
        (
            &["tools", "uncovered", "--principle-title", "t"],
            whole("principles", "principle-prefix", "principle-title"),
        ),
        (
            &["skills", "render", "--mode-prefix", "m"],
            whole("modes", "mode-prefix", "mode-body-max"),
        ),
        (
            &["agents", "render", "someone"],
            only("`<seat>`", "`--against`"),
        ),
        (
            &["seat", "given", "--list", "l"],
            only("`--list`", "`--against`"),
        ),
        (
            &["what"],
            "homma: one of `<word>` and `--brief` must be given".to_string(),
        ),
        (
            &["what", "x", "--brief", "f"],
            both("`<word>`", "`--brief`"),
        ),
    ] {
        refused(args, &expected);
    }
    // THE CONTROL: a set given whole is read.
    reads(&[
        "rules",
        "render",
        "--principles",
        "p",
        "--principle-prefix",
        "a",
        "--principle-title",
        "b",
    ]);
}

#[test]
fn a_list_over_its_bound_is_refused_naming_it() {
    let many = |head: &[&'static str], word: &[&'static str], times: usize| {
        let mut args = head.to_vec();
        for _ in 0 .. times {
            args.extend_from_slice(word);
        }
        args
    };
    refused(
        &many(&["seat", "check"], &["a"], 33),
        "homma: <name> holds at most 32",
    );
    refused(
        &many(&["what", "x"], &["--kind", "tool"], 17),
        "homma: `--kind` holds at most 16",
    );
    refused(
        &many(&["ask"], &["w"], 65),
        "homma: <question> holds at most 64",
    );
    refused(
        &many(&["what"], &["w"], 65),
        "homma: <word> holds at most 64",
    );
    // THE CONTROL: at the bound the line is read.
    reads(&many(&["seat", "check"], &["a"], 32));
    reads(&many(&["ask"], &["w"], 64));
}

#[cfg(unix)]
#[test]
fn an_argument_that_is_not_text_is_refused_with_its_position() {
    use std::os::unix::ffi::OsStrExt;
    let out = bin()
        .arg("status")
        .arg(std::ffi::OsStr::from_bytes(b"a\xffb"))
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        "homma: argument 2 is not text\n"
    );
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn help_is_printed_at_every_depth_with_exit_0_and_without_the_unlisted_commands() {
    for (args, opens) in [
        (&["--help"][..], "usage: homma <command>"),
        (&["-h"], "usage: homma <command>"),
        (&["release", "--help"], "usage: homma release <command>"),
        (
            &["release", "versions", "plan", "-h"],
            "usage: homma release versions plan",
        ),
        (&["help", "release"], "usage: homma release <command>"),
    ] {
        let ran = nowhere(args);
        assert_eq!(ran.code, 0, "{args:?}: {}", ran.err);
        assert!(ran.out.starts_with(opens), "{args:?}: {}", ran.out);
        assert_eq!(ran.err, "", "{args:?}");
    }
    let text = nowhere(&["start", "--help"]).out;
    let row = |name: &str| text.lines().any(|l| l.starts_with(&format!("  {name} ")));
    assert!(row("plan") && row("wait") && row("prompt"), "{text}");
    assert!(!row("run") && !row("removal") && !row("found"), "{text}");
}

#[test]
fn a_bare_group_prints_its_screen_and_ends_with_2() {
    for (args, opens) in [
        (&["rules"][..], "usage: homma rules <command>"),
        (&["release"], "usage: homma release <command>"),
        (
            &["surface", "--format", "json"],
            "usage: homma surface <command>",
        ),
        (&["repo", "config"], "usage: homma repo config <command>"),
        (
            &["identity", "lease"],
            "usage: homma identity lease <command>",
        ),
        (&[], "usage: homma <command>"),
    ] {
        let ran = nowhere(args);
        assert_eq!(ran.code, 2, "{args:?}: {}", ran.err);
        assert_eq!(ran.out, "", "{args:?}");
        assert!(ran.err.starts_with(opens), "{args:?}: {}", ran.err);
    }
}

#[test]
fn the_version_alone_prints_it() {
    for flag in ["--version", "-V"] {
        let ran = line(&[flag]);
        assert_eq!(ran.code, 0, "{}", ran.err);
        assert!(ran.out.starts_with("homma "), "{}", ran.out);
        assert_eq!(ran.out.lines().count(), 1, "{}", ran.out);
    }
}

/// Whether the manifest table `table` names `clap`, by its key or the package it renames.
fn names_clap(table: Option<&toml::Value>) -> bool {
    table.and_then(toml::Value::as_table).is_some_and(|deps| {
        deps.iter().any(|(name, row)| {
            name == "clap" || row.get("package").and_then(toml::Value::as_str) == Some("clap")
        })
    })
}

#[test]
fn no_crate_of_the_workspace_depends_on_clap() {
    let mut manifests = vec![
        std::path::PathBuf::from("../../Cargo.toml"),
        std::path::PathBuf::from("../../../Cargo.toml"),
        std::path::PathBuf::from("../../../launcher/Cargo.toml"),
    ];
    for member in std::fs::read_dir("..").unwrap() {
        let manifest = member.unwrap().path().join("Cargo.toml");
        if manifest.is_file() {
            manifests.push(manifest);
        }
    }
    assert!(manifests.len() > 4, "{manifests:?}");
    for path in manifests {
        let manifest: toml::Value =
            toml::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let mut tables = vec![&manifest];
        tables.extend(manifest.get("workspace"));
        if let Some(targets) = manifest.get("target").and_then(toml::Value::as_table) {
            tables.extend(targets.values());
        }
        for table in tables {
            for kind in ["dependencies", "dev-dependencies", "build-dependencies"] {
                assert!(
                    !names_clap(table.get(kind)),
                    "{} depends on clap",
                    path.display()
                );
            }
        }
    }
}
