//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A row of `[agent.hooks]` says where it is registered: the project's local
//! settings unless set, or the user settings. `args` and `handler` belong to a
//! row of the user place only, `repos` to a row of the project only.

use homma_api::{AgentTable, HookPlace};

fn parse(text: &str) -> Result<AgentTable, String> {
    toml::from_str::<AgentTable>(text).map_err(|e| e.to_string())
}

fn one(text: &str) -> homma_api::AgentHook {
    let t = parse(text).unwrap();
    let rows: Vec<_> = t.hooks.iter().map(|(_, r)| r.clone()).collect();
    assert_eq!(rows.len(), 1, "{text}");
    rows.into_iter().next().unwrap()
}

#[test]
fn a_row_naming_no_place_is_the_projects_and_keeps_its_repos() {
    let row = one("[[hooks.PreToolUse]]\nrun = \"scripts/guard\"\nrepos = [\"engine\"]\n");
    assert_eq!(row.place(), HookPlace::Project);
    assert_eq!(row.repos(), &["engine".to_string()]);
    assert!(row.args().is_empty());
    assert!(row.handler().is_empty());
    // and the project place said outright is the same row
    let said = one(
        "[[hooks.PreToolUse]]\nplace = \"project\"\nrun = \"scripts/guard\"\nrepos = \
         [\"engine\"]\n",
    );
    assert_eq!(said, row);
}

#[test]
fn a_row_of_the_user_place_reads_its_args_and_handler() {
    let row = one(
        "[[hooks.Stop]]\nplace = \"user\"\nrun = \"scripts/at-the-end\"\nargs = [\"--quiet\", \
         \"two words\"]\n[hooks.Stop.handler]\nasync = true\ntimeout = 30\nasyncRewake = \
         false\nrewakeSummary = \"done\"\n",
    );
    assert_eq!(row.place(), HookPlace::User);
    assert_eq!(row.run(), "scripts/at-the-end");
    assert_eq!(row.args(), &[
        "--quiet".to_string(),
        "two words".to_string()
    ]);
    let fields: Vec<&str> = row.handler().keys().map(String::as_str).collect();
    assert_eq!(fields, vec![
        "async",
        "asyncRewake",
        "rewakeSummary",
        "timeout"
    ]);
    assert!(row.repos().is_empty());
}

#[test]
fn args_and_handler_on_a_row_of_the_project_are_refused_naming_the_field() {
    for (extra, field) in [
        ("args = [\"--quiet\"]\n", "args"),
        ("[hooks.Stop.handler]\nasync = true\n", "handler"),
    ] {
        let err = parse(&format!("[[hooks.Stop]]\nrun = \"x\"\n{extra}")).unwrap_err();
        assert!(err.contains(field), "`{field}`: {err}");
        assert!(err.contains("project"), "`{field}`: {err}");
    }
}

#[test]
fn repos_on_a_row_of_the_user_place_is_refused() {
    let err =
        parse("[[hooks.Stop]]\nplace = \"user\"\nrun = \"x\"\nrepos = [\"engine\"]\n").unwrap_err();
    assert!(err.contains("repos"), "{err}");
    assert!(err.contains("user"), "{err}");
}

#[test]
fn a_place_the_table_does_not_know_is_refused() {
    let err = parse("[[hooks.Stop]]\nplace = \"home\"\nrun = \"x\"\n").unwrap_err();
    assert!(err.contains("home"), "{err}");
}

#[test]
fn a_handler_field_the_host_does_not_have_is_refused() {
    let err = parse(
        "[[hooks.Stop]]\nplace = \"user\"\nrun = \"x\"\n[hooks.Stop.handler]\ncommand = \"y\"\n",
    )
    .unwrap_err();
    assert!(err.contains("command"), "{err}");
}

#[test]
fn a_row_of_the_user_place_with_no_matcher_has_none_and_one_with_a_matcher_has_it() {
    let none = one("[[hooks.SessionStart]]\nplace = \"user\"\nrun = \"scripts/greet\"\n");
    assert_eq!(none.matcher(), "", "a row naming no matcher is given one");
    let blank =
        one("[[hooks.SessionStart]]\nplace = \"user\"\nmatcher = \" \"\nrun = \"scripts/greet\"\n");
    assert_eq!(blank.matcher(), "", "a blank matcher is none");
    let given = one(
        "[[hooks.PreToolUse]]\nplace = \"user\"\nmatcher = \"Bash\"\nrun = \"scripts/watch\"\n",
    );
    assert_eq!(given.matcher(), "Bash");
    let project = one("[[hooks.PreToolUse]]\nrun = \"scripts/guard\"\n");
    assert_eq!(
        project.matcher(),
        "*",
        "a row of the project is still registered for every tool"
    );
}
