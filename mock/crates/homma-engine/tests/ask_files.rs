//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma ask --of <path>` by the built engine: an answer over files, resting on quotes they hold.
#![cfg(unix)]

mod support;

use std::fs;
use std::process::Stdio;

use support::reading::{Said, Space};

/// A workspace with two files, whose model answers `says` whatever it is asked.
fn space(says: &str) -> Space {
    let space = Space::new();
    space.write("one.md", "alpha is first\n  beta is second\ngamma\n");
    space.write("a two.rs", "fn delta() {}\n");
    // The stand-in tells an abstract from any other call, and a question is another.
    space.answers("summary", says);
    space
}

fn ask(space: &Space, args: &[&str]) -> Said {
    space.run(
        &space.root,
        &[&["ask", "--of=one.md", "--of=a two.rs"], args].concat(),
    )
}

fn kept(space: &Space) -> usize {
    fs::read_dir(space.root.join(".git/homma/ask/answers")).map_or(0, Iterator::count)
}

/// `says` refused: one line naming `why`, nothing printed and nothing kept.
fn refused(says: &str, why: &str) {
    let space = space(says);
    let said = ask(&space, &["which"]);
    assert_eq!(
        (said.out.as_str(), said.code),
        ("", Some(1)),
        "{says}: {said:?}"
    );
    assert_eq!(said.err.lines().count(), 1, "{said:?}");
    assert!(said.err.contains(why), "{why}: {said:?}");
    assert_eq!((kept(&space), space.calls().len()), (0, 1), "{says}");
}

// Mutation that fails it: a quote taken as the model gave it, or looked for in every input.
#[test]
fn a_quote_its_input_does_not_hold_refuses_the_answer() {
    refused(
        "- 1:1: alpha is last\nAnswer: it is last [1:1].",
        "`alpha is last`",
    );
    refused(
        "- 2:1: alpha is first\nAnswer: it is first [2:1].",
        "`alpha is first`",
    );
    refused(
        "- 3:1: alpha is first\nAnswer: it is first [3:1].",
        "input 3",
    );
    refused(
        "- alpha is first\nAnswer: it is first.",
        "`- alpha is first`",
    );
    refused(
        "- 1:1: alpha is first\nAnswer: it says \"alpha is last\" [1:1].",
        "`alpha is last`",
    );
    refused(
        "- 1:1: alpha is first\nAnswer: it says \u{201c}alpha is last\u{201d} [1:1].",
        "`alpha is last`",
    );
    refused("- 1:1: alpha is first\nAnswer: it is first [1:3].", "`1:3`");
    refused("- 1:1: alpha is first", "`Answer:`");
    refused("Answer: it is first.", "no quote");
    refused("Answer: not in the filesystem but in memory.", "no quote");
    refused(
        "- 1:1: alpha is first\nAnswer: gamma is last [one.md:99].",
        "`one.md:99`",
    );
    refused(
        "- 1:1: alpha is first\nAnswer: it is so [1:1].\n- one.md:7: alpha is last",
        "`one.md:7`",
    );
    refused(
        "- 1:3: beta is second\nAnswer: beta is on line 3 [1:3].",
        "`line 3`",
    );
    refused(
        "- 1:1: alpha is first\nAnswer: it is first [1:1], and last [other.md:5].",
        "`[other.md:5]`",
    );
    refused(
        "- 1:1: alpha is first\nAnswer: it says \"alpha \"is last and wrong\" first\" [1:1].",
        "cannot be paired",
    );
    refused(
        "- 1:1: alpha is first\nAnswer: it says \"alpha is\nlast\" [1:1].",
        "`alpha is last`",
    );
}

// Mutation that fails it: the place printed as the model counted it, or by the number of its input.
#[test]
fn an_answer_names_each_input_and_the_line_that_holds_the_quote() {
    let space = space(
        "- 1:3: beta is second\n- 2:1: fn delta()\nAnswer: beta [1:3] and \"fn delta\" [2:1, 1:3].",
    );
    let said = ask(&space, &["which", "is", "second"]);
    assert_eq!(
        said.out,
        "> - one.md:2: beta is second\n> - a two.rs:1: fn delta()\n>\n> Answer: beta [one.md:2] and \"fn \
         delta\" [a two.rs:1, one.md:2].\n\n2 inputs, the answer made now\n",
        "{said:?}"
    );
    assert_eq!((said.err.as_str(), said.code), ("", Some(0)));
    let input = fs::read_to_string(space.aside("input")).unwrap();
    assert_eq!(
        input,
        "=== input 1: one.md ===\n1\talpha is first\n2\t  beta is second\n3\tgamma\n=== input 2: a \
         two.rs ===\n1\tfn delta() {}\n"
    );
}

// Mutation that fails it: a key without the question, a name or the bytes of an input.
#[test]
fn the_same_question_over_the_same_inputs_makes_no_call() {
    let space = space("- 1:1: alpha is first\nAnswer: alpha [1:1].");
    let first = ask(&space, &["which"]);
    let again = ask(&space, &["which"]);
    assert_eq!(again.out, first.out.replace("made now", "kept"));
    assert_eq!(space.calls().len(), 1);
    ask(&space, &["what"]);
    assert_eq!(space.calls().len(), 2);
    space.write("a two.rs", "fn epsilon() {}\n");
    ask(&space, &["which"]);
    assert_eq!(space.calls().len(), 3);
    fs::rename(space.root.join("one.md"), space.root.join("1.md")).unwrap();
    let renamed = space.run(&space.root, &["ask", "--of=1.md", "--of=a two.rs", "which"]);
    assert!(renamed.out.starts_with("> - 1.md:1: "), "{renamed:?}");
}

// Mutation that fails it: a kept rest named by a number a file could have, or not read at all.
#[test]
fn a_rest_the_frame_kept_is_an_input_beside_the_files() {
    let space = space("");
    let cut = space.run(&space.root, &["sample", "--lines", "200"]);
    let n = cut.err.trim().rsplit(' ').next().unwrap().to_string();
    let rest = space.run(&space.root, &["more", "--all", &n]).out;
    let first = rest.lines().next().unwrap();
    space.answers(
        "summary",
        &format!(
            "- 1:1: alpha is first\n- 2:1: fn delta()\n- 3:1: {first}\nAnswer: there [3:1, 1:1, \
             2:1]."
        ),
    );
    let said = ask(&space, &["--kept", &n, "which"]);
    assert_eq!(
        said.out,
        format!(
            "> - one.md:1: alpha is first\n> - a two.rs:1: fn delta()\n> - kept {n}:1: {first}\n>\n> Answer: \
             there [kept {n}:1, one.md:1, a two.rs:1].\n\n3 inputs, the answer made now\n"
        ),
        "{said:?}"
    );
    let none = space.run(&space.root, &["ask", "--kept", "1", "which"]);
    assert_eq!((none.out.as_str(), none.code), ("", Some(1)));
    assert!(none.err.contains("nothing is kept under 1"), "{none:?}");
}

// Mutation that fails it: an answer that found nothing taken for one that made its quotes up.
#[test]
fn an_answer_that_the_files_do_not_say_needs_no_quote() {
    let space = space("Answer: not in the files; they name letters.");
    let said = ask(&space, &["which"]);
    assert!(
        said.out
            .starts_with("> Answer: not in the files; they name letters.\n"),
        "{said:?}"
    );
    assert_eq!(said.code, Some(0));
}

// Mutation that fails it: an input that cannot be read left out of what is asked.
#[test]
fn an_input_that_cannot_be_read_is_said_and_no_call_is_made() {
    let space = space("Answer: not in the files.");
    fs::write(space.root.join("bytes"), [0xFF]).unwrap();
    fs::write(space.root.join("empty"), "\n").unwrap();
    for (path, why) in [
        ("missing", "No such file"),
        ("bytes", "not UTF-8"),
        (".git", "is no file"),
        ("empty", "empty"),
    ] {
        let said = space.run(&space.root, &["ask", "--of", path, "which"]);
        assert_eq!((said.out.as_str(), said.code), ("", Some(1)), "{said:?}");
        assert!(said.err.contains(why), "{said:?}");
    }
    assert!(space.calls().is_empty());
}

// Mutation that fails it: standard input read whatever is named, which waits on a pipe nobody closes.
#[test]
fn with_a_file_named_a_standard_input_that_never_ends_is_not_waited_on() {
    let space = space("- 1:1: alpha is first\nAnswer: alpha [1:1].");
    let mut child = std::process::Command::new(assert_cmd::cargo::cargo_bin("homma-engine"))
        .current_dir(&space.root)
        .env("HOME", space.aside(""))
        .args(["ask", "--of=one.md", "--of=a two.rs", "which"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
    let ended = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break Some(status);
        }
        if std::time::Instant::now() > until {
            break None;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    let _ = child.kill();
    let _ = child.wait();
    assert_eq!(ended.and_then(|status| status.code()), Some(0));
}

// Mutation that fails it: a place looked for in a quoted text, which is then written another way than its
// input has it, or refuses a right answer over a log.
#[test]
fn a_quoted_text_is_printed_as_its_input_has_it() {
    let space = space(
        "- 1:1: [12:30] started\n- 1:2: y = x[1:3]\nAnswer: \"[12:30] started\" at 12:30, and \"y = \
         x[1:3]\" [1:1, 1:2].",
    );
    space.write("log", "[12:30] started ok\ny = x[1:3]\n");
    let said = space.run(&space.root, &["ask", "--of=log", "when"]);
    assert!(
        said.out.contains(
            "\n> Answer: \"[12:30] started\" at 12:30, and \"y = x[1:3]\" [log:1, log:2].\n"
        ),
        "{said:?}"
    );
}

// Mutation that fails it: the document cut at the cap, or printed as text.
#[test]
fn the_document_of_an_answer_over_the_cap_is_whole() {
    let long = "alpha ".repeat(60);
    let space = space(&format!("- 1:1: alpha is first\nAnswer: {long}[1:1]."));
    let said = space.run(&space.root, &[
        "--output",
        "json",
        "ask",
        "--of=one.md",
        "which",
    ]);
    let document: serde_json::Value = serde_json::from_str(&said.out).unwrap();
    assert_eq!(
        document,
        serde_json::json!({
            "answer": format!("- one.md:1: alpha is first\n\nAnswer: {long}[one.md:1]."),
            "inputs": 1, "kept": false,
        })
    );
    assert_eq!(said.err, "");
}
