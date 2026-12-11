//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `[start]`: the keys that say how the host names its shell tool and hands a call to a hook.

use homma_api::StartConfig;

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
shell_tool = "Bash"
"#,
    )
    .unwrap();
    assert_eq!(t.call_tool_field, words(&["tool_name"]));
    assert_eq!(t.shell_tool.as_deref(), Some("Bash"));
}

// Mutation: a default given to either key fails this one.
#[test]
fn the_host_keys_have_no_default_so_a_table_without_them_holds_none() {
    let t = table("attach = \"x\"\n").unwrap();
    assert_eq!(t.call_tool_field, None);
    assert_eq!(t.shell_tool, None);
}

// Mutation: a key put back into the table, read or not, fails its case, and a refusal that does
// not name the key fails the assertion on the message. The control reads the keys that remain.
#[test]
fn a_key_of_a_shell_text_is_no_key_of_the_table_and_is_refused_naming_it() {
    for (key, text) in [
        (
            "call_command_field",
            "call_command_field = [\"tool_input\", \"command\"]\n",
        ),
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
    for text in ["call_tool_field = \"tool_name\"\n", "shell_tool = [\"Bash\"]\n"] {
        assert!(table(text).is_err(), "{text}");
    }
}
