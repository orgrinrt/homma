//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat identity`: the handle of the identity the bound seat works under, and with
//! `--address` the entry's address with the mark of the session after a plus, each read from the
//! binding record as the bind resolved it, and the mark from the session's id the tree's own start
//! record holds. Every test hands the run its own home and configuration directory under a
//! temporary directory.

mod support;

use std::path::Path;

use support::seats::{content, put, record_path, run_git, seat};
use support::start::{TABLE, content as start_content, run};
use support::surface::config;

/// The catalogue entry of the fixture's identity, with an address to post under.
const ADDRESS: &str = "git_email = \"Pike+Old@Example.invalid\"\n";

/// The fixture with the role `coordinator` set locally, the entry `pike` given `extra` lines and
/// committed, and the seat bound.
fn bound_with(extra: &str) -> tempfile::TempDir {
    let d = content(Some("coordinator"));
    let manifest = std::fs::read_to_string(d.path().join("homma.toml")).unwrap();
    if !extra.is_empty() {
        put(d.path(), "homma.toml", &format!("{manifest}{extra}"));
        run_git(d.path(), &["commit", "-qam", "an address"]);
    }
    let out = seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{out:?}");
    d
}

/// `homma seat identity <args>` over `root` from the working directory `cwd`, with the host's
/// configuration directory and the home under `root`, the project variable and the role variable
/// removed: its exit, its standard output and its standard error.
fn identity(root: &Path, cwd: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let home = root.join("home");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::create_dir_all(config(root)).unwrap();
    let out = support::bin()
        .arg("--config")
        .arg(root.join("homma.toml"))
        .args(["seat", "identity"])
        .args(args)
        .current_dir(cwd)
        .env("HOME", &home)
        .env("CLAUDE_CONFIG_DIR", config(root))
        .env_remove("CLAUDE_PROJECT_DIR")
        .env_remove(support::seats::VAR)
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

/// A content repository for a start that reads the session's id, with the role `poster` on a seat
/// of the identity `pike`, whose entry has an address. Nothing is bound.
fn posting() -> tempfile::TempDir {
    let table = format!(
        "{TABLE}session_field = \"session_id\"\n\n[org.oz]\nrole = \"king\"\nhandle = \"oz\"\n\n\
         [org.pike]\nrole = \"hand\"\nhandle = \"pike\"\n{ADDRESS}"
    );
    let rows = "[[seat_class]]\nid = \"posting\"\ndescription = \"d\"\n\n[[seat]]\nid = \
                \"poster\"\ndescription = \"d\"\nclasses = [\"posting\"]\nidentity = \"pike\"\n\n\
                [[role]]\nid = \"poster\"\ndescription = \"d\"\nseat = \"poster\"\n";
    start_content(&table, rows)
}

/// Standard output empty, one line on standard error and exit 1.
fn refused(got: &(Option<i32>, String, String), words: &[&str]) {
    let (code, said, err) = got;
    assert_eq!(*code, Some(1), "{said}{err}");
    assert_eq!(said, "", "{err}");
    assert_eq!(err.lines().count(), 1, "{err}");
    for w in words {
        assert!(err.contains(w), "`{w}` in {err}");
    }
}

/// The start record of the tree at `git_dir`, holding the session's id `id`.
fn recording(git_dir: &Path, id: &str) {
    put(
        git_dir,
        "homma/start.toml",
        &format!("run = 1\nsession = \"{id}\"\n"),
    );
}

#[test]
fn seat_identity_prints_the_handle_of_the_entry_and_an_alias_prints_the_entry_s_handle() {
    // Mutation: the verb printing the identity as the seat row names it prints `pk` for the alias;
    // one that prints on the error stream fails the empty-error assertions.
    let d = bound_with("");
    let (code, said, err) = identity(d.path(), d.path(), &[]);
    assert_eq!((code, said.as_str(), err.as_str()), (Some(0), "pike\n", ""));
    let seats = std::fs::read_to_string(d.path().join("registry/seats.toml")).unwrap();
    put(
        d.path(),
        "registry/seats.toml",
        &seats.replace("identity = \"pike\"", "identity = \"pk\""),
    );
    run_git(d.path(), &["commit", "-qam", "the identity by its alias"]);
    assert!(seat(d.path(), None, &["bind"]).status.success());
    let (code, said, err) = identity(d.path(), d.path(), &[]);
    assert_eq!((code, said.as_str(), err.as_str()), (Some(0), "pike\n", ""));
}

#[test]
fn seat_identity_with_no_seat_bound_a_formed_seat_none_named_or_an_unread_record_is_one_line_exit_1()
 {
    // Mutation: any of the four answered with exit 0, printing nothing, or with its line on
    // standard output, fails; a formed seat answered with the handle of one of its classes' seats
    // prints a handle.
    let d = content(None);
    for args in [&[][..], &["--address"][..]] {
        refused(&identity(d.path(), d.path(), args), &["no seat is bound"]);
    }
    let rows = std::fs::read_to_string(d.path().join("registry/seats.toml")).unwrap();
    put(
        d.path(),
        "registry/seats.toml",
        &format!(
            "{rows}\n[[seat]]\nid = \"bare\"\ndescription = \"No identity.\"\nclasses = \
             [\"plain\"]\n\n[[role]]\nid = \"bare\"\ndescription = \"Starts on the seat `bare`.\"\n\
             seat = \"bare\"\n"
        ),
    );
    run_git(d.path(), &["commit", "-qam", "a seat with no identity"]);
    for (role, words) in [("review", "formed"), ("bare", "`bare`")] {
        assert!(
            seat(d.path(), None, &["bind", "--role", role])
                .status
                .success()
        );
        for args in [&[][..], &["--address"][..]] {
            refused(&identity(d.path(), d.path(), args), &[words]);
        }
    }
    std::fs::write(record_path(d.path()), "not = [toml").unwrap();
    for args in [&[][..], &["--address"][..]] {
        refused(&identity(d.path(), d.path(), args), &["does not read"]);
    }
}

#[test]
fn seat_identity_is_named_by_no_local_key_variable_or_option() {
    // Mutation: a verb that reads a name from a local key or a variable prints `oz`; an option that
    // names one is accepted where the verb takes none.
    let d = bound_with("");
    put(
        d.path(),
        "homma.local.toml",
        "[session]\nrole = \"coordinator\"\nidentity = \"oz\"\n\n[seat]\nidentity = \"oz\"\n",
    );
    let home = d.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let out = support::bin()
        .arg("--config")
        .arg(d.path().join("homma.toml"))
        .args(["seat", "identity"])
        .current_dir(d.path())
        .env("HOME", &home)
        .env("CLAUDE_CONFIG_DIR", config(d.path()))
        .env("HOMMA_IDENTITY", "oz")
        .env("HOMMA_SEAT_IDENTITY", "oz")
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout), "pike\n", "{out:?}");
    let (code, said, _) = identity(d.path(), d.path(), &["--identity", "oz"]);
    assert_eq!(code, Some(2), "an option naming an identity is no option");
    assert_eq!(said, "");
}

#[test]
fn seat_identity_prints_what_the_record_holds_and_does_not_resolve_the_entry_again() {
    // Mutation: a verb that resolves the seat's identity in the catalogue as it now stands prints
    // nothing for the entry renamed after the bind, or its address as then written.
    let d = bound_with(ADDRESS);
    let manifest = std::fs::read_to_string(d.path().join("homma.toml")).unwrap();
    put(
        d.path(),
        "homma.toml",
        &manifest
            .replace("[org.pike]", "[org.renamed]")
            .replace("handle = \"pike\"", "handle = \"renamed\"")
            .replace("Pike+Old@Example.invalid", "other@example.invalid"),
    );
    run_git(d.path(), &["commit", "-qam", "the entry renamed"]);
    let (code, said, _) = identity(d.path(), d.path(), &[]);
    assert_eq!((code, said.as_str()), (Some(0), "pike\n"));
    let (code, said, _) = identity(d.path(), d.path(), &["--address"]);
    assert_eq!((code, said.as_str()), (Some(0), "pike@example.invalid\n"));
}

#[test]
fn seat_identity_address_with_no_session_id_recorded_prints_it_unmarked_with_one_line_on_stderr() {
    // Mutation: a mark made up where none is recorded, the line left out, the line on standard
    // output, or exit 1.
    let d = bound_with(ADDRESS);
    let (code, said, err) = identity(d.path(), d.path(), &["--address"]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(said, "pike@example.invalid\n");
    assert_eq!(err.lines().count(), 1, "{err}");
    assert!(err.contains("no session's id is recorded"), "{err}");
    // A start record that holds none says the same.
    put(&d.path().join(".git"), "homma/start.toml", "run = 1\n");
    let (code, said, err) = identity(d.path(), d.path(), &["--address"]);
    assert_eq!((code, said.as_str()), (Some(0), "pike@example.invalid\n"));
    assert!(err.contains("no session's id is recorded"), "{err}");
}

#[test]
fn seat_identity_address_with_a_session_id_recorded_marks_the_address_with_it_after_a_plus() {
    // Mutation: the mark appended after the domain or dropped, the id read from another field, or
    // the line on standard error still said where an id is recorded.
    let d = bound_with(ADDRESS);
    recording(&d.path().join(".git"), "s-1");
    let (code, said, err) = identity(d.path(), d.path(), &["--address"]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(said, "pike+s-1@example.invalid\n");
    assert_eq!(err, "");
    // The handle is no part of the mark.
    let (_, said, _) = identity(d.path(), d.path(), &[]);
    assert_eq!(said, "pike\n");
}

#[test]
fn seat_identity_address_marks_only_with_an_id_the_catalogue_reads_as_a_handle() {
    // Mutation: the id put after the plus with no check of its characters, so an id holding a
    // newline, a space, an at sign or an angle bracket makes an output that is no address or is two
    // lines; or the check kept but the unmarked address printed without the one line.
    let d = bound_with(ADDRESS);
    // Each id is the text of a basic string of the record, so the first holds a real newline.
    for (written, what) in [
        ("s\\n1", "a newline"),
        ("s 1", "a space"),
        ("s@1", "an at sign"),
        ("s>1", "an angle bracket"),
    ] {
        recording(&d.path().join(".git"), written);
        let (code, said, err) = identity(d.path(), d.path(), &["--address"]);
        assert_eq!(code, Some(0), "{what}: {err}");
        assert_eq!(said, "pike@example.invalid\n", "{what}");
        assert_eq!(err.lines().count(), 1, "{what}: {err}");
        assert!(err.contains("no session's id is recorded"), "{what}: {err}");
    }
    // An id the check passes still marks the address.
    recording(&d.path().join(".git"), "s.1_a-B");
    let (_, said, err) = identity(d.path(), d.path(), &["--address"]);
    assert_eq!(said, "pike+s.1_a-B@example.invalid\n", "{err}");
}

#[test]
fn seat_identity_address_of_an_entry_with_no_address_is_one_line_and_exit_1() {
    // Mutation: an address made of the handle, or of the mark alone, is printed.
    let d = bound_with("");
    recording(&d.path().join(".git"), "s-1");
    refused(&identity(d.path(), d.path(), &["--address"]), &[
        "no address",
    ]);
}

#[test]
fn seat_identity_address_takes_the_mark_from_the_start_record_of_the_tree_it_runs_in() {
    // Mutation: the id read from the clone's own record where the verb runs in a worktree of it
    // prints `s-clone`; one that reads the worktree's record from the clone prints `s-tree`.
    let d = bound_with(ADDRESS);
    recording(&d.path().join(".git"), "s-clone");
    let wt = d.path().join("wt");
    run_git(d.path(), &["worktree", "add", "-q", wt.to_str().unwrap()]);
    let (_, said, err) = identity(d.path(), &wt, &["--address"]);
    assert_eq!(said, "pike@example.invalid\n", "{err}");
    assert!(err.contains("no session's id is recorded"), "{err}");
    recording(&d.path().join(".git/worktrees/wt"), "s-tree");
    let (_, said, _) = identity(d.path(), &wt, &["--address"]);
    assert_eq!(said, "pike+s-tree@example.invalid\n");
    let (_, said, _) = identity(d.path(), d.path(), &["--address"]);
    assert_eq!(said, "pike+s-clone@example.invalid\n");
}

#[test]
fn seat_identity_address_over_a_start_record_that_does_not_read_is_unmarked_with_the_line() {
    // Mutation: an unread start record read as holding an id, refusing the verb, or printing the
    // record's text.
    let d = bound_with(ADDRESS);
    put(&d.path().join(".git"), "homma/start.toml", "not = [toml");
    let (code, said, err) = identity(d.path(), d.path(), &["--address"]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(said, "pike@example.invalid\n");
    assert_eq!(err.lines().count(), 1, "{err}");
    assert!(!err.contains("toml"), "{err}");
}

#[test]
fn seat_identity_address_after_a_start_that_carried_a_session_id_is_marked_with_it() {
    // Mutation: the mark read from anything but the id the start wrote into its record from
    // `[start] session_field`: a start whose payload carries `s-7` marks the address with `s-7`,
    // and the next start's id replaces it.
    let d = posting();
    let out = run(
        d.path(),
        &["--role", "poster"],
        r#"{"source":"startup","session_id":"s-7"}"#,
        &[],
    );
    assert!(out.status.success(), "{out:?}");
    let (code, said, err) = identity(d.path(), d.path(), &["--address"]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(said, "pike+s-7@example.invalid\n");
    let out = run(
        d.path(),
        &["--role", "poster"],
        r#"{"source":"startup","session_id":"s-8"}"#,
        &[],
    );
    assert!(out.status.success(), "{out:?}");
    let (_, said, _) = identity(d.path(), d.path(), &["--address"]);
    assert_eq!(said, "pike+s-8@example.invalid\n");
}

#[test]
fn seat_identity_after_a_start_is_the_same_with_the_clone_s_local_file_taken_away() {
    // Mutation: a verb that asks the clone's local file which role the session is, and answers for
    // that role's seat, answers for the manifest's role once the file is gone, whose seat has no
    // identity, and exits 1.
    let d = posting();
    let local = d.path().join("homma.local.toml");
    std::fs::write(&local, "[session]\nrole = \"poster\"\n").unwrap();
    let out = run(
        d.path(),
        &[],
        r#"{"source":"startup","session_id":"s-7"}"#,
        &[],
    );
    assert!(out.status.success(), "{out:?}");
    let asked = || [&[][..], &["--address"]].map(|args| identity(d.path(), d.path(), args));
    let with = asked();
    assert_eq!(with[0].1, "pike\n", "{}", with[0].2);
    assert_eq!(with[1].1, "pike+s-7@example.invalid\n", "{}", with[1].2);
    std::fs::remove_file(&local).unwrap();
    assert_eq!(asked(), with);
}
