//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What a refusal leaves of what was there before and the command moved, and what it writes, deletes
//! and opens beside that.

use std::fs::Permissions;
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _, symlink};

use super::again::stepped;
use super::left::{mode, planned, set_mode};
use super::*;

/// The text held for `notes`, which the tests below have the command put something in the place of.
pub(super) const NOTES: &str = "mine\n";

/// What the refusal `said` names as not put back.
pub(super) fn left(said: &str) -> &str {
    said.split("put back as it was: ")
        .nth(1)
        .unwrap_or_default()
}

#[test]
fn a_file_that_was_there_before_is_never_taken_away_wherever_the_command_moved_it() {
    // Mutation: a directory in the place of a file taken away with all that is in it; git asked to
    // write a tracked file over one; or a file told by its name, by which one that git does not
    // ignore any more is what the command made. Each loses a token with nothing said. Or the file it
    // lies on left out, whose text nothing else has; or the token given the mode of that one.
    for (script, at) in [
        (
            "rm notes\nmkdir notes\nmv ignored.txt notes/ignored.txt",
            "notes/ignored.txt",
        ),
        (
            "rm lib.rs\nmkdir lib.rs\nmv ignored.txt lib.rs/ignored.txt",
            "lib.rs/ignored.txt",
        ),
        (
            "rm notes\nmkdir -p notes/deep\nmv ignored.txt notes/deep/ignored.txt",
            "notes/deep/ignored.txt",
        ),
        ("mv ignored.txt notes", "notes"),
        ("mv ignored.txt lib.rs", "lib.rs"),
        ("rm -r keep\nmv ignored.txt keep", "keep"),
        ("mkdir new\nmv ignored.txt new/moved.txt", "new/moved.txt"),
        ("mv private visible", "visible/deep/token"),
        ("mv private/token key.txt", "key.txt"),
        ("mv ignored-link link", "link"),
    ] {
        let (f, _) = planned("");
        put(
            &f,
            "broken.sh",
            &format!("echo made > made/new.md\n{script}\nexit 3\n"),
        );
        land(&f);
        let plan = patch(&f, &Updating::new(), true).unwrap().unwrap_err();
        put(&f, "notes", NOTES);
        put(&f, "keep/in", NOTES);
        for path in ["ignored.txt", "private/token", "private/deep/token"] {
            put(&f, path, "a token\n");
            set_mode(&f, path, 0o600);
        }
        put(&f, ".git/info/exclude", "private/\nignored-link\n");
        std::os::unix::fs::symlink("nowhere", f.root().join("ignored-link")).unwrap();
        let manifest = read(&f, "Cargo.toml");
        let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
        let there = f.root().join(at);
        if script.contains("ignored-link") {
            assert_eq!(std::fs::read_link(&there).unwrap(), Path::new("nowhere"));
        } else {
            assert_eq!(read(&f, at), "a token\n", "{script}: {said}");
            assert_eq!(mode(&f, at), 0o600, "{script}");
        }
        let named = at.split('/').next().unwrap();
        assert!(left(&said).contains(named), "{script}: {said}");
        // and the rest is as it was, or beside where it was
        assert_eq!(read(&f, "Cargo.toml"), manifest, "{script}");
        assert!(!f.root().join("made/new.md").exists(), "{script}");
        for (path, beside, text) in [
            ("notes", "notes.was", NOTES),
            ("keep/in", "in.was", NOTES),
            ("lib.rs", "", "// x"),
        ] {
            if !path.starts_with(named) {
                assert_eq!(read(&f, path), text, "{script}");
            } else if !beside.is_empty() {
                assert_eq!(read(&f, beside), text, "{script}");
                assert!(left(&said).contains(&format!("{beside})")), "{said}");
            }
        }
    }
}

#[test]
fn a_file_the_step_made_is_the_step_s_whatever_was_deleted_for_it() {
    // Mutation: a file told by its number on the disk, which one that was deleted leaves to the next
    // that is made: the command's own is then left, and a person's under it is not put back.
    for script in [
        "rm ignored.txt\necho theirs > made.new\nmv made.new notes",
        "rm ignored.txt\necho theirs > made.new\nmv made.new lib.rs",
        "rm ignored.txt\necho made > made/new.md",
        "rm notes\nmkdir notes\necho made > notes/ignored.txt",
        "rm notes\ngit init -q notes",
        "rm lib.rs\ngit init -q lib.rs\necho made > lib.rs/x",
        // a name more of a file that keeps its own is no file more
        "ln -f ignored.txt notes",
        "ln ignored.txt made/new.md",
        // and one that is put back in any case may go
        "mv notes made/new.md",
        "mv lib.rs made/new.md",
    ] {
        let (f, plan) = planned(&format!("{script}\nexit 3\n"));
        put(&f, "notes", NOTES);
        put(&f, "ignored.txt", "a token\n");
        let before = stood(&f);
        let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
        assert!(!said.contains("not all of the tree"), "{script}: {said}");
        // what git ignored is not put back where the command deleted it
        put(&f, "ignored.txt", "a token\n");
        assert_eq!(stood(&f), before, "{script}");
    }
}

#[test]
fn a_repository_the_command_moved_onto_a_tracked_file_is_whole() {
    // Mutation: git asked to write the file wherever a repository lies, as if it were a submodule,
    // which deletes one that is none.
    for end in ["exit 3\n", "sh make.sh\n"] {
        let (f, plan) = planned(&format!("rm lib.rs\nmv vendor lib.rs\n{end}"));
        put(&f, "vendor/work.txt", "not committed\n");
        crate::testing::init_repo(&f.root().join("vendor"));
        let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
        assert_eq!(read(&f, "lib.rs/work.txt"), "not committed\n", "{said}");
        assert!(f.root().join("lib.rs/.git/HEAD").exists());
        assert!(left(&said).contains("lib.rs ("), "{said}");
    }
}

#[test]
fn a_file_that_was_there_before_and_is_new_to_git_refuses_a_bump_that_ends_well() {
    // Mutation: whatever git lists as new after the command committed, and a token it had ignored is
    // on the remote with the bump.
    for moves in [
        "mv ignored.txt moved.txt",
        "mv private visible",
        "mv private/token token.txt\ngit add token.txt",
        // one name of two is no loss, and as much published
        "mv private/one key.txt",
        "ln ignored.txt second.txt",
    ] {
        let f = commanded(&format!("sh make.sh\n{moves}\n"));
        put(&f, ".git/info/exclude", "private/\n");
        for path in ["ignored.txt", "private/token"] {
            put(&f, path, "a token\n");
        }
        let pair = ["one", "two"].map(|name| f.root().join("private").join(name));
        std::fs::write(&pair[0], "a token\n").unwrap();
        std::fs::hard_link(&pair[0], &pair[1]).unwrap();
        // one the command writes again under its own name is moved the same
        let tip = f.git(&["rev-parse", "dev"]);
        let said = refused(&f);
        assert!(
            said.contains("ended well") && said.contains("was there before under another name"),
            "{moves}: {said}"
        );
        assert_eq!(
            f.git(&["rev-parse", "dev", "origin/dev"]),
            format!("{tip}\n{tip}")
        );
    }
    // the controls: one moved over a file git tracks is the change of that, a copy is a new
    // file, and what git listed before is no secret of anybody's
    let f = commanded("sh make.sh\nmv ignored.txt lib.rs\ncp -p private/page page.md\n");
    put(&f, ".git/info/exclude", "private/\n");
    put(&f, "private/page", "a page\n");
    put(&f, "ignored.txt", "// built\n");
    let done = patch(&f, &Updating::new(), false).unwrap().unwrap();
    let held = |path: &str| f.git(&["show", &format!("{}:{path}", done.bump_sha)]);
    assert!(held("lib.rs").starts_with('/') && held("page.md") == "a page");
    let (f, plan) = planned("sh make.sh\nmv mylink newlink\nmv notes notes.md\n");
    symlink("over/there", f.root().join("mylink")).unwrap();
    put(&f, "notes", NOTES);
    let bump = stepped(&f, &plan, &[]).unwrap();
    let held = |path: &str| f.git(&["show", &format!("{bump}:{path}")]);
    assert_eq!(held("newlink"), "over/there");
    assert_eq!(held("notes.md"), "mine");
}

/// The fixture crate with each of `tracked` committed in it, whose command is `script`, refused at
/// its end, and the plan of its bump. It ignores `private` and any name that starts so.
pub(super) fn tracking(script: &str, tracked: &[&str]) -> (Fixture, Plan) {
    let (f, _) = planned("");
    put(&f, "broken.sh", &format!("{script}\nexit 3\n"));
    for path in tracked {
        put(&f, path, "tracked\n");
    }
    land(&f);
    let plan = patch(&f, &Updating::new(), true).unwrap().unwrap_err();
    put(&f, ".git/info/exclude", "private*\n");
    (f, plan)
}

#[test]
fn git_is_not_asked_to_write_below_a_file_that_was_there_before() {
    // Mutation: a tracked file asked for whose directory could not be made again, for which git takes
    // away what lies there; the token is then nowhere, and the refusal says where it is.
    for (script, at, named, back) in [
        (
            "rm -r d\nmv ignored.txt d",
            "d",
            &["d/a (", "d/e/a ("][..],
            None,
        ),
        (
            "rm -r d/e\nmv ignored.txt d/e",
            "d/e",
            &["d/e/a ("],
            Some("d/a"),
        ),
        ("rm -r d\nmv private d", "d/e", &["d/e/a ("], Some("d/a")),
        (
            "rm -r d\nmv private-link d",
            "d",
            &["d/a (", "d/e/a ("],
            None,
        ),
    ] {
        let (f, plan) = tracking(script, &["d/a", "d/e/a"]);
        for path in ["ignored.txt", "private/e"] {
            put(&f, path, "a token\n");
            set_mode(&f, path, 0o600);
        }
        symlink("nowhere", f.root().join("private-link")).unwrap();
        let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
        let left = left(&said);
        if script.contains("link") {
            let to = std::fs::read_link(f.root().join(at)).unwrap();
            assert_eq!(to, Path::new("nowhere"), "{said}");
        } else {
            assert_eq!(read(&f, at), "a token\n", "{script}: {said}");
            assert_eq!(mode(&f, at), 0o600, "{script}");
        }
        for path in named {
            assert!(left.contains(path), "{script}: {said}");
        }
        // what stays is named once, whichever step came upon it
        let said_of = left.matches(&format!("{at} (it was there before")).count();
        assert_eq!(said_of, 1, "{script}: {said}");
        if let Some(back) = back {
            assert_eq!(read(&f, back), "tracked\n", "{script}");
        }
    }
}

#[test]
fn nothing_is_put_back_through_a_link_that_was_there_before() {
    // Mutation: what lay in a directory written to where a link in its place leads, over another file
    // of the person's or outside the repository; or a directory made there, or given a mode.
    let apart = tempfile::tempdir().unwrap();
    for inside in [true, false] {
        let (f, plan) = tracking("rm -r k d\nmv private-k k\nmv private-d d\n", &[
            "d/e/a", "d/in/a", "d/shut/a", "k/gone",
        ]);
        let other = if inside { f.root().join("other") } else { apart.path().to_path_buf() };
        // each of a directory has another mode than the one it would be taken for
        let modes = [("in", 0o700, 0o755), ("shut", 0o755, 0o700)];
        for (name, theirs, was) in modes {
            std::fs::create_dir_all(other.join(name)).unwrap();
            let theirs = Permissions::from_mode(theirs);
            std::fs::set_permissions(other.join(name), theirs).unwrap();
            set_mode(&f, &format!("d/{name}"), was);
        }
        // one the person had deleted, which is not there again for lying where the link leads
        std::fs::remove_file(f.root().join("k/gone")).unwrap();
        for name in ["notes", "in/kept", "deep", "gone"] {
            std::fs::write(other.join(name), "theirs\n").unwrap();
        }
        std::fs::hard_link(other.join("notes"), other.join("again")).unwrap();
        for path in ["k/notes", "k/in/notes"] {
            put(&f, path, NOTES);
        }
        for link in ["private-k", "private-d"] {
            symlink(&other, f.root().join(link)).unwrap();
        }
        let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
        let mut there: Vec<String> = std::fs::read_dir(&other)
            .unwrap()
            .map(|one| one.unwrap().file_name().into_string().unwrap())
            .collect();
        there.sort();
        assert_eq!(
            there,
            ["again", "deep", "gone", "in", "notes", "shut"],
            "{said}"
        );
        for name in ["notes", "again", "in/kept"] {
            let text = std::fs::read_to_string(other.join(name)).unwrap();
            assert_eq!(text, "theirs\n", "{name}: {said}");
        }
        for (name, theirs, _) in modes {
            let open = std::fs::metadata(other.join(name)).unwrap().permissions();
            assert_eq!(open.mode() & 0o777, theirs, "{name}: {said}");
        }
        assert!(!left(&said).contains("k/gone"), "{said}");
        // each text that was held is beside, in the clone
        for name in ["notes.was", "notes.was.was"] {
            assert_eq!(read(&f, name), NOTES, "{said}");
        }
        for path in ["k/notes (", "k/in/notes (", "d/e/a (", "d/in/a ("] {
            assert!(left(&said).contains(path), "{path}: {said}");
        }
    }
}

#[test]
fn a_directory_that_holds_every_name_of_a_file_is_not_taken_away() {
    // Mutation: a file with two names passed over in a directory as it is by itself, though both of
    // them are in there and go with it, with nothing said.
    let (f, plan) = tracking("rm notes\nmv private notes", &[]);
    put(&f, "notes", NOTES);
    put(&f, "private/private-a", "a token\n");
    std::fs::hard_link(
        f.root().join("private/private-a"),
        f.root().join("private/private-b"),
    )
    .unwrap();
    let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
    for path in ["notes/private-a", "notes/private-b"] {
        assert_eq!(read(&f, path), "a token\n", "{said}");
    }
    assert_eq!(read(&f, "notes.was"), NOTES);
    assert!(
        left(&said).contains("notes (a directory is there"),
        "{said}"
    );
    // what the step wrote beside is no file of the person's that was moved
    assert!(!said.contains("notes.was (it was there before"), "{said}");
}

#[test]
fn a_directory_that_was_there_before_is_opened_to_nobody_by_where_it_lies() {
    // Mutation: the mode of the directory that was there given to one of the person's that lies in its
    // place, by which what is in it is anybody's to read; or that one's kept, by which what is put
    // back in it is.
    for (theirs, was, is) in [(0o700, 0o755, 0o700), (0o755, 0o700, 0o700), (0o750, 0o705, 0o700)] {
        let (f, plan) = tracking("rm -r d\nmv private d", &["d/a"]);
        put(&f, "private/page", "a page\n");
        put(&f, "d/notes", NOTES);
        set_mode(&f, "private", theirs);
        set_mode(&f, "d", was);
        let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
        assert_eq!(mode(&f, "d"), is, "{theirs:o} {was:o}: {said}");
        assert_eq!(read(&f, "d/page"), "a page\n");
        assert_eq!(read(&f, "d/notes"), NOTES);
        assert_eq!(read(&f, "d/a"), "tracked\n");
        assert_eq!(left(&said).contains("d (a directory"), is != was, "{said}");
    }
}

#[test]
fn what_is_put_back_nowhere_is_not_taken_away_where_it_was_moved_to() {
    // Mutation: every file the step holds taken for one whose loss is no loss. A link is not made
    // again, and a name can be too long for another beside it.
    let long = "n".repeat(253);
    let (f, plan) = tracking(
        &format!("mv mylink newlink\nmv {long} moved.txt\nmv ignored.txt {long}"),
        &[],
    );
    symlink("over/there", f.root().join("mylink")).unwrap();
    put(&f, &long, NOTES);
    put(&f, "ignored.txt", "a token\n");
    let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
    let to = std::fs::read_link(f.root().join("newlink")).unwrap();
    assert_eq!(to, Path::new("over/there"), "{said}");
    assert_eq!(read(&f, "moved.txt"), NOTES, "{said}");
    assert_eq!(read(&f, &long), "a token\n");
    for path in ["mylink (it was a link to over/there)", "newlink (", "moved.txt ("] {
        assert!(left(&said).contains(path), "{path}: {said}");
    }
}

#[test]
fn what_is_put_back_nowhere_stays_in_a_directory_in_the_place_of_a_file() {
    // Mutation: the held files put back by their names, by which the directory goes, with what is in
    // it, before it is known that this is put back nowhere.
    let long = "n".repeat(253);
    let (f, plan) = tracking(
        &format!("rm a.txt\nmkdir a.txt\nmv mylink {long} a.txt\nmv ignored.txt {long}"),
        &[],
    );
    symlink("over/there", f.root().join("mylink")).unwrap();
    for path in ["a.txt", &long] {
        put(&f, path, NOTES);
    }
    put(&f, "ignored.txt", "a token\n");
    let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
    let to = std::fs::read_link(f.root().join("a.txt/mylink")).unwrap();
    assert_eq!(to, Path::new("over/there"), "{said}");
    assert_eq!(read(&f, &format!("a.txt/{long}")), NOTES, "{said}");
    assert_eq!(read(&f, "a.txt.was"), NOTES, "{said}");
    assert!(
        left(&said).contains("a.txt (a directory is there"),
        "{said}"
    );
}

#[test]
fn a_link_that_leads_elsewhere_after_the_command_is_named() {
    // Mutation: a link taken for the one that was there, which git says of it too: it is new to git
    // before and after, wherever it leads.
    let (f, plan) = tracking("ln -sfn elsewhere mylink", &[]);
    symlink("over/there", f.root().join("mylink")).unwrap();
    let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
    assert!(
        left(&said).contains("mylink (it was a link to over/there)"),
        "{said}"
    );
    // the control: one made again to lead to the same is as it was
    let (f, plan) = tracking("rm mylink\nln -s over/there mylink", &[]);
    symlink("over/there", f.root().join("mylink")).unwrap();
    let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
    assert!(!said.contains("not all of the tree"), "{said}");
}

#[test]
fn a_file_with_two_names_is_one_file_still_after_a_refusal() {
    // Mutation: a file made anew under one of its names, by which the two come apart.
    let (f, plan) = tracking("echo theirs > a.txt", &[]);
    put(&f, "a.txt", NOTES);
    std::fs::hard_link(f.root().join("a.txt"), f.root().join("b.txt")).unwrap();
    let before = stood(&f);
    let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
    assert!(!said.contains("not all of the tree"), "{said}");
    assert_eq!(stood(&f), before);
    let which = |path: &str| std::fs::metadata(f.root().join(path)).unwrap().ino();
    assert_eq!(which("a.txt"), which("b.txt"));
}

#[test]
fn a_text_written_beside_is_as_private_as_the_file_it_was_in() {
    // Mutation: the file beside made as any; or a name that is taken ending it, by which the text is
    // nowhere.
    let (f, plan) = tracking("mv ignored.txt notes", &[]);
    put(&f, "ignored.txt", "a token\n");
    put(&f, "notes", NOTES);
    set_mode(&f, "notes", 0o600);
    put(&f, "notes.was", "older\n");
    put(&f, "notes.was.was/in", "older\n");
    let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
    assert_eq!(read(&f, "notes.was.was.was"), NOTES, "{said}");
    assert_eq!(mode(&f, "notes.was.was.was"), 0o600);
    assert_eq!(read(&f, "notes.was"), "older\n");
}

#[test]
fn a_text_written_beside_is_not_written_over_by_a_tracked_file_of_that_name() {
    // Mutation: git asked for a tracked file the command deleted, over the text that went to its name.
    let (f, plan) = tracking("rm notes.was\nmv ignored.txt notes", &["notes.was"]);
    put(&f, "ignored.txt", "a token\n");
    put(&f, "notes", NOTES);
    let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
    assert_eq!(read(&f, "notes.was"), NOTES, "{said}");
    assert!(
        left(&said).contains("notes.was (it holds the text"),
        "{said}"
    );
}

#[test]
fn a_submodule_the_command_made_again_is_left_as_it_is() {
    // Mutation: a submodule at another commit cleared as a directory in the place of a file is, where
    // nothing in it was there before.
    let (f, _) = planned("");
    let sub = f.root().join("sub");
    std::fs::create_dir(&sub).unwrap();
    for args in [
        &["init", "--quiet"][..],
        &["config", "user.email", "t@t"],
        &["config", "user.name", "t"],
        &["config", "commit.gpgsign", "false"],
        &["commit", "--quiet", "--allow-empty", "-m", "chore: first"],
    ] {
        crate::testing::git(&sub, args);
    }
    put(
        &f,
        "broken.sh",
        "mv sub made/old\ngit clone -q --no-hardlinks made/old sub\ngit -C sub -c user.name=t -c user.email=t@t -c commit.gpgsign=false commit -q --allow-empty -m 'chore: on'\nrm -rf made/old\nexit 3\n",
    );
    land(&f);
    let plan = patch(&f, &Updating::new(), true).unwrap().unwrap_err();
    let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
    assert!(left(&said).contains("sub (it was at "), "{said}");
    let on = crate::testing::git(&sub, &["log", "-1", "--format=%s"]);
    assert_eq!(on, "chore: on");
}
