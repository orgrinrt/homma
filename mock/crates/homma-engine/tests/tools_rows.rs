//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma tools rows`: one line a tool row in the table, the same rows as a list of objects in
//! json, and the lines of a seat's calls left out and said so while `[start] shell_tool` is unset.

mod support;

use std::path::Path;

use support::bin;
use support::seats::{MANIFEST, content, put};

const ROWS: &str = "[[tool]]\nid = \"checks\"\ndescription = \"Checks.\"\nverb = [\"seat\", \
                    \"check\"]\nreach = \"host\"\nstands_for = [\"Grep\", \"Glob\"]\n\n[[tool]]\nid \
                    = \"lists\"\ndescription = \"Lists.\"\nverb = [\"bare\", \"list\"]\nreach = \
                    \"workspace\"\n";

/// The fixture with two tool rows, `[start] shell_tool` set to `Bash` where `key` is true.
fn fixture(key: bool) -> tempfile::TempDir {
    let d = content(None);
    put(d.path(), "registry/tool_rows.toml", ROWS);
    if key {
        put(
            d.path(),
            "homma.toml",
            &format!("{MANIFEST}\n[start]\nshell_tool = \"Bash\"\n"),
        );
    }
    d
}

fn rows(root: &Path, json: bool) -> std::process::Output {
    let mut cmd = bin();
    cmd.arg("--config").arg(root.join("homma.toml"));
    cmd.args(["tools", "rows"]);
    if json {
        cmd.args(["--format", "json"]);
    }
    cmd.output().unwrap()
}

fn list(s: &str) -> Vec<&str> {
    s.split(", ").filter(|w| !w.is_empty()).collect()
}

/// The table's lines as the six fields of each, a list field split on its `, `.
fn table(out: &std::process::Output) -> Vec<serde_json::Value> {
    String::from_utf8(out.stdout.clone())
        .unwrap()
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 6, "{l}");
            let line = if f[5].is_empty() { serde_json::Value::Null } else { list(f[5]).into() };
            serde_json::json!({
                "id": f[0], "verb": f[1], "reach": f[2], "command": f[3],
                "stands_for": list(f[4]), "line": line,
            })
        })
        .collect()
}

// Mutation that fails it: a key dropped from the json, or the line made by a second function that
// differs from the one the seat is given (the second row's two lines are read back from it).
#[test]
fn the_table_and_the_json_of_two_rows_read_back_equal() {
    let d = fixture(true);
    let (human, json) = (rows(d.path(), false), rows(d.path(), true));
    assert_eq!(human.status.code(), Some(0));
    assert_eq!(json.status.code(), Some(0));
    let json: Vec<serde_json::Value> = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(json.len(), 2, "{json:?}");
    assert_eq!(table(&human), json);
    assert_eq!(json[0]["id"], "checks");
    assert_eq!(json[0]["command"], "homma seat check");
    assert_eq!(json[0]["stands_for"], serde_json::json!(["Grep", "Glob"]));
    assert_eq!(
        json[0]["line"],
        serde_json::json!(["Bash(homma seat check *)"])
    );
}

// Mutation that fails it: a print that follows the global `--output` is json where the verb's own
// flag is not given.
#[test]
fn the_rows_are_printed_as_json_by_the_format_flag_of_the_verb_and_by_no_other_flag() {
    let d = fixture(true);
    let out = bin()
        .arg("--config")
        .arg(d.path().join("homma.toml"))
        .args(["--output", "json", "tools", "rows"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(serde_json::from_slice::<serde_json::Value>(&out.stdout).is_err());
    assert_eq!(table(&out).len(), 2);
}

#[test]
fn with_the_shell_tool_unset_the_lines_are_left_out_and_the_print_says_so() {
    let d = fixture(false);
    let out = rows(d.path(), true);
    assert_eq!(out.status.code(), Some(0));
    let json: Vec<serde_json::Value> = serde_json::from_slice(&out.stdout).unwrap();
    assert!(json.iter().all(|r| r["line"].is_null()), "{json:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("[start] shell_tool"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
