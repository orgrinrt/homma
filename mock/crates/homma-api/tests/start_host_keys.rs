//--------------------------------------------------------------------------------------------------  (x2)
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital

//! `[start]`: the keys that say how the host names its shell tool and hands a call to a hook.

use homma_api::{ShellWrapper, StartConfig};

fn table(text: &str) -> Result<StartConfig, toml::de::Error> {
    toml::from_str(text)
}

fn words(items: &[&str]) -> Option<Vec<String>> {
    Some(items.iter().map(|s| (*s).to_string()).collect())
}

// Mutation: reading `call_command_field` from the key of `call_tool_field` fails the two field
// assertions, and a key left unread fails the one it names.
#[test]
fn the_host_keys_of_the_shell_and_the_call_read_back_as_written() {
    let t = table(
        r#"
call_tool_field = ["tool_name"]
call_command_field = ["tool_input", "command"]
shell_tool = "Bash"
shell_separators = ["&&", "||", ";", "|"]
shell_wrappers = [{ word = "timeout", takes = 1 }, { word = "env", takes = 0 }]
"#,
    )
    .unwrap();
    assert_eq!(t.call_tool_field, words(&["tool_name"]));
    assert_eq!(t.call_command_field, words(&["tool_input", "command"]));
    assert_eq!(t.shell_tool.as_deref(), Some("Bash"));
    assert_eq!(t.shell_separators, words(&["&&", "||", ";", "|"]));
    assert_eq!(
        t.shell_wrappers,
        Some(vec![
            ShellWrapper {
                word:  "timeout".to_string(),
                takes: 1,
            },
            ShellWrapper {
                word:  "env".to_string(),
                takes: 0,
            },
        ])
    );
}

// Mutation: a default given to any of the five keys fails this one.
#[test]
fn the_host_keys_have_no_default_so_a_table_without_them_holds_none() {
    let t = table("attach = \"x\"\n").unwrap();
    assert_eq!(t.call_tool_field, None);
    assert_eq!(t.call_command_field, None);
    assert_eq!(t.shell_tool, None);
    assert_eq!(t.shell_separators, None);
    assert_eq!(t.shell_wrappers, None);
}

// Mutation: a count that defaults to zero when it is not written fails the first case, and a
// wrapper entry that takes a key it does not know fails the last.
#[test]
fn a_wrapper_entry_with_no_count_or_an_unknown_key_is_refused_naming_the_key() {
    let err = table("shell_wrappers = [{ word = \"timeout\" }]\n").unwrap_err();
    assert!(err.to_string().contains("takes"), "{err}");
    let err = table("shell_wrappers = [{ takes = 1 }]\n").unwrap_err();
    assert!(err.to_string().contains("word"), "{err}");
    let err = table("shell_wrappers = [{ word = \"a\", takes = 1, more = 2 }]\n").unwrap_err();
    assert!(err.to_string().contains("more"), "{err}");
    // The control: the entry written whole reads.
    assert!(table("shell_wrappers = [{ word = \"a\", takes = 1 }]\n").is_ok());
}

// Mutation: a field read as one text, not a list of levels, fails the first case.
#[test]
fn a_field_of_the_call_is_a_list_of_text_and_a_key_of_the_wrong_type_is_refused() {
    for text in [
        "call_tool_field = \"tool_name\"\n",
        "call_command_field = 1\n",
        "shell_tool = [\"Bash\"]\n",
        "shell_separators = \"&&\"\n",
        "shell_wrappers = [\"timeout\"]\n",
    ] {
        assert!(table(text).is_err(), "{text}");
    }
}
