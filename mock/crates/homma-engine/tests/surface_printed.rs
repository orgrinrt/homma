//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Nothing of a text value or of a secret is printed: a sentinel text in a row
//! and a secret's value in the environment appear in no output of any verb of
//! `homma surface` in either format, nor in a registry refusal of a written
//! value or a row file that does not parse.

mod support;

use std::path::Path;

use support::seats::{content, put, run_git, text};

const SENTINEL: &str = "SENTINEL_printed_text";
const SECRET_VALUE: &str = "SENTINEL_printed_secret";
const SECRET_NAME: &str = "HOMMA_PRINTED_TEST_SECRET";

/// A denial whose reason and allowed form are the sentinel: only `seat denied` prints either, so
/// no verb of `surface` does.
const DENIAL: &str = "[[denial]]\nid = \"no_fetch\"\nreason = \"SENTINEL_printed_text\"\ninstead = \
                      \"SENTINEL_printed_text\"\ntool = \"WebFetch\"\n";

/// Rows of every value field, a sentinel in each text, and a secret whose
/// value the environment holds.
const KEYS: &str = r#"
[[surface_key]]
id = "model"
key = ["model"]
form = "setting"
text = "SENTINEL_printed_text"
seen_read = ["user_settings"]

[[surface_key]]
id = "servers"
key = ["enabledServers"]
form = "setting"
items = ["SENTINEL_printed_text"]
item_field = "SENTINEL_printed_text"

[[surface_key]]
id = "turns"
key = ["maxTurns"]
form = "setting"
number = 7

[[surface_key]]
id = "quiet"
key = ["quiet"]
form = "setting"
flag = true

[[surface_key]]
id = "gone"
key = ["gone"]
form = "setting"
absent = true

[[surface_key]]
id = "threshold"
key = ["THRESHOLD"]
form = "variable"
produced = true

[[surface_key]]
id = "region"
key = ["HOMMA_PRINTED_REGION"]
form = "variable"
text = "SENTINEL_printed_text"
by_hand = ["env_dialog"]
miss = "report"

[[surface_key]]
id = "token"
key = ["HOMMA_PRINTED_TEST_SECRET"]
form = "variable"
secret = true
by_hand = ["env_dialog"]
miss = "stop"

[[surface_key]]
id = "theme"
key = ["theme"]
form = "account"
text = "SENTINEL_printed_text"
"#;

/// `homma surface <args>` over the content repository at `root`, the secret
/// set in its environment.
fn surface(root: &Path, args: &[&str]) -> std::process::Output {
    surface_in(root, args, None)
}

fn surface_in(root: &Path, args: &[&str], stdin: Option<&str>) -> std::process::Output {
    std::fs::create_dir_all(root.join("host-config")).unwrap();
    let mut cmd = support::bin();
    cmd.arg("--config")
        .arg(root.join("homma.toml"))
        .arg("surface")
        .args(args)
        .env(SECRET_NAME, SECRET_VALUE)
        .env("CLAUDE_CONFIG_DIR", root.join("host-config"));
    if let Some(stdin) = stdin {
        cmd.write_stdin(stdin);
    }
    cmd.output().unwrap()
}

/// Neither the sentinel nor the secret's value is in what a run printed.
fn clean(out: &std::process::Output, what: &str) {
    let said = text(out);
    assert!(
        !said.contains(SENTINEL),
        "{what} printed a text value:\n{said}"
    );
    assert!(
        !said.contains(SECRET_VALUE),
        "{what} printed a secret:\n{said}"
    );
}

/// The verbs of `homma surface`, as its help names them.
fn verbs(root: &Path) -> Vec<String> {
    let out = surface(root, &["--help"]);
    assert!(out.status.success(), "{}", text(&out));
    let help = String::from_utf8(out.stdout).unwrap();
    help.lines()
        .skip_while(|l| !l.starts_with("Commands:"))
        .skip(1)
        .take_while(|l| l.starts_with("  "))
        .filter_map(|l| l.split_whitespace().next())
        .filter(|v| *v != "help")
        .map(str::to_string)
        .collect()
}

/// Every run of `verb` this test makes: each a list of its arguments.
fn runs(verb: &str) -> Vec<Vec<&'static str>> {
    match verb {
        "guarded" | "by-hand" | "write" | "check" => vec![vec![]],
        "show" => vec![vec![], vec!["model"], vec!["token"], vec!["servers"]],
        "put" => vec![vec!["handed"]],
        "unlisted" => vec![vec!["vendor-keys.txt"]],
        "changes" => vec![vec!["HEAD~2..HEAD"], vec!["HEAD~1..HEAD"], vec![]],
        other => panic!("the test names no run of the verb `{other}`; add one"),
    }
}

#[test]
fn no_verb_prints_a_text_value_or_a_secret_in_either_format() {
    let d = content(None);
    put(d.path(), "registry/keys.toml", KEYS);
    put(
        d.path(),
        "registry/handed.toml",
        "[[surface_key]]\nid = \"handed\"\nkey = [\"handedIn\"]\nform = \"setting\"\nproduced = \
         true\nmiss = \"report\"\n",
    );
    put(d.path(), "vendor-keys.txt", "# 2.0.0\nmodel\nnewKey\n");
    put(d.path(), "registry/denials.toml", DENIAL);
    // `changes` reads committed rows: the rows added, then every text changed
    // to another sentinel.
    run_git(d.path(), &["add", "registry"]);
    run_git(d.path(), &["commit", "-qm", "the rows"]);
    put(
        d.path(),
        "registry/keys.toml",
        &KEYS.replace(SENTINEL, &format!("{SENTINEL}_later")),
    );
    put(
        d.path(),
        "registry/denials.toml",
        &DENIAL.replace(SENTINEL, &format!("{SENTINEL}_later")),
    );
    run_git(d.path(), &["commit", "-qam", "every text changed"]);
    let verbs = verbs(d.path());
    assert!(verbs.iter().any(|v| v == "show"), "{verbs:?}");
    // `put` reads its value on standard input, and it is a sentinel.
    let handed = format!("\"{SENTINEL}\"");
    for verb in &verbs {
        let stdin = (verb == "put").then_some(handed.as_str());
        for args in runs(verb) {
            let mut all = vec![verb.as_str()];
            all.extend(args.iter().copied());
            let out = surface_in(d.path(), &all, stdin);
            clean(&out, &format!("{all:?}"));
            assert!(out.status.success(), "{all:?}: {}", text(&out));
            all.extend(["--format", "json"]);
            let out = surface_in(d.path(), &all, stdin);
            clean(&out, &format!("{all:?}"));
            assert!(out.status.success(), "{all:?}: {}", text(&out));
            let json: serde_json::Value = serde_json::from_slice(&out.stdout)
                .unwrap_or_else(|e| panic!("{all:?} prints json: {e}: {}", text(&out)));
            assert!(json.is_array(), "{all:?}: {json}");
        }
    }
}

#[test]
fn show_prints_each_row_with_its_places_their_writers_and_its_miss_rule() {
    let d = content(None);
    put(d.path(), "registry/keys.toml", KEYS);
    let out = surface(d.path(), &["show", "region"]);
    assert!(out.status.success(), "{}", text(&out));
    let said = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<&str> = said.lines().collect();
    assert!(lines[0].starts_with("HOMMA_PRINTED_REGION ("), "{said}");
    assert!(lines[0].contains("variable text"), "{said}");
    assert!(
        lines
            .iter()
            .any(|l| l.contains("env_dialog") && l.contains("by hand")),
        "{said}"
    );
    assert!(
        lines
            .iter()
            .any(|l| l.contains("user_settings") && l.contains("homma")),
        "the copy into `env` is printed with its writer: {said}"
    );
    assert!(lines.iter().any(|l| l.contains("miss report")), "{said}");
    let out = surface(d.path(), &["show", "turns"]);
    let said = String::from_utf8(out.stdout).unwrap();
    assert!(
        said.lines().next().unwrap().contains("setting number 7"),
        "{said}"
    );
}

#[test]
fn by_hand_prints_every_place_a_person_writes_with_the_value_where_it_is_no_text() {
    let d = content(None);
    put(d.path(), "registry/keys.toml", KEYS);
    let out = surface(d.path(), &["by-hand"]);
    assert!(out.status.success(), "{}", text(&out));
    let said = String::from_utf8(out.stdout).unwrap();
    let mut lines: Vec<&str> = said.lines().collect();
    lines.sort_unstable();
    assert_eq!(lines, [
        "HOMMA_PRINTED_REGION env_dialog text",
        "HOMMA_PRINTED_TEST_SECRET env_dialog secret",
        "theme account text",
    ]);
}

#[test]
fn by_hand_lists_an_account_setting_that_names_nothing_in_by_hand() {
    let d = content(None);
    put(
        d.path(),
        "registry/keys.toml",
        "[[surface_key]]\nid = \"theme\"\nkey = [\"theme\"]\nform = \"account\"\nflag = true\n",
    );
    let out = surface(d.path(), &["by-hand"]);
    assert!(out.status.success(), "{}", text(&out));
    let said = String::from_utf8(out.stdout).unwrap();
    assert_eq!(said.lines().collect::<Vec<_>>(), ["theme account true"]);
}

#[test]
fn a_registry_refusal_of_a_written_value_is_printed_by_its_kind_key_field_and_place() {
    let d = content(None);
    put(
        d.path(),
        "registry/keys.toml",
        "[[surface_key]]\nid = \"turns\"\nkey = [\"maxTurns\"]\nform = \"setting\"\nnumber = \
         \"SENTINEL_printed_text\"\n",
    );
    for args in [&["show"][..], &["show", "--format", "json"][..]] {
        let out = surface(d.path(), args);
        clean(&out, "a refusal of the registry");
        assert_eq!(out.status.code(), Some(1), "{}", text(&out));
        let said = text(&out);
        assert!(said.contains("`surface_key::turns`"), "{said}");
        assert!(said.contains("`number`"), "{said}");
        assert!(said.contains("registry/keys.toml:1"), "{said}");
    }
}

#[test]
fn the_json_of_a_refused_run_holds_the_printer_s_lines_alone_and_the_refusal_goes_beside_it() {
    let d = content(None);
    put(
        d.path(),
        "registry/keys.toml",
        "[[surface_key]]\nid = \"turns\"\nkey = [\"maxTurns\"]\nform = \"setting\"\nnumber = \
         \"x\"\n",
    );
    let out = surface(d.path(), &["show", "--format", "json"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json, serde_json::json!([]), "{}", text(&out));
    let beside = String::from_utf8(out.stderr).unwrap();
    assert!(beside.contains("`surface_key::turns`"), "{beside}");
}

/// The sentinels of the three things only `changes` takes: a line of a
/// guarded list, a user hook registration and the words of the blessing.
const COMMITTED: [&str; 3] = ["SENTINEL_list_line", "SENTINEL_hook_row", "SENTINEL_blessing"];

/// None of [`COMMITTED`] is in what a run printed.
fn none_committed(out: &std::process::Output, what: &str) {
    let said = text(out);
    for sentinel in COMMITTED {
        assert!(
            !said.contains(sentinel),
            "{what} printed {sentinel}:\n{said}"
        );
    }
}

#[test]
fn no_verb_but_changes_prints_a_list_line_a_user_hook_registration_or_the_blessing() {
    let d = support::surface::blessed();
    let edit = support::surface::edit;
    edit(
        d.path(),
        "lists/base.json",
        "\"Grep\"",
        "\"SENTINEL_list_line\"",
    );
    edit(
        d.path(),
        "homma.toml",
        "run = \"scripts/watch\"",
        "run = \"scripts/SENTINEL_hook_row\"",
    );
    edit(
        d.path(),
        "homma.toml",
        support::surface::BLESSING,
        "SENTINEL_blessing",
    );
    put(d.path(), "vendor-keys.txt", "# 2.0.0\nmodel\nnewKey\n");
    run_git(d.path(), &["add", "."]);
    run_git(d.path(), &["commit", "-qm", "the sentinels"]);
    let out = support::seats::seat(d.path(), None, &["bind"]);
    none_committed(&out, "seat bind");
    assert!(out.status.success(), "{}", text(&out));
    for args in [&["check"][..], &["may-dispatch", "reading"][..]] {
        let out = support::seats::seat(d.path(), None, args);
        none_committed(&out, &format!("seat {args:?}"));
    }
    for verb in verbs(d.path()).iter().filter(|v| *v != "changes") {
        for args in runs(verb) {
            let mut all = vec![verb.as_str()];
            all.extend(args.iter().copied());
            let out = surface_in(d.path(), &all, Some("7"));
            none_committed(&out, &format!("{all:?}"));
            all.extend(["--format", "json"]);
            let out = surface_in(d.path(), &all, Some("7"));
            none_committed(&out, &format!("{all:?}"));
        }
    }
    // The control: the write laid the list's line and the registration, so a
    // verb that printed what it wrote would print them.
    let written = support::surface::user(d.path()).to_string();
    assert!(
        written.contains(COMMITTED[0]) && written.contains(COMMITTED[1]),
        "{written}"
    );
}

#[test]
fn a_row_file_that_does_not_parse_is_refused_by_its_path_line_and_column() {
    let d = content(None);
    put(
        d.path(),
        "registry/keys.toml",
        "[[surface_key]]\nid = \"model\"\nkey = [\"model\"]\nform = \"setting\"\ntext = \
         \"SENTINEL_printed_text\n",
    );
    for args in [&["show"][..], &["by-hand", "--format", "json"][..]] {
        let out = surface(d.path(), args);
        clean(&out, "a row file that does not parse");
        assert_eq!(out.status.code(), Some(1), "{}", text(&out));
        let said = text(&out);
        assert!(
            said.contains("registry/keys.toml:5:"),
            "path, line and column: {said}"
        );
    }
}
