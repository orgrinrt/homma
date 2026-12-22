//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The walk over the commands of a shell call, alone: the text each is matched as, with the
//! wrappers off, whether the host's documentation speaks of where it stands, and the texts that do
//! not read.

use homma_api::{StartConfig, Wrapper};
use homma_org::seats::{Commands, Unread};

/// Two wrappers, one that takes a word of its own.
fn wrappers() -> Vec<Wrapper> {
    let start: StartConfig =
        toml::from_str("wrappers = [{ word = \"nohup\" }, { word = \"timeout\", takes = 1 }]\n")
            .unwrap();
    start.wrappers().to_vec()
}

/// Each command of `text` as it is matched, and whether the documentation speaks of its place.
fn read(text: &str) -> Vec<(String, bool)> {
    Commands::read(text, &wrappers())
        .unwrap_or_else(|unread| panic!("{text}: {unread}"))
        .iter()
        .map(|c| (c.text().to_string(), c.spoken()))
        .collect()
}

/// The texts of the commands of `text`, every one of them where the documentation speaks.
fn spoken(text: &str) -> Vec<String> {
    read(text)
        .into_iter()
        .map(|(command, spoken)| {
            assert!(spoken, "`{command}` of `{text}`");
            command
        })
        .collect()
}

// Mutation that fails it: the text of the call handed on in place of the words, which keeps the
// blanks, the redirection and the assignment; or the quotes of a word taken off.
#[test]
fn a_command_is_its_words_as_written_with_one_space_between_two() {
    assert_eq!(spoken("git   restore\t."), ["git restore ."]);
    assert_eq!(spoken("git restore . > out 2>&1"), ["git restore ."]);
    assert_eq!(spoken("> out git restore ."), ["git restore ."]);
    assert_eq!(spoken("A=1 B=\"2 3\" git restore ."), ["git restore ."]);
    assert_eq!(spoken("git commit -m 'a  b'"), ["git commit -m 'a  b'"]);
    assert_eq!(spoken("git \\\n  restore ."), ["git restore ."]);
    assert_eq!(spoken("git restore . # git push"), ["git restore ."]);
}

// Mutation that fails it: a command with no word left handed on as an empty text.
#[test]
fn a_command_with_nothing_left_is_none() {
    for text in ["", "  ", "# a comment", "A=1", "> out", "nohup", "timeout 5", "timeout"] {
        assert_eq!(spoken(text), Vec::<String>::new(), "{text}");
    }
}

// Mutation that fails it: one wrapper taken off and the next left, the words a wrapper takes not
// counted, or a wrapper found by the beginning of a word or anywhere but at the front.
#[test]
fn each_wrapper_is_taken_off_the_front_with_the_words_it_takes() {
    assert_eq!(spoken("nohup git push"), ["git push"]);
    assert_eq!(spoken("timeout 5 git push"), ["git push"]);
    assert_eq!(spoken("nohup timeout 5 nohup git push"), ["git push"]);
    assert_eq!(spoken("A=1 timeout 5 git push"), ["git push"]);
    assert_eq!(spoken("nohupped git push"), ["nohupped git push"]);
    assert_eq!(spoken("echo nohup git push"), ["echo nohup git push"]);
    assert_eq!(spoken("nice git push"), ["nice git push"]);
}

// Mutation that fails it: an option counted as one of the words a wrapper takes, which hands on the
// option's value as the command.
#[test]
fn a_wrapper_given_an_option_stays_on() {
    for text in [
        "timeout -s KILL 5 git push",
        "timeout 5 --foreground git push",
        "nohup --help git push",
    ] {
        assert_eq!(spoken(text), [text]);
    }
}

// Mutation that fails it: a separator, a bracket or a substitution not looked into, or one in
// quotes the shell does not open looked into.
#[test]
fn every_command_after_a_separator_or_nested_is_given_a_command_before_the_ones_in_it() {
    for separator in ["&&", "||", ";", "|", "|&", "&", "\n"] {
        assert_eq!(
            spoken(&format!("a 1 {separator} b 2")),
            ["a 1", "b 2"],
            "{separator:?}"
        );
    }
    assert_eq!(spoken("(a; b)"), ["a", "b"]);
    assert_eq!(spoken("a $(b)"), ["a $(b)", "b"]);
    assert_eq!(spoken("a \"x $(b) y\""), ["a \"x $(b) y\"", "b"]);
    assert_eq!(spoken("a `b`"), ["a `b`", "b"]);
    assert_eq!(spoken("A=$(b)"), ["b"]);
    assert_eq!(spoken("a <(b)"), ["a <(b)", "b"]);
    assert_eq!(spoken("for i in 1 2; do a $i; done"), ["a $i"]);
    assert_eq!(spoken("a 'x; $(b)'"), ["a 'x; $(b)'"]);
    assert_eq!(spoken("a \"x; b\""), ["a \"x; b\""]);
}

// Mutation that fails it: one of the four places taken for one the documentation speaks of, or the
// place looked at one level up alone.
#[test]
fn a_command_in_a_place_the_documentation_is_silent_on_is_told_from_the_rest_at_any_depth() {
    let told = |text: &str| -> Vec<(String, bool)> { read(text) };
    let is = |command: &str, spoken: bool| (command.to_string(), spoken);
    assert_eq!(told("if a; then b; elif c; then d; else e; fi"), [
        is("a", false),
        is("b", true),
        is("c", false),
        is("d", true),
        is("e", true)
    ]);
    assert_eq!(told("while a; do b; done"), [is("a", false), is("b", true)]);
    assert_eq!(told("until a; do b; done"), [is("a", false), is("b", true)]);
    assert_eq!(told("{ a; }; b"), [is("a", false), is("b", true)]);
    assert_eq!(told("f() { a; }; b"), [is("a", false), is("b", true)]);
    assert_eq!(told("a <<E\n$(b)\nE\n"), [is("a", true), is("b", false)]);
    assert_eq!(told("a <<'E'\n$(b)\nE\n"), [is("a", true)]);
    assert_eq!(told("{ (a $(b)); }"), [is("a $(b)", false), is("b", false)]);
}

// Mutation that fails it: the commands before the place that does not read handed on.
#[test]
fn a_text_that_does_not_read_gives_no_command() {
    for text in ["a; b '", "a && ", "a; $(b", "a; if b", "a; <name>", "a )"] {
        assert_eq!(Commands::read(text, &wrappers()), Err(Unread), "{text}");
    }
}

// Mutation that fails it: the second reading left out, or given room by the commands alone, which
// refuses a call of many of either.
#[test]
fn a_call_of_more_commands_or_words_than_the_first_reading_has_room_for_is_read_whole() {
    let commands = vec!["a b"; 500].join("; ");
    assert_eq!(spoken(&commands).len(), 500);
    let words = format!("a {}", vec!["b"; 5000].join(" "));
    assert_eq!(spoken(&words), [words]);
}
