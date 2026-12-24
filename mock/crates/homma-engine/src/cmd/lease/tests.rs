//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use std::path::PathBuf;

use homma_core::release::sh;
use homma_core::swap::{Swapped, swap_file};

use super::*;

const CATALOGUE: &str = r#"
[org.oz]
role = "king"
handle = "oz"

[org.inge]
role = "journeyman"
handle = "inge"
aliases = ["iida"]
git_email = "inge@example.invalid"
"#;

/// A bare remote holding `main`, and two workspace clones of it, as two
/// sessions in two containers would have.
struct Two {
    _tmp: tempfile::TempDir,
    a:    PathBuf,
    b:    PathBuf,
    ws:   Workspace,
}

fn git(cwd: &Path, args: &[&str]) -> String {
    let out = sh::run(cwd, "git", args).unwrap();
    assert!(out.ok(), "git {}: {}", args.join(" "), out.log());
    out.stdout.trim().to_string()
}

fn clone(root: &Path, name: &str) -> PathBuf {
    git(root, &["clone", "--quiet", "remote.git", name]);
    let dir = root.join(name);
    for (k, v) in [
        ("user.email", "t@t"),
        ("user.name", "t"),
        ("commit.gpgsign", "false"),
        ("core.hooksPath", "/dev/null"),
    ] {
        git(&dir, &["config", k, v]);
    }
    dir
}

fn two() -> Two {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    git(root, &[
        "init",
        "--quiet",
        "--bare",
        "-b",
        "main",
        "remote.git",
    ]);
    let seed = clone(root, "seed");
    std::fs::write(seed.join("homma.toml"), CATALOGUE).unwrap();
    git(&seed, &["add", "homma.toml"]);
    git(&seed, &["commit", "--quiet", "-m", "seed"]);
    git(&seed, &["push", "--quiet", "origin", "main"]);
    Two {
        a:    clone(root, "a"),
        b:    clone(root, "b"),
        ws:   Workspace::parse(CATALOGUE).unwrap(),
        _tmp: tmp,
    }
}

fn at(s: &str) -> Timestamp {
    s.parse().unwrap()
}

fn take<'a>(session: &'a str, replaces: Option<&'a str>) -> Ask<'a> {
    Ask::Take {
        session,
        job: "identity-lane",
        replaces,
    }
}

#[test]
fn a_take_from_one_clone_is_seen_and_refused_from_the_other() {
    let t = two();
    let now = at("2026-11-23T12:00:00Z");
    let Done::Held(l) = run(&t.a, &t.ws, "inge", take("s1", None), None, now).unwrap() else {
        panic!("a free identity is taken");
    };
    assert_eq!(
        l.expires,
        at("2026-11-23T14:00:00Z"),
        "`[lease] minutes` by default"
    );
    let err = format!(
        "{:#}",
        run(&t.b, &t.ws, "inge", take("s2", None), None, now).unwrap_err()
    );
    assert!(err.contains("held by session `s1`"), "{err}");
    let (seen, _) = read(&t.b, &t.ws, "inge").unwrap();
    assert_eq!(seen.unwrap().session, "s1");
    assert_eq!(
        git(&t.a, &["status", "--porcelain"]),
        "",
        "no working tree is written"
    );
}

#[test]
fn a_named_takeover_lands_and_the_ledger_keeps_both_holders() {
    let t = two();
    let now = at("2026-11-23T12:00:00Z");
    run(&t.a, &t.ws, "inge", take("s1", None), Some(60), now).unwrap();
    let Done::Held(l) = run(&t.b, &t.ws, "inge", take("s2", Some("s1")), None, now).unwrap() else {
        panic!("a named takeover writes");
    };
    assert_eq!(l.replaces.as_deref(), Some("s1"));
    let log = git(&t.b, &[
        "log",
        "--format=%s",
        "origin/main",
        "--",
        &record_path(&t.ws, "inge"),
    ]);
    assert_eq!(
        log,
        "lease: inge taken over from s1 for identity-lane\nlease: inge held for identity-lane"
    );
}

#[test]
fn a_release_frees_the_identity_for_the_next_session() {
    let t = two();
    let now = at("2026-11-23T12:00:00Z");
    run(&t.a, &t.ws, "inge", take("s1", None), None, now).unwrap();
    assert_eq!(
        run(
            &t.a,
            &t.ws,
            "inge",
            Ask::Release {
                session: "s1",
            },
            None,
            now
        )
        .unwrap(),
        Done::Free
    );
    let (seen, _) = read(&t.b, &t.ws, "inge").unwrap();
    assert_eq!(seen, None);
    assert!(matches!(
        run(&t.b, &t.ws, "inge", take("s2", None), None, now).unwrap(),
        Done::Held(_)
    ));
}

#[test]
fn a_take_after_another_landed_is_refused_never_overwritten() {
    // `b` fetched before `a` took the identity, so its tracking ref is stale;
    // the run fetches afresh, and so refuses rather than overwriting.
    let t = two();
    let now = at("2026-11-23T12:00:00Z");
    git::fetch_branch(&t.b, "origin", "main").unwrap();
    run(&t.a, &t.ws, "inge", take("s1", None), None, now).unwrap();
    assert!(run(&t.b, &t.ws, "inge", take("s2", None), None, now).is_err());
}

#[test]
fn the_king_and_a_stranger_hold_no_lease() {
    let t = two();
    let now = at("2026-11-23T12:00:00Z");
    assert!(run(&t.a, &t.ws, "oz", take("s1", None), None, now).is_err());
    assert!(run(&t.a, &t.ws, "nobody", take("s1", None), None, now).is_err());
}

#[test]
fn a_line_says_who_holds_it_and_whom_it_replaced() {
    assert_eq!(describe("inge", None), "inge free");
    let l = Lease {
        handle:   "inge".into(),
        session:  "s2".into(),
        job:      "j".into(),
        taken:    at("2026-11-23T12:00:00Z"),
        expires:  at("2026-11-23T13:00:00Z"),
        replaces: Some("s1".into()),
    };
    assert_eq!(
        describe("inge", Some(&l)),
        "inge held by s2 for j since 2026-11-23T12:00:00Z until 2026-11-23T13:00:00Z, replacing s1"
    );
}

#[test]
fn an_alias_takes_the_identity_its_entry_names() {
    let t = two();
    let now = at("2026-11-23T12:00:00Z");
    let Done::Held(l) = run(&t.a, &t.ws, "iida", take("s1", None), None, now).unwrap() else {
        panic!("an alias reaches its entry");
    };
    assert_eq!(l.handle, "inge");
    let (seen, _) = read(&t.b, &t.ws, "inge").unwrap();
    assert_eq!(seen.unwrap().session, "s1");
}

#[test]
fn a_name_the_catalogue_lacks_is_refused_even_by_show() {
    let t = two();
    assert!(entry(&t.ws, "inge").is_ok());
    let err = format!("{:#}", entry(&t.ws, "ingeu").unwrap_err());
    assert!(err.contains("no handle or alias"), "{err}");
    assert!(entry(&t.ws, "oz").is_err());
}

#[test]
fn a_lease_lasts_from_a_minute_to_a_week() {
    let t = two();
    let now = at("2026-11-23T12:00:00Z");
    for bad in [0, 7 * 24 * 60 + 1, u32::MAX] {
        assert!(
            run(&t.a, &t.ws, "inge", take("s1", None), Some(bad), now).is_err(),
            "{bad}"
        );
    }
    let mut ws = t.ws.clone();
    ws.lease.minutes = 0;
    assert!(
        run(&t.a, &ws, "inge", take("s1", None), None, now).is_err(),
        "a configured length too"
    );
    assert!(
        run(
            &t.a,
            &t.ws,
            "inge",
            take("s1", None),
            Some(7 * 24 * 60),
            now
        )
        .is_ok()
    );
}

#[test]
fn a_record_that_cannot_be_read_or_names_another_handle_is_refused_not_free() {
    let t = two();
    let now = at("2026-11-23T12:00:00Z");
    let path = record_path(&t.ws, "inge");
    let tip = git::fetch_branch(&t.a, "origin", "main").unwrap();
    let Swapped::Landed(tip) = swap_file(
        &t.a,
        "origin",
        "main",
        &tip,
        &path,
        Some("not = [toml"),
        "x",
    )
    .unwrap() else {
        panic!("lands");
    };
    assert!(read(&t.b, &t.ws, "inge").is_err());
    assert!(
        run(&t.b, &t.ws, "inge", take("s2", None), None, now).is_err(),
        "never overwritten"
    );
    let other = "handle = \"kent\"\nsession = \"s1\"\njob = \"j\"\ntaken = \"2026-11-23T11:00:00Z\"\nexpires = \"2026-11-23T13:00:00Z\"\n";
    swap_file(&t.a, "origin", "main", &tip, &path, Some(other), "y").unwrap();
    let err = format!("{:#}", read(&t.b, &t.ws, "inge").unwrap_err());
    assert!(err.contains("names `kent`"), "{err}");
}

#[test]
fn a_lease_is_read_from_the_clone_named_whatever_a_hook_was_handed() {
    let Some(own) = homma_fixture::own_process() else {
        return;
    };
    let t = two();
    let now = at("2026-11-23T12:00:00Z");
    run(&t.a, &t.ws, "inge", take("s1", None), None, now).unwrap();
    git(t._tmp.path(), &["init", "--quiet", "-b", "main", "other"]);
    let other = t._tmp.path().join("other");
    for (key, value) in homma_core::testing::a_hook_s_variables(&other) {
        // SAFETY: this test's own process, and the test has started no thread.
        unsafe { own.set_var(key, value) };
    }
    let (seen, _) = read(&t.b, &t.ws, "inge").unwrap();
    assert_eq!(seen.unwrap().session, "s1");
}

/// Every push from `a` met by a script in the place of git's own receiver, handed the remote's
/// directory. `moved` in it puts a commit of somebody else's on `main`.
fn received_by(t: &Two, script: &str) {
    let at = t._tmp.path().join("receive");
    let moved = "moved() {\n  made=$(git -C \"$1\" -c user.name=o -c user.email=o@o commit-tree -p main -m other main^{tree})\n  git -C \"$1\" update-ref refs/heads/main \"$made\"\n}\n";
    std::fs::write(&at, format!("{moved}{script}")).unwrap();
    let receive = format!("sh {}", at.display());
    git(&t.a, &["config", "remote.origin.receivepack", &receive]);
}

#[test]
fn a_branch_that_moves_under_every_try_is_said_to_and_nothing_is_said_of_the_write() {
    // Mutation: the last words say that nothing was written, which the lease cannot know: a write
    // of it that was built on has moved the branch too.
    let t = two();
    let now = at("2026-11-23T12:00:00Z");
    let seen = git(&t.a, &["rev-parse", "origin/main"]);
    received_by(&t, "moved \"$1\"\nexec git-receive-pack \"$1\"\n");
    let said = run(&t.a, &t.ws, "inge", take("s1", None), None, now)
        .unwrap_err()
        .to_string();
    assert_eq!(
        said,
        "`main` on `origin` moved under each of 5 tries; ask again"
    );
    git(&t.b, &["fetch", "--quiet", "origin"]);
    let others = git(&t.b, &[
        "log",
        "--format=%s",
        &format!("{seen}..origin/main"),
    ]);
    assert_eq!(others, ["other"; TRIES].join("\n"), "each try was one");
}

/// The first push lands, is built on and is answered as one that did not go through; every later one
/// is met as any is.
const LANDS_AND_IS_BUILT_ON: &str = "[ -e \"$0.asked\" ] && exec git-receive-pack \"$1\"\n: > \"$0.asked\"\ngit-receive-pack \"$1\"\nmoved \"$1\"\nexit 1\n";

/// The subjects of the remote's `main`, the newest first.
fn subjects(t: &Two) -> String {
    git(&t.b, &["fetch", "--quiet", "origin"]);
    git(&t.b, &["log", "--format=%s", "origin/main"])
}

#[test]
fn a_write_that_was_built_on_is_written_anew_by_a_take_and_not_by_a_release() {
    // Mutation: a branch past the write read as one still at the tip, which is an error over a
    // lease that is held, or over one that is freed.
    let t = two();
    let now = at("2026-11-23T12:00:00Z");
    received_by(&t, LANDS_AND_IS_BUILT_ON);
    let Done::Held(l) = run(&t.a, &t.ws, "inge", take("s1", None), None, now).unwrap() else {
        panic!("a write that landed is a lease that is held");
    };
    assert_eq!(read(&t.b, &t.ws, "inge").unwrap().0, Some(l));
    let taken =
        "lease: inge held for identity-lane\nother\nlease: inge held for identity-lane\nseed";
    assert_eq!(subjects(&t), taken);
    std::fs::remove_file(t._tmp.path().join("receive.asked")).unwrap();
    let release = Ask::Release {
        session: "s1",
    };
    assert_eq!(
        run(&t.a, &t.ws, "inge", release, None, now).unwrap(),
        Done::Free
    );
    assert_eq!(read(&t.b, &t.ws, "inge").unwrap().0, None);
    assert_eq!(subjects(&t), format!("other\nlease: release inge\n{taken}"));
}

#[test]
fn a_renewal_that_was_built_on_is_written_anew_and_keeps_when_the_lease_was_taken() {
    // Mutation: a branch past the write read as one still at the tip, which is an error over a
    // lease that was renewed; or the renewal asked again of the record as it was before.
    let t = two();
    let now = at("2026-11-23T12:00:00Z");
    run(&t.a, &t.ws, "inge", take("s1", None), None, now).unwrap();
    received_by(&t, LANDS_AND_IS_BUILT_ON);
    let later = at("2026-11-23T13:00:00Z");
    let renew = Ask::Renew {
        session: "s1",
    };
    let Done::Held(l) = run(&t.a, &t.ws, "inge", renew, None, later).unwrap() else {
        panic!("a renewal that landed is a lease that is held");
    };
    assert_eq!((l.taken, l.expires), (now, at("2026-11-23T15:00:00Z")));
    assert_eq!(read(&t.b, &t.ws, "inge").unwrap().0, Some(l));
    let held = "lease: inge held for identity-lane";
    assert_eq!(
        subjects(&t),
        [held, "other", held, held, "seed"].join("\n"),
        "the renewal twice, once each side of what was built on it"
    );
}
