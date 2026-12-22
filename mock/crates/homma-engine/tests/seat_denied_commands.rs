//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat denied` over a call of the shell tool: a line on that tool matched against each
//! command of the call, the refusal naming the command, and what is said where the call, its field
//! or a key does not read.

mod support;

use std::path::Path;

use support::seats::{MANIFEST, VAR, content, put, run_git, seat, text};

/// Every key the verb reads for a call of the shell tool, and two wrappers.
const START: &str = "\n[start]\ncall_tool_field = [\"tool_name\"]\ncall_command_field = \
                     [\"tool_input\", \"command\"]\nshell_tool = \"Bash\"\nwrappers = [{ word = \
                     \"nohup\" }, { word = \"timeout\", takes = 1 }]\n";

/// The denials of leading words, of an option after them, and of a line of one word before a colon.
const DENIALS: &str = "[[denial]]\nid = \"no_push\"\nreason = \"A forced push loses \
                       work.\"\ninstead = \"Push by name.\"\nwords = [\"git\", \"push\"]\noptions = \
                       [\"--force\"]\n\n[[denial]]\nid = \"no_restore\"\nreason = \"A restore loses \
                       work.\"\ninstead = \"Commit first.\"\nwords = [\"git\", \
                       \"restore\"]\n\n[[denial]]\nid = \"no_rm\"\nreason = \"No.\"\ninstead = \
                       \"Ask.\"\nlines = [\"Bash(rm:*)\"]\n";

/// The one role, bound to a seat of the denials `ids`.
fn bound(denials: &str, ids: &[String], start: &str) -> tempfile::TempDir {
    let d = content(None);
    put(d.path(), "homma.toml", &format!("{MANIFEST}{start}"));
    put(
        d.path(),
        "registry/denials.toml",
        &format!(
            "{denials}\n[[seat_class]]\nid = \"closer\"\ndescription = \"Denies calls.\"\ndenies = \
             {ids:?}\n\n[[role]]\nid = \"closed\"\ndescription = \"Forms the seat.\"\nclasses = \
             [\"closer\"]\n"
        ),
    );
    run_git(d.path(), &["add", "."]);
    run_git(d.path(), &["commit", "-q", "-m", "denials"]);
    let out = seat(d.path(), Some("closed"), &["bind"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    d
}

/// The seat of [`DENIALS`], under the keys of `start`.
fn closed(start: &str) -> tempfile::TempDir {
    let ids = ["no_push", "no_restore", "no_rm"].map(str::to_string);
    bound(DENIALS, &ids, start)
}

/// `homma seat denied` over `root`, `payload` on its standard input: its exit and what it printed on
/// standard error, nothing being printed on standard output.
fn denied(root: &Path, payload: &str) -> (Option<i32>, String) {
    let out = support::bin()
        .arg("--config")
        .arg(root.join("homma.toml"))
        .args(["seat", "denied"])
        .env_remove(VAR)
        .env("CLAUDE_CONFIG_DIR", root.join("host-config"))
        .write_stdin(payload)
        .output()
        .unwrap();
    assert!(out.stdout.is_empty(), "{}", text(&out));
    (
        out.status.code(),
        String::from_utf8(out.stderr.clone()).unwrap(),
    )
}

/// The payload of a call of the shell tool with the text `command`.
fn call(command: &str) -> String {
    serde_json::json!({ "tool_name": "Bash", "tool_input": { "command": command } }).to_string()
}

const RESTORE: &str = "`no_restore` A restore loses work. Commit first.";
const PUSH: &str = "`no_push` A forced push loses work. Push by name.";

// Mutation that fails it: the call matched whole, which refuses the first case alone; a wrapper, an
// assignment or a nested command passed over; or a refusal that names the call and not the command.
#[test]
fn a_command_a_line_matches_is_refused_wherever_in_the_call_the_documentation_speaks_of() {
    let d = closed(START);
    let restore = "git restore .";
    for text in [
        "git restore .",
        "git   restore .",
        "git restore . > out",
        "A=1 git restore .",
        "nohup git restore .",
        "timeout 5 git restore .",
        "nohup timeout 5 git restore .",
        "cd x && git restore .",
        "cd x || git restore .",
        "cd x; git restore .",
        "cd x | git restore .",
        "cd x & git restore .",
        "cd x\ngit restore .",
        "(git restore .)",
        "echo x$(git restore .)",
        "echo \"x $(git restore .)\"",
        "A=$(git restore .)",
        "for f in a b; do git restore .; done",
        "if true; then git restore .; fi",
    ] {
        assert_eq!(
            denied(d.path(), &call(text)),
            (Some(2), format!("{RESTORE} `{restore}`\n")),
            "{text}"
        );
    }
    for text in ["git push --force x", "git push x --force y", "git push x --force"] {
        assert_eq!(
            denied(d.path(), &call(text)),
            (Some(2), format!("{PUSH} `{text}`\n")),
            "{text}"
        );
    }
}

// Mutation that fails it: a word in quotes read as the option, a separator in quotes splitting the
// text, or a place the documentation is silent on answered.
#[test]
fn a_call_no_line_matches_where_the_documentation_speaks_prints_nothing_and_exits_0() {
    let d = closed(START);
    for text in [
        "git status",
        "git restored .",
        "git push x \"--force\"",
        "echo 'cd x; git restore .'",
        "echo \"git restore .\"",
        "cat <<'E'\ngit restore .\n$(git restore .)\nE\n",
        "cat <<E\n$(git restore .)\nE\n",
        "if git restore .; then true; fi",
        "while git restore .; do true; done",
        "f() { git restore .; }",
        "{ git restore .; }",
        "timeout -s KILL 5 git restore .",
        "bash -c 'git restore .'",
        "rm x",
        "rm",
        "",
    ] {
        assert_eq!(
            denied(d.path(), &call(text)),
            (Some(0), String::new()),
            "{text}"
        );
    }
}

/// Exit 1 and one line carrying `word`.
fn unread(answer: &(Option<i32>, String), word: &str) {
    assert_eq!(answer.0, Some(1), "{}", answer.1);
    assert_eq!(answer.1.lines().count(), 1, "{}", answer.1);
    assert!(answer.1.contains(word), "{}", answer.1);
}

// Mutation that fails it: a text read in part, which refuses the command before the end that does
// not read; or a line that carries the text of the call.
#[test]
fn a_text_that_does_not_read_is_one_line_and_exit_1_and_is_never_read_in_part() {
    let d = closed(START);
    for text in ["git restore . '", "git restore . &&", "git restore .; (a"] {
        let answer = denied(d.path(), &call(text));
        unread(&answer, "does not read into its commands");
        assert!(!answer.1.contains("restore"), "{}", answer.1);
    }
}

// Mutation that fails it: the field asked of a call of another tool, or its absence answered with
// exit 0 for a call of the shell tool.
#[test]
fn the_command_s_field_is_needed_by_a_call_of_the_shell_tool_alone() {
    let d = closed(START);
    unread(
        &denied(d.path(), "{\"tool_name\":\"Bash\",\"tool_input\":{}}"),
        "`tool_input.command`",
    );
    assert_eq!(
        denied(d.path(), "{\"tool_name\":\"Read\",\"tool_input\":{}}"),
        (Some(0), String::new())
    );
}

// Mutation that fails it: the key read with a default, or needed by a seat that has no line on a
// command, which holds up every call of a workspace that never set it.
#[test]
fn the_command_s_key_is_needed_only_under_a_seat_with_a_line_on_a_command() {
    let start = START.replace("call_command_field = [\"tool_input\", \"command\"]\n", "");
    let d = closed(&start);
    unread(
        &denied(d.path(), &call("git status")),
        "`[start] call_command_field`",
    );
    assert_eq!(
        denied(d.path(), "{\"tool_name\":\"Read\"}"),
        (Some(0), String::new())
    );
    let without = bound(DENIALS, &["no_rm".to_string()], &start);
    assert_eq!(
        denied(without.path(), &call("rm x")),
        (Some(0), String::new())
    );
}

// Mutation that fails it: the shell tool's name unset taken for a seat that denies no command.
#[test]
fn a_denial_of_leading_words_with_the_shell_tool_unset_since_the_bind_is_one_line_and_exit_1() {
    let d = closed(START);
    put(
        d.path(),
        "homma.toml",
        &format!("{MANIFEST}{}", START.replace("shell_tool = \"Bash\"\n", "")),
    );
    unread(
        &denied(d.path(), &call("git restore .")),
        "`[start] shell_tool`",
    );
}

// Mutation that fails it: the text read before the lines with no parentheses are asked, which lets
// a call of a tool denied whole go on where its text does not read.
#[test]
fn the_shell_tool_denied_whole_refuses_a_call_whose_text_does_not_read() {
    let denials = format!(
        "{DENIALS}\n[[denial]]\nid = \"no_shell\"\nreason = \"No shell.\"\ninstead = \"Use a \
         tool.\"\ntool = \"Bash\"\n"
    );
    let ids = ["no_restore", "no_shell"].map(str::to_string);
    let d = bound(&denials, &ids, START);
    for payload in [call("a '"), call("git restore ."), "{\"tool_name\":\"Bash\"}".to_string()] {
        assert_eq!(
            denied(d.path(), &payload),
            (Some(2), "`no_shell` No shell. Use a tool.\n".to_string()),
            "{payload}"
        );
    }
}

/// Lines on the shell tool as a permission list writes them, each with a call it refuses and one near
/// it that it does not.
const FORMS: [(&str, &str, &str); 17] = [
    ("git restore *", "git restore .", "git restored ."),
    ("git restore*", "git restore", "git restor ."),
    ("git restore:*", "git restore .", "git restores"),
    ("git clean", "git clean", "git clean -n"),
    (
        "git push --force*",
        "git push --force-with-lease",
        "git push -f",
    ),
    (
        "git push * --force*",
        "git push o --force",
        "git push --force",
    ),
    ("git push -f*", "git push -fu o b", "git push -u o b"),
    ("git -* push *", "git -C d push o", "git push o"),
    ("git *push* +*", "git -C d push o +b", "git push o b"),
    ("git push* :main", "git push o :main", "git push o :main2"),
    (
        "git reset --hard*",
        "git reset --hard HEAD",
        "git reset HEAD",
    ),
    ("git add .", "git add .", "git add ./x"),
    (
        "git commit* -n*",
        "git commit -m 'a b' -n",
        "git commit -m a",
    ),
    ("git tag '* -d*", "git tag 'a' -d", "git tag a -d"),
    ("git tag $* -f*", "git tag $T -f", "git tag T -f"),
    ("curl *://*", "curl -s https://x.invalid", "curl -V"),
    (": *", ": \"$(a)\"", "true"),
];

// Mutation that fails it: a form of a line the reading of a call loses, the quote of a word or the
// dollar of a variable taken off among them.
#[test]
fn every_form_of_a_line_refuses_its_call_and_passes_the_one_near_it() {
    let ids: Vec<String> = (0 .. FORMS.len()).map(|n| format!("form_{n:02}")).collect();
    let mut failed = Vec::new();
    for (id, (line, refused, near)) in ids.iter().zip(FORMS) {
        let denial = format!(
            "[[denial]]\nid = \"{id}\"\nreason = \"R.\"\ninstead = \"I.\"\nlines = [\"Bash({line})\"]\n"
        );
        let d = bound(&denial, std::slice::from_ref(id), START);
        let got = denied(d.path(), &call(&format!("cd x && {refused}")));
        if got != (Some(2), format!("`{id}` R. I. `{refused}`\n")) {
            failed.push(format!("{line} over {refused}: {got:?}"));
        }
        let got = denied(d.path(), &call(&format!("cd x && {near}")));
        if got != (Some(0), String::new()) {
            failed.push(format!("{line} over {near}: {got:?}"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
