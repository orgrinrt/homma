//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat`: the binding a start makes and the record it keeps, and which
//! classes the bound seat may dispatch, run as the binary over a content
//! repository committed from the fixture under `tests/fixtures/seats/`.

use std::fs;

mod support;

use support::seats::{
    CLASSES,
    MANIFEST,
    SEATS,
    VAR,
    content,
    one_line,
    put,
    record,
    record_path,
    run_git,
    seat,
    text,
};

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
    assert_eq!(composed["identity"]["handle"].as_str(), Some("pike"));
    assert!(composed["identity"].get("address").is_none());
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
fn a_changed_row_file_changes_the_digest_and_an_unchanged_one_keeps_it() {
    let d = content(Some("coordinator"));
    let digest = |root: &std::path::Path| -> String {
        let r: toml::Table = record(root).unwrap().parse().unwrap();
        r["digest"].as_str().unwrap().to_string()
    };
    assert!(seat(d.path(), None, &["bind"]).status.success());
    let first = digest(d.path());
    assert!(seat(d.path(), None, &["bind"]).status.success());
    assert_eq!(
        digest(d.path()),
        first,
        "the same bytes give the same digest"
    );
    put(
        d.path(),
        "registry/classes.toml",
        &CLASSES.replace("Reads a diff.", "Reads a diff closely."),
    );
    run_git(d.path(), &["commit", "-q", "-am", "a description changed"]);
    assert!(seat(d.path(), None, &["bind"]).status.success());
    assert_ne!(digest(d.path()), first);
}

#[test]
fn may_dispatch_from_a_worktree_answers_from_the_clone_s_record() {
    let d = content(Some("coordinator"));
    assert!(seat(d.path(), None, &["bind"]).status.success());
    let wt = d.path().join("wt");
    run_git(d.path(), &["worktree", "add", "-q", wt.to_str().unwrap()]);
    let out = seat(&wt, None, &["may-dispatch", "reviewer"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert_eq!(
        text(&out),
        "`reviewer` may be dispatched, and runs under the seat `coord`\n"
    );
}

#[test]
fn a_second_bind_replaces_the_record_whole() {
    let d = content(None);
    assert!(
        seat(d.path(), None, &["bind", "--role", "coordinator"])
            .status
            .success()
    );
    assert!(
        seat(d.path(), None, &["bind", "--role", "review"])
            .status
            .success()
    );
    let r: toml::Table = record(d.path()).unwrap().parse().unwrap();
    assert_eq!(r["role"].as_str(), Some("review"));
    assert_eq!(r["seat"].as_str(), Some("formed"));
    let composed = r["composed"].as_table().unwrap();
    assert!(!composed.contains_key("identity"), "{composed:?}");
    assert_eq!(
        composed["of"].as_table().unwrap()["formed"].as_str(),
        Some("review")
    );
}

/// The record without its digest, which reads the bytes of the row files.
fn without_digest(root: &std::path::Path) -> toml::Table {
    let mut r: toml::Table = record(root).unwrap().parse().unwrap();
    r.remove("digest");
    r
}

#[test]
fn a_reordered_list_of_a_role_s_classes_gives_the_same_composed_seat_and_record() {
    let d = content(None);
    assert!(
        seat(d.path(), None, &["bind", "--role", "review"])
            .status
            .success()
    );
    let before = without_digest(d.path());
    put(
        d.path(),
        "registry/seats.toml",
        &SEATS.replace(
            "classes = [\"reviewer\", \"plain\"]",
            "classes = [\"plain\", \"reviewer\", \"plain\"]",
        ),
    );
    run_git(d.path(), &["commit", "-q", "-am", "the classes reordered"]);
    let out = seat(d.path(), None, &["bind", "--role", "review"]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(without_digest(d.path()), before);
    assert_eq!(before["classes"].as_array().unwrap(), &[
        toml::Value::from("plain"),
        toml::Value::from("reviewer")
    ]);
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
    // The variable is named by the key that names it: the printer holds no
    // name of a variable.
    assert!(
        said.contains("the variable `[session] role_var` names")
            && said.contains("`review`")
            && said.contains("`coordinator`"),
        "{said}"
    );
    assert!(record(d.path()).unwrap().contains("role = \"review\""));
}

#[test]
fn a_variable_that_is_not_valid_unicode_is_refused_naming_it_by_its_key_and_not_read_as_unset() {
    use std::os::unix::ffi::OsStrExt;
    let d = content(Some("coordinator"));
    let out = support::bin()
        .arg("--config")
        .arg(d.path().join("homma.toml"))
        .args(["seat", "bind"])
        .env("CLAUDE_CONFIG_DIR", support::surface::config(d.path()))
        .env(VAR, std::ffi::OsStr::from_bytes(b"re\xffview"))
        .output()
        .unwrap();
    one_line(&out, &["`[session] role_var`", "not valid unicode"]);
    assert!(!text(&out).contains(VAR), "{}", text(&out));
    assert!(record(d.path()).is_none());
}

#[test]
fn the_option_over_a_differing_variable_says_the_option_is_taken() {
    let d = content(Some("coordinator"));
    let out = seat(d.path(), Some("review"), &["bind", "--role", "coordinator"]);
    assert!(out.status.success(), "{}", text(&out));
    let said = text(&out);
    assert!(
        said.contains("`--role` names `coordinator`, and it is taken over both"),
        "{said}"
    );
    assert!(!said.contains("the variable's is taken"), "{said}");
    assert!(record(d.path()).unwrap().contains("role = \"coordinator\""));
}

#[test]
fn binds_at_once_each_write_a_whole_record() {
    let d = content(Some("coordinator"));
    let runs: Vec<_> = (0 .. 8)
        .map(|i| {
            let role = if i % 2 == 0 { "coordinator" } else { "review" };
            std::process::Command::new(assert_cmd::cargo::cargo_bin("homma-engine"))
                .arg("--config")
                .arg(d.path().join("homma.toml"))
                .args(["seat", "bind", "--role", role])
                .env_remove(VAR)
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn()
                .unwrap()
        })
        .collect();
    for run in runs {
        let out = run.wait_with_output().unwrap();
        assert!(out.status.success(), "{}", text(&out));
    }
    let r: toml::Table = record(d.path()).unwrap().parse().unwrap();
    assert!(r.contains_key("composed"), "{r:?}");
    let leftovers: Vec<_> = fs::read_dir(record_path(d.path()).parent().unwrap())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .filter(|n| n != "seat.toml")
        .collect();
    assert!(leftovers.is_empty(), "{leftovers:?}");
}

#[test]
fn a_set_and_empty_variable_is_refused_naming_it_by_its_key() {
    let d = content(Some("coordinator"));
    let out = seat(d.path(), Some(""), &["bind"]);
    assert!(!out.status.success());
    assert!(
        text(&out).contains("`[session] role_var`") && !text(&out).contains(VAR),
        "{}",
        text(&out)
    );
    assert!(record(d.path()).is_none());
}

#[test]
fn a_role_no_row_answers_is_refused_naming_the_roles_there_are() {
    let d = content(None);
    let out = seat(d.path(), None, &["bind", "--role", "nobody"]);
    assert!(!out.status.success());
    let said = text(&out);
    // The role given is not printed, since no row answers it.
    assert!(
        !said.contains("nobody")
            && said.contains("the role given answers no row")
            && said.contains("`coordinator`")
            && said.contains("`review`"),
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
fn an_overlay_holding_a_role_that_is_no_role_name_binds_nothing_and_names_the_layer() {
    let d = content(None);
    put(
        d.path(),
        "homma.toml",
        &MANIFEST.replace("[session]\n", "[session]\nrole = \"review\"\n"),
    );
    run_git(d.path(), &["commit", "-q", "-am", "the manifest's role"]);
    // The control: the manifest's role binds while no layer fails to read.
    assert!(seat(d.path(), None, &["bind"]).status.success());
    put(
        d.path(),
        "homma.local.toml",
        "[session]\nrole = \"Coordinator\"\n",
    );
    let before = record(d.path());
    let out = seat(d.path(), None, &["bind"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(text(&out).contains("homma.local.toml"), "{}", text(&out));
    assert!(!text(&out).contains("bound the role"), "{}", text(&out));
    // A refused bind removes the record it would have replaced.
    assert!(before.is_some());
    assert_eq!(record(d.path()), None);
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
                    // An empty variable is refused; no role at all passes.
                    None => assert_eq!(twice[0], (var != Some(""), None), "{case}"),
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
fn a_record_whose_composed_seat_is_not_of_its_shape_is_refused_by_name() {
    let d = content(Some("coordinator"));
    assert!(seat(d.path(), None, &["bind"]).status.success());
    let mut r: toml::Table = record(d.path()).unwrap().parse().unwrap();
    r["composed"].as_table_mut().unwrap().remove("dispatches");
    fs::write(record_path(d.path()), toml::to_string(&r).unwrap()).unwrap();
    let out = seat(d.path(), None, &["may-dispatch", "reviewer"]);
    assert!(!out.status.success(), "{}", text(&out));
    let said = text(&out);
    assert!(
        said.contains("the binding record") && said.contains("seat.toml:"),
        "{said}"
    );
    assert!(!said.contains("may dispatch nothing"), "{said}");
}

#[test]
fn a_role_option_that_is_no_role_name_answers_no_row_and_is_not_printed() {
    let d = content(None);
    let out = seat(d.path(), None, &["bind", "--role", "Review"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let said = text(&out);
    assert!(
        said.contains("the role given answers no row") && !said.contains("Review"),
        "{said}"
    );
    assert!(record(d.path()).is_none());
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
