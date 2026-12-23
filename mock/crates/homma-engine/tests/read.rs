//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma read` by the built engine: a file whole, by range, or first what a long one holds.
#![cfg(unix)]

mod support;

use std::fs;

use support::reading::{Said, Space, WHOLE, an_abstract, text_of};

const ABSTRACT: &str = "A list of lines.\n- line 2: the second line\n";
/// [`ABSTRACT`] as it is printed.
const QUOTED: &str = "> A list of lines.\n> - line 2: the second line\n";
/// The summary of the stand-in as it is printed.
const QUOTED_SUMMARY: &str = "> - line 1: the first line\n> - line 2: the second line";

/// What the frame prints first of `text`, cut at the planted cap of 100 bytes.
fn head(said: &Said, text: &str) {
    assert!(!said.out.is_empty() && said.out.len() <= 100, "{said:?}");
    assert!(text.starts_with(&said.out), "{said:?}");
    assert!(said.err.contains("; the rest: homma more "), "{said:?}");
    assert_eq!(said.code, Some(0), "{said:?}");
}

// Mutation that fails it: a threshold compared with `<`, or a model asked before the size is.
#[test]
fn a_prose_file_of_the_threshold_is_whole_and_one_a_byte_longer_gives_its_abstract() {
    let space = Space::new();
    let short = text_of(WHOLE);
    space.holds("short.md", &short);
    let said = space.read(&["short.md"]);
    assert_eq!(
        (said.out, said.err.as_str(), said.code),
        (short, "", Some(0))
    );
    assert!(space.calls().is_empty());

    let long = text_of(WHOLE + 1);
    space.holds("long.md", &long);
    let said = space.read(&["long.md"]);
    assert_eq!(
        said.out,
        format!(
            "{QUOTED}the full summary: homma read --summary long.md\nthe full raw file: homma read \
             --whole long.md\n"
        )
    );
    assert_eq!(
        said.err,
        format!(
            "homma: an abstract, made now, of 5001 bytes in {} lines\n",
            long.lines().count()
        )
    );
    assert_eq!((said.code, space.calls().len()), (Some(0), 1));
}

// Mutation that fails it: a file of another ending given to the model.
#[test]
fn a_file_that_is_not_prose_is_whole_or_through_the_frame_and_no_model_is_asked() {
    let space = Space::new();
    let short = text_of(WHOLE);
    space.holds("short.log", &short);
    let said = space.read(&["short.log"]);
    assert_eq!((said.out, said.err.as_str()), (short, ""));
    let long = text_of(WHOLE + 1);
    space.holds("long.log", &long);
    let said = space.read(&["long.log"]);
    head(&said, &long);
    assert!(
        said.err.contains("homma: nothing here outlines `long.log`"),
        "{said:?}"
    );
    assert!(space.calls().is_empty());
}

// Mutation that fails it: `whole_bytes` taken as it is, which offers a raw file hardly longer than
// what was printed.
#[test]
fn a_threshold_under_a_cap_and_an_abstract_is_those() {
    let space = Space::with("\n[read]\nwhole_bytes = 10\n");
    let text = text_of(4100);
    space.holds("a.md", &text);
    assert_eq!(space.read(&["a.md"]).out, text);
    space.holds("b.md", &text_of(4101));
    assert!(space.read(&["b.md"]).out.starts_with(QUOTED));
}

// Mutation that fails it: lines counted from nothing, a last line left out, or a range cut.
#[test]
fn a_range_is_the_lines_it_names_and_asks_no_model() {
    let space = Space::new();
    let text = text_of(9000);
    space.holds("long.md", &text);
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    for (range, want) in [
        ("2-300", &lines[1 .. 300]),
        ("3", &lines[2 .. 3]),
        ("400-", &lines[399 ..]),
        ("400-99999", &lines[399 ..]),
    ] {
        let said = space.read(&["--lines", range, "long.md"]);
        assert_eq!(
            (said.out, said.err.as_str()),
            (want.concat(), ""),
            "{range}"
        );
    }
    let past = space.read(&["--lines", "99999", "long.md"]);
    assert_eq!((past.out.as_str(), past.code), ("", Some(1)));
    assert_eq!(
        past.err,
        format!(
            "homma: `long.md` has {} lines, and 99999 is past them\n",
            lines.len()
        )
    );
    let back = space.read(&["--lines", "9-3", "long.md"]);
    assert_eq!((back.out.as_str(), back.code), ("", Some(2)), "{back:?}");
    assert!(space.calls().is_empty());
}

// Mutation that fails it: the summary offered whatever the abstract says, or a path written bare.
#[test]
fn each_choice_run_as_printed_prints_what_it_names() {
    let space = Space::new();
    let text = text_of(6000);
    space.holds("a b's.md", &text);
    space.holds("-dash.md", &text);
    for path in ["a b's.md", "-dash.md"] {
        let said = space.read(&["--", path]);
        let typed: Vec<String> = said
            .out
            .lines()
            .filter_map(|line| line.split_once(": homma "))
            .map(|(_, rest)| rest.to_string())
            .collect();
        assert_eq!(typed.len(), 2, "{said:?}");
        let run = |line: &str| {
            let out = std::process::Command::new("bash")
                .args(["--noprofile", "--norc", "-c"])
                .arg(format!(
                    "{} {line}",
                    assert_cmd::cargo::cargo_bin("homma-engine").display()
                ))
                .current_dir(&space.root)
                .env("HOME", space.aside(""))
                .output()
                .unwrap();
            String::from_utf8(out.stdout).unwrap()
        };
        assert_eq!(run(&typed[0]).trim_end(), QUOTED_SUMMARY);
        assert_eq!(run(&typed[1]), text);
    }

    let whole = Space::new();
    whole.answers("abstract", &an_abstract("whole"));
    whole.holds("long.md", &text);
    let said = whole.read(&["long.md"]);
    assert_eq!(
        said.out,
        format!("{QUOTED}the full raw file: homma read --whole long.md\n")
    );
}

// Mutation that fails it: an answer taken for an abstract whatever it holds, or a read that fails for
// want of one.
#[test]
fn with_no_abstract_the_file_goes_through_the_frame_and_the_reason_is_said() {
    let long = text_of(6000);
    for (answer, why) in [
        (
            "A list.\n- line 2: the second line",
            "no last line `Holds: whole` or `Holds: part`",
        ),
        ("A list.\nHolds: part", "none starting `- `"),
        ("", "the answer was empty"),
        (
            &format!("- line 1: {}\nHolds: part", "x".repeat(4000)),
            "over the 4000 an abstract may have",
        ),
    ] {
        let space = Space::new();
        space.answers("abstract", answer);
        space.holds("long.md", &long);
        let said = space.read(&["long.md"]);
        head(&said, &long);
        assert!(said.err.contains(why), "{why}: {said:?}");
        assert!(space.entries().is_empty());
        assert_eq!(space.calls().len(), 1);
        space.read(&["long.md"]);
        assert_eq!(space.calls().len(), 2, "a failed call was kept");
    }

    let off = Space::new();
    let manifest = fs::read_to_string(off.root.join("homma.toml")).unwrap();
    off.holds(
        "homma.toml",
        &manifest.replace("enabled = true", "enabled = false"),
    );
    off.holds("long.md", &long);
    let said = off.read(&["long.md"]);
    head(&said, &long);
    assert!(said.err.contains("the summarising pass is off"), "{said:?}");
    assert!(off.calls().is_empty() && off.entries().is_empty());
}

// Mutation that fails it: a summary made of a table or of code, or of what is shorter than a call.
#[test]
fn a_summary_is_of_prose_over_the_threshold_and_never_longer_than_its_file() {
    let space = Space::new();
    let long = text_of(6000);
    space.holds("long.log", &long);
    let said = space.read(&["--summary", "long.log"]);
    assert_eq!((said.out.as_str(), said.code), ("", Some(1)));
    assert!(
        said.err.contains("no summary is made of `long.log`"),
        "{said:?}"
    );

    let short = text_of(300);
    space.holds("short.md", &short);
    assert_eq!(space.read(&["--summary", "short.md"]).out, short);
    assert!(space.calls().is_empty());

    space.holds("long.md", &long);
    assert_eq!(
        space.read(&["--summary", "long.md"]).out.trim_end(),
        QUOTED_SUMMARY
    );

    space.answers("summary", &format!("- line 1: {}", "x".repeat(7000)));
    let other = text_of(6001);
    space.holds("other.md", &other);
    let said = space.read(&["--summary", "other.md"]);
    assert_eq!(said.out, other);
    assert!(said.err.contains("no shorter than the file"), "{said:?}");
}

// Mutation that fails it: an engine that needs a manifest to print a file.
#[test]
fn a_file_is_read_outside_any_workspace_with_the_defaults() {
    let space = Space::new();
    let away = space.aside("away");
    fs::create_dir(&away).unwrap();
    let whole = text_of(24_000);
    fs::write(away.join("whole.md"), &whole).unwrap();
    assert_eq!(space.run(&away, &["read", "whole.md"]).out, whole);
    fs::write(away.join("long.md"), text_of(24_001)).unwrap();
    let said = space.run(&away, &["read", "long.md"]);
    assert_eq!(said.code, Some(0), "{said:?}");
    assert!(said.err.contains("the summarising pass is off"), "{said:?}");
    assert!(space.calls().is_empty());
}

// Mutation that fails it: a form left out of the document, or its text cut.
#[test]
fn the_document_of_each_form_is_whole() {
    let space = Space::new();
    let long = text_of(6000);
    space.holds("long.md", &long);
    space.holds("long.log", &long);
    let read = |args: &[&str]| -> serde_json::Value {
        let said = space.run(&space.root, &[&["--output", "json", "read"], args].concat());
        serde_json::from_str(&said.out).unwrap_or_else(|e| panic!("{e}: {said:?}"))
    };
    let lines = long.lines().count();
    let made = read(&["long.md"]);
    assert_eq!(
        made,
        serde_json::json!({
            "path": "long.md", "bytes": 6000, "lines": lines, "form": "abstract",
            "text": ABSTRACT, "holds_whole": false,
        })
    );
    assert_eq!(read(&["--summary", "long.md"])["form"], "summary");
    let range = read(&["--lines", "1", "long.md"]);
    assert_eq!(
        (&range["form"], &range["text"]),
        (&"range".into(), &"line 1\n".into())
    );
    let whole = read(&["--whole", "long.md"]);
    assert_eq!(
        (&whole["form"], &whole["text"]),
        (&"whole".into(), &long.as_str().into())
    );
    let code = read(&["long.log"]);
    assert_eq!(
        (&code["form"], &code["text"]),
        (&"whole".into(), &long.as_str().into())
    );
    assert!(
        code["note"]
            .as_str()
            .unwrap()
            .contains("nothing here outlines")
    );
}

// Mutation that fails it: two forms asked for at once taken as the last, or bytes that are no text
// printed with others in their place.
#[test]
fn what_cannot_be_read_is_said_and_nothing_is_printed() {
    let space = Space::new();
    space.holds("long.md", &text_of(6000));
    for two in [["--whole", "--summary"], ["--whole", "--lines=1"], ["--summary", "--lines=1"]] {
        let said = space.read(&[two[0], two[1], "long.md"]);
        assert_eq!((said.out.as_str(), said.code), ("", Some(2)), "{said:?}");
    }
    fs::create_dir(space.root.join("a-directory")).unwrap();
    fs::write(space.root.join("bytes.md"), [0xFF, 0xFE, 0x00]).unwrap();
    for (path, why) in [
        ("missing.md", "No such file"),
        ("a-directory", "is no file"),
        ("bytes.md", "is not UTF-8"),
    ] {
        let said = space.read(&[path]);
        assert_eq!((said.out.as_str(), said.code), ("", Some(1)), "{said:?}");
        assert_eq!(said.err.lines().count(), 1, "{said:?}");
        assert!(
            said.err.contains(path) && said.err.contains(why),
            "{said:?}"
        );
    }
}

// Mutation that fails it: the pass's own words on the output handed on, of a file that is cut.
#[test]
fn a_file_that_is_cut_is_never_said_to_be_whole() {
    let space = Space::new();
    space.answers("summary", "");
    let long = text_of(6000);
    space.holds("long.md", &long);
    let said = space.read(&["--summary", "long.md"]);
    head(&said, &long);
    assert!(
        said.err
            .contains("no summary of `long.md`: the call for part 1 of 1 failed"),
        "{said:?}"
    );
    assert!(!said.err.contains("whole"), "{said:?}");
}

// Mutation that fails it: the document printed and nothing said, or a pipe closed early taken for a
// fault.
#[test]
fn beside_the_document_standard_error_is_told_the_same_and_a_closed_pipe_is_no_fault() {
    let space = Space::new();
    space.holds("long.md", &text_of(6000));
    fs::write(space.root.join(".data"), "a file where the store goes").unwrap();
    let said = space.run(&space.root, &["--output", "json", "read", "long.md"]);
    assert!(
        said.err
            .contains("homma: an abstract, made now, of 6000 bytes"),
        "{said:?}"
    );
    assert!(
        said.err.contains("homma: the abstract is not kept: "),
        "{said:?}"
    );

    space.holds("big.txt", &text_of(400_000));
    let engine = assert_cmd::cargo::cargo_bin("homma-engine");
    let out = std::process::Command::new("bash")
        .args(["--noprofile", "--norc", "-c"])
        .arg(format!(
            "{} --output json read --whole big.txt | head -c1; exit ${{PIPESTATUS[0]}}",
            engine.display()
        ))
        .current_dir(&space.root)
        .env("HOME", space.aside(""))
        .output()
        .unwrap();
    assert_eq!(
        (out.status.code(), out.stdout.as_slice()),
        (Some(0), &b"{"[..]),
        "{out:?}"
    );
}
