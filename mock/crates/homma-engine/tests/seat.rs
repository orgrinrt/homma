//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat`: the binding a start makes and the record it keeps, the check,
//! and which classes the bound seat may dispatch, run as the binary over a
//! content repository committed from the fixture under `tests/fixtures/seats/`.

use std::fs;
use std::path::{Path, PathBuf};

mod support;

use support::{bin, git};

const MANIFEST: &str = include_str!("fixtures/seats/homma.toml");
const CLASSES: &str = include_str!("fixtures/seats/registry/classes.toml");
const SEATS: &str = include_str!("fixtures/seats/registry/seats.toml");

/// The variable the fixture's `[session] role_var` names.
const VAR: &str = "HOMMA_SEAT_TEST_ROLE";

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn run_git(root: &Path, args: &[&str]) -> String {
    let out = git()
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .arg("-C")
        .arg(root)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap()
}

/// The content repository of the fixture, committed, with `homma.local.toml`
/// ignored and holding `local`.
fn content(local: Option<&str>) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "homma.toml", MANIFEST);
    put(d.path(), "registry/classes.toml", CLASSES);
    put(d.path(), "registry/seats.toml", SEATS);
    put(d.path(), ".gitignore", "homma.local.toml\n");
    run_git(d.path(), &["init", "-q"]);
    run_git(d.path(), &["add", "."]);
    run_git(d.path(), &["commit", "-q", "-m", "rows"]);
    if let Some(role) = local {
        put(
            d.path(),
            "homma.local.toml",
            &format!("[session]\nrole = \"{role}\"\n"),
        );
    }
    d
}

/// `homma seat <args>` over the content repository at `root`, the variable set
/// to `var` where it is given and removed where not.
fn seat(root: &Path, var: Option<&str>, args: &[&str]) -> std::process::Output {
    let mut cmd = bin();
    cmd.arg("--config")
        .arg(root.join("homma.toml"))
        .arg("seat")
        .args(args)
        .env_remove(VAR);
    if let Some(v) = var {
        cmd.env(VAR, v);
    }
    cmd.output().unwrap()
}

fn text(out: &std::process::Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// The binding record of the clone at `root`, under its common git directory.
fn record_path(root: &Path) -> PathBuf {
    root.join(".git/homma/seat.toml")
}

fn record(root: &Path) -> Option<String> {
    fs::read_to_string(record_path(root)).ok()
}

#[test]
fn bind_writes_the_record_under_the_common_git_directory_with_the_seat_and_its_digest() {
    let d = content(Some("coordinator"));
    let out = seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        text(&out).contains("`coordinator`") && text(&out).contains("`coord`"),
        "{}",
        text(&out)
    );
    let r: toml::Table = record(d.path()).expect("a record").parse().unwrap();
    assert_eq!(r["role"].as_str(), Some("coordinator"));
    assert_eq!(r["seat"].as_str(), Some("coord"));
    assert_eq!(r["digest"].as_str().map(str::len), Some(64));
    let composed = r["composed"].as_table().expect("the composed seat whole");
    assert_eq!(composed["identity"].as_str(), Some("pike"));
    assert!(
        composed["dispatches"]["allowed"]
            .as_table()
            .unwrap()
            .contains_key("reviewer"),
        "{composed:?}"
    );
    // Never tracked.
    assert_eq!(run_git(d.path(), &["status", "--porcelain"]), "");
}

#[test]
fn a_formed_seat_is_recorded_as_formed_with_the_role_s_classes() {
    let d = content(Some("review"));
    assert!(seat(d.path(), None, &["bind"]).status.success());
    let r: toml::Table = record(d.path()).unwrap().parse().unwrap();
    assert_eq!(r["seat"].as_str(), Some("formed"));
    assert_eq!(
        r["classes"].as_array().unwrap().len(),
        2,
        "the role's classes: {r:?}"
    );
}

#[test]
fn a_bind_from_a_worktree_of_the_clone_writes_the_clone_s_one_record() {
    let d = content(None);
    let wt = d.path().join("wt");
    run_git(d.path(), &["worktree", "add", "-q", wt.to_str().unwrap()]);
    let out = seat(&wt, None, &["bind", "--role", "review"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        record(d.path()).is_some_and(|r| r.contains("review")),
        "{:?}",
        record(d.path())
    );
}

#[test]
fn the_variable_over_the_key_prints_both_and_takes_the_variable_s() {
    let d = content(Some("coordinator"));
    let out = seat(d.path(), Some("review"), &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    let said = text(&out);
    assert!(
        said.contains(VAR) && said.contains("`review`") && said.contains("`coordinator`"),
        "{said}"
    );
    assert!(record(d.path()).unwrap().contains("role = \"review\""));
}

#[test]
fn a_set_and_empty_variable_is_refused_naming_it() {
    let d = content(Some("coordinator"));
    let out = seat(d.path(), Some(""), &["bind"]);
    assert!(!out.status.success());
    assert!(text(&out).contains(VAR), "{}", text(&out));
    assert!(record(d.path()).is_none());
}

#[test]
fn a_role_no_row_answers_is_refused_naming_the_roles_there_are() {
    let d = content(None);
    let out = seat(d.path(), None, &["bind", "--role", "nobody"]);
    assert!(!out.status.success());
    let said = text(&out);
    assert!(
        said.contains("`nobody`") && said.contains("`coordinator`") && said.contains("`review`"),
        "{said}"
    );
    assert!(record(d.path()).is_none());
}

#[test]
fn a_row_file_differing_from_the_head_binds_nothing() {
    let d = content(Some("coordinator"));
    put(
        d.path(),
        "registry/more.toml",
        "[[seat_class]]\nid = \"extra\"\ndescription = \"New.\"\n",
    );
    let out = seat(d.path(), None, &["bind"]);
    assert!(!out.status.success());
    assert!(
        text(&out).contains("`registry/more.toml`"),
        "{}",
        text(&out)
    );
    assert!(record(d.path()).is_none());
}

#[test]
fn a_tracked_layer_of_the_manifest_differing_from_the_head_binds_nothing() {
    let d = content(None);
    put(
        d.path(),
        "homma.toml",
        &format!("{MANIFEST}\n# an edit not committed\n"),
    );
    let out = seat(d.path(), None, &["bind", "--role", "coordinator"]);
    assert!(!out.status.success());
    assert!(text(&out).contains("`homma.toml`"), "{}", text(&out));
    assert!(record(d.path()).is_none());
}

#[test]
fn a_commit_changing_a_class_the_bound_seat_holds_leaves_dispatch_answering_from_the_record() {
    let d = content(Some("coordinator"));
    assert!(seat(d.path(), None, &["bind"]).status.success());
    let before = record(d.path());
    put(
        d.path(),
        "registry/classes.toml",
        &CLASSES.replace("dispatches = [\"reviewer\"]\n", ""),
    );
    run_git(d.path(), &[
        "commit",
        "-q",
        "-am",
        "the coordinator dispatches nothing",
    ]);
    let out = seat(d.path(), None, &["may-dispatch", "reviewer"]);
    assert!(out.status.success(), "{}", text(&out));
    let said = text(&out);
    assert!(
        said.contains("the rows now compose this seat otherwise"),
        "{said}"
    );
    assert_eq!(
        said.lines()
            .filter(|l| l.contains("compose this seat otherwise"))
            .count(),
        1
    );
    assert_eq!(
        record(d.path()),
        before,
        "no verb but a bind writes the record"
    );
}

#[test]
fn every_combination_of_the_key_the_variable_and_the_option_bound_twice_gives_equal_records() {
    let keys = [None, Some("coordinator"), Some("review")];
    let vars = [None, Some(""), Some("coordinator"), Some("review")];
    let options = [None, Some("coordinator"), Some("review")];
    for key in keys {
        let d = content(key);
        for var in vars {
            for option in options {
                let mut args = vec!["bind"];
                if let Some(o) = option {
                    args.extend(["--role", o]);
                }
                let mut twice = Vec::new();
                for _ in 0 .. 2 {
                    let _ = fs::remove_file(record_path(d.path()));
                    let out = seat(d.path(), var, &args);
                    twice.push((out.status.success(), record(d.path())));
                }
                let case = format!("key {key:?}, variable {var:?}, option {option:?}");
                assert_eq!(twice[0], twice[1], "{case}");
                let expected = if var == Some("") { None } else { option.or(var).or(key) };
                match expected {
                    None => assert_eq!(twice[0], (false, None), "{case}"),
                    Some(role) => {
                        let r: toml::Table = twice[0].1.as_deref().unwrap().parse().unwrap();
                        assert_eq!(r["role"].as_str(), Some(role), "{case}");
                    },
                }
            }
        }
    }
}

#[test]
fn a_change_of_the_key_after_the_start_changes_nothing_a_verb_answers() {
    let d = content(Some("coordinator"));
    assert!(seat(d.path(), None, &["bind"]).status.success());
    put(
        d.path(),
        "homma.local.toml",
        "[session]\nrole = \"review\"\n",
    );
    let out = seat(d.path(), Some("review"), &["may-dispatch", "reviewer"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("`coord`"), "{}", text(&out));
}

#[test]
fn check_prints_nothing_and_exits_0_on_a_clean_fixture() {
    let d = content(None);
    let out = seat(d.path(), None, &["check"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert_eq!(text(&out), "");
}

/// `homma seat check <names>` over the fixture with `extra` beside its rows.
fn check_with(extra: &str, manifest: Option<&str>, names: &[&str]) -> std::process::Output {
    let d = content(None);
    put(d.path(), "registry/extra.toml", extra);
    if let Some(m) = manifest {
        put(d.path(), "homma.toml", &format!("{MANIFEST}\n{m}"));
    }
    let mut args = vec!["check"];
    args.extend(names);
    seat(d.path(), None, &args)
}

/// Exit 1 and exactly one line, carrying every word of `words`.
fn one_line(out: &std::process::Output, words: &[&str]) {
    assert_eq!(out.status.code(), Some(1), "{}", text(out));
    let said = text(out);
    assert_eq!(said.lines().count(), 1, "{said}");
    for w in words {
        assert!(said.contains(w), "`{w}` in {said}");
    }
}

#[test]
fn check_prints_a_clash_as_one_line_and_exits_1() {
    let out = check_with(
        "[[seat]]\nid = \"pair\"\ndescription = \"Two facets.\"\nclasses = [\"coordinator\", \
         \"reviewer\"]\n",
        None,
        &[],
    );
    one_line(&out, &[
        "`pair`",
        "`coordinator` gives text",
        "`reviewer` gives text",
    ]);
}

#[test]
fn check_prints_a_reference_no_row_answers() {
    let out = check_with(
        "[[role]]\nid = \"lost\"\ndescription = \"Names no seat there is.\"\nseat = \"nowhere\"\n",
        None,
        &[],
    );
    one_line(&out, &["`lost`", "`nowhere`"]);
}

#[test]
fn check_prints_a_field_a_higher_layer_retyped() {
    let out = check_with(
        "",
        Some(
            "[[registry.namespace]]\nkey = \"seat\"\n\n[[registry.namespace.field]]\nname = \
             \"description\"\ntype = \"integer\"\nrequired = true\n",
        ),
        &[],
    );
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("`seat`") && text(&out).contains("`description`"),
        "{}",
        text(&out)
    );
}

#[test]
fn check_prints_an_identity_that_is_the_king_s() {
    let out = check_with(
        "[[seat]]\nid = \"crowned\"\ndescription = \"The king's.\"\nclasses = [\"plain\"]\nidentity \
         = \"oz\"\n",
        None,
        &[],
    );
    one_line(&out, &["`crowned`", "`oz`", "king"]);
}

#[test]
fn check_of_a_named_seat_composes_that_seat_alone() {
    let out = check_with(
        "[[seat]]\nid = \"pair\"\ndescription = \"Two facets.\"\nclasses = [\"coordinator\", \
         \"reviewer\"]\n",
        None,
        &["coord", "review"],
    );
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert_eq!(text(&out), "");
}

#[test]
fn may_dispatch_passes_a_listed_class_naming_the_bound_seat_and_refuses_an_unlisted_one() {
    let d = content(Some("coordinator"));
    assert!(seat(d.path(), None, &["bind"]).status.success());
    let before = record(d.path());
    let listed = seat(d.path(), None, &["may-dispatch", "reviewer"]);
    assert_eq!(listed.status.code(), Some(0), "{}", text(&listed));
    assert!(
        text(&listed).contains("`reviewer`") && text(&listed).contains("the seat `coord`"),
        "{}",
        text(&listed)
    );
    let unlisted = seat(d.path(), None, &["may-dispatch", "plain"]);
    one_line(&unlisted, &["`coord`", "`plain`", "`reviewer`"]);
    assert_eq!(record(d.path()), before, "the verb writes nothing");
}

#[test]
fn may_dispatch_refuses_every_class_for_a_session_with_no_binding() {
    let d = content(None);
    for class in ["reviewer", "plain", "coordinator", "nothing"] {
        let out = seat(d.path(), None, &["may-dispatch", class]);
        one_line(&out, &["no seat is bound", "homma seat bind"]);
    }
    assert!(record(d.path()).is_none());
}

#[test]
fn may_dispatch_for_a_formed_seat_names_the_role_and_the_word_formed() {
    let d = content(None);
    put(
        d.path(),
        "registry/lead.toml",
        "[[role]]\nid = \"lead\"\ndescription = \"Forms a lead.\"\nclasses = [\"coordinator\", \
         \"plain\"]\n",
    );
    run_git(d.path(), &["add", "registry/lead.toml"]);
    run_git(d.path(), &["commit", "-q", "-m", "a formed role"]);
    assert!(
        seat(d.path(), None, &["bind", "--role", "lead"])
            .status
            .success()
    );
    let out = seat(d.path(), None, &["may-dispatch", "reviewer"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert!(
        text(&out).contains("`lead`") && text(&out).contains("formed"),
        "{}",
        text(&out)
    );
    let refused = seat(d.path(), None, &["may-dispatch", "plain"]);
    one_line(&refused, &["`lead`", "formed", "`plain`"]);
}
