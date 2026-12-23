//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `[start]`: the keys that say how the host names its shell tool and hands a call to a hook.

use homma_api::{StartConfig, Wrapper};

fn table(text: &str) -> Result<StartConfig, toml::de::Error> {
    toml::from_str(text)
}

fn words(items: &[&str]) -> Option<Vec<String>> {
    Some(items.iter().map(|s| (*s).to_string()).collect())
}

// Mutation: reading `shell_tool` from the key of `call_tool_field`, or a key left unread, fails
// the assertion of the key it names.
#[test]
fn the_host_keys_of_the_shell_and_the_call_read_back_as_written() {
    let t = table(
        r#"
call_tool_field = ["tool_name"]
call_command_field = ["tool_input", "command"]
shell_tool = "Bash"
"#,
    )
    .unwrap();
    assert_eq!(t.call_tool_field, words(&["tool_name"]));
    assert_eq!(t.call_command_field, words(&["tool_input", "command"]));
    assert_eq!(t.shell_tool.as_deref(), Some("Bash"));
}

// Mutation: a default given to any of the three keys fails this one.
#[test]
fn the_host_keys_have_no_default_so_a_table_without_them_holds_none() {
    let t = table("attach = \"x\"\n").unwrap();
    assert_eq!(t.call_tool_field, None);
    assert_eq!(t.call_command_field, None);
    assert_eq!(t.shell_tool, None);
}

// Mutation: a key read as it is written reads zero, which would end every read of a call before it
// began, and fails the first assertion; a default other than one second, or a key that reads the
// value written as another unit, fails the next two.
#[test]
fn a_call_of_zero_seconds_is_refused_naming_the_key_and_one_second_is_the_default() {
    let line = table("call_seconds = 0\n")
        .unwrap_err()
        .message()
        .to_string();
    assert!(line.contains("`[start] call_seconds`"), "{line}");
    assert!(!line.contains('\n'), "one line: {line:?}");
    assert_eq!(table("").unwrap().call_seconds, None);
    assert_eq!(table("").unwrap().call_seconds(), 1);
    assert_eq!(table("call_seconds = 7\n").unwrap().call_seconds(), 7);
    assert!(table("call_seconds = -1\n").is_err());
}

// Mutation: a key put back into the table, read or not, fails its case, and a refusal that does
// not name the key fails the assertion on the message. The control reads the keys that remain.
#[test]
fn a_key_of_a_shell_text_is_no_key_of_the_table_and_is_refused_naming_it() {
    for (key, text) in [
        (
            "shell_separators",
            "shell_separators = [\"&&\", \"||\", \";\", \"|\"]\n",
        ),
        (
            "shell_wrappers",
            "shell_wrappers = [{ word = \"timeout\", takes = 1 }]\n",
        ),
    ] {
        let err = table(text).unwrap_err();
        assert!(err.to_string().contains("unknown field"), "{key}: {err}");
        assert!(err.to_string().contains(key), "{key}: {err}");
    }
    assert!(table("call_tool_field = [\"tool_name\"]\nshell_tool = \"Bash\"\n").is_ok());
}

// Mutation: a field read as one text, not a list of levels, fails the first case.
#[test]
fn a_field_of_the_call_is_a_list_of_text_and_a_key_of_the_wrong_type_is_refused() {
    for text in [
        "call_tool_field = \"tool_name\"\n",
        "call_command_field = \"command\"\n",
        "shell_tool = [\"Bash\"]\n",
    ] {
        assert!(table(text).is_err(), "{text}");
    }
}

// Mutation: a wrapper built in where the key is unset, or `takes` read as another count than the one
// written or none, fails its assertion.
#[test]
fn the_wrappers_read_back_with_the_words_they_take_and_unset_there_are_none() {
    assert_eq!(table("").unwrap().wrappers(), []);
    let read =
        table("wrappers = [{ word = \"nohup\" }, { word = \"timeout\", takes = 1 }]\n").unwrap();
    let read: Vec<(&str, usize)> = read
        .wrappers()
        .iter()
        .map(|w: &Wrapper| (w.word(), w.takes()))
        .collect();
    assert_eq!(read, [("nohup", 0), ("timeout", 1)]);
}

// Mutation: an entry read without its word held to being one, or an unknown key of it passed over.
#[test]
fn a_wrapper_that_is_no_word_or_has_an_unknown_key_refuses_the_table() {
    for word in ["", " ", "a b", "a\\t"] {
        let line = table(&format!("wrappers = [{{ word = \"{word}\" }}]\n"))
            .unwrap_err()
            .to_string();
        assert!(line.contains("`[start] wrappers`"), "{word:?}: {line}");
    }
    for entry in ["{ takes = 1 }", "{ word = \"a\", takes = -1 }", "{ word = \"a\", took = 1 }"] {
        assert!(
            table(&format!("wrappers = [{entry}]\n")).is_err(),
            "{entry}"
        );
    }
}
