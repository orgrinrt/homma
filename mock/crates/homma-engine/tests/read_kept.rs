//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What `homma read` keeps of a file, and where: with the content for bytes that are committed, in the
//! clone for any other.
#![cfg(unix)]

mod support;

use std::fs;
use std::os::unix::fs::symlink;

use support::git_in;
use support::reading::{Space, entries_at, repository, text_of};

// Mutation that fails it: a key that holds the name, or one that does not hold the bytes.
#[test]
fn the_same_bytes_are_read_by_a_model_once_and_other_bytes_again() {
    let space = Space::new();
    let text = text_of(6000);
    space.holds("long.md", &text);
    space.read(&["long.md"]);
    assert_eq!(space.entries().len(), 1);
    let again = space.read(&["long.md"]);
    assert!(
        again.err.contains("an abstract, kept, of 6000 bytes"),
        "{again:?}"
    );
    space.holds("other name.txt", &text);
    space.read(&["other name.txt"]);
    assert_eq!(space.calls().len(), 1);
    space.holds("long.md", &text_of(6001));
    space.read(&["long.md"]);
    assert_eq!(space.calls().len(), 2);
}

// Mutation that fails it: an entry kept where the content does not carry it.
#[test]
fn a_clone_the_content_was_carried_to_asks_no_model() {
    let space = Space::new();
    space.holds("long.md", &text_of(6000));
    let first = space.read(&["long.md"]);
    space.commit("what was made");
    let second = space.aside("second");
    git_in(&space.root, &["clone", "-q", ".", second.to_str().unwrap()]);
    let said = space.run(&second, &["read", "long.md"]);
    assert_eq!(said.out, first.out);
    assert_eq!(space.calls().len(), 1);
    assert!(!second.join(".git/homma/read").exists());
}

// Mutation that fails it: a key without the model, under which one model's words are printed as
// another's.
#[test]
fn another_model_reads_the_file_again() {
    let space = Space::new();
    space.holds("long.md", &text_of(6000));
    space.read(&["long.md"]);
    let manifest = fs::read_to_string(space.root.join("homma.toml")).unwrap();
    space.holds(
        "homma.toml",
        &manifest.replace("enabled = true", "enabled = true\nmodel = \"another\""),
    );
    space.read(&["long.md"]);
    assert_eq!(space.calls().len(), 2);
}

// Mutation that fails it: git asked whether the path is tracked, which it says of an edited file, of
// one only staged and of a link whatever it leads to.
#[test]
fn what_is_not_committed_leaves_nothing_with_the_content() {
    let space = Space::new();
    let text = text_of(6000);
    space.holds("edited.md", &text);
    space.write("edited.md", &format!("a note\n{text}"));
    space.write("private/ignored.md", &format!("ignored\n{text}"));
    space.write("new.md", &format!("new\n{text}"));
    space.write("staged.md", &format!("staged\n{text}"));
    git_in(&space.root, &["add", "staged.md"]);
    let outside = space.aside("outside.md");
    fs::write(&outside, format!("outside\n{text}")).unwrap();
    symlink(&outside, space.root.join("link.md")).unwrap();
    symlink("private/ignored.md", space.root.join("within.md")).unwrap();
    git_in(&space.root, &["add", "link.md", "within.md"]);
    git_in(&space.root, &[
        "commit",
        "-qm",
        "links",
        "--",
        "link.md",
        "within.md",
    ]);

    let mut made = 0;
    for path in [
        "edited.md",
        "private/ignored.md",
        "new.md",
        "staged.md",
        outside.to_str().unwrap(),
    ] {
        let said = space.read(&[path]);
        assert!(
            said.out.starts_with("> A list of lines."),
            "{path}: {said:?}"
        );
        made += 1;
        assert_eq!(space.calls().len(), made, "{path}");
        space.read(&[path]);
        assert_eq!(space.calls().len(), made, "{path} again");
        assert!(!space.root.join(".data").exists(), "{path}");
    }
    for link in ["link.md", "within.md"] {
        let said = space.read(&[link]);
        assert!(
            said.out.starts_with("> A list of lines."),
            "{link}: {said:?}"
        );
        assert!(!space.root.join(".data").exists(), "{link}");
    }
    assert_eq!(space.calls().len(), made);
}

// Mutation that fails it: an entry of the clone printed and left there.
#[test]
fn an_entry_of_the_clone_goes_to_the_content_once_its_file_is_committed() {
    let space = Space::new();
    space.write("new.md", &text_of(6000));
    space.read(&["new.md"]);
    assert!(space.entries().is_empty());
    git_in(&space.root, &["add", "new.md"]);
    git_in(&space.root, &["commit", "-qm", "new"]);
    space.read(&["new.md"]);
    assert_eq!((space.calls().len(), space.entries().len()), (1, 1));
}

// Mutation that fails it: a member's file kept with the content whatever the manifest says.
#[test]
fn a_member_s_file_is_kept_with_the_content_only_where_the_manifest_says_so() {
    for (more, kept) in [
        ("\n[read]\nwhole_bytes = 5000\n", 0),
        ("\n[read]\nwhole_bytes = 5000\nmembers = true\n", 1),
    ] {
        let space = Space::with(more);
        let member = space.root.join("notch");
        repository(&member);
        fs::write(member.join("long.md"), text_of(6000)).unwrap();
        git_in(&member, &["add", "."]);
        git_in(&member, &["commit", "-qm", "first"]);
        space.read(&["notch/long.md"]);
        space.read(&["notch/long.md"]);
        assert_eq!(space.calls().len(), 1, "{more}");
        assert_eq!(space.entries().len(), kept, "{more}");
        assert!(entries_at(&member).is_empty());
    }
}

// Mutation that fails it: the entry written last read, or one taken whose text is not its own.
#[test]
fn of_two_texts_the_first_by_name_is_read_and_one_not_of_its_digest_is_none() {
    let space = Space::new();
    space.holds("long.md", &text_of(6000));
    let said = space.read(&["long.md"]);
    let name = space.entries().remove(0);
    let store = space.root.join(".data/summaries");
    let (key, _) = name.rsplit_once('-').unwrap();

    // One that sorts first and holds half of what its name says.
    fs::write(store.join(format!("{key}-0000000000000000.md")), "half").unwrap();
    assert_eq!(space.read(&["long.md"]).out, said.out);
    assert_eq!(space.calls().len(), 1);

    // The text another clone made of the same bytes, by the engine itself.
    let other = Space::new();
    other.answers(
        "abstract",
        "Another.\n- line 3: the third line\nHolds: whole",
    );
    fs::copy(space.root.join("homma.toml"), other.root.join("homma.toml")).unwrap();
    fs::write(
        space.aside("abstract.json"),
        fs::read(other.aside("abstract.json")).unwrap(),
    )
    .unwrap();
    other.holds("long.md", &text_of(6000));
    let theirs = other.read(&["long.md"]);
    let their_name = other.entries().remove(0);
    assert_ne!(their_name, name);
    fs::copy(
        other.root.join(".data/summaries").join(&their_name),
        store.join(&their_name),
    )
    .unwrap();
    let first = if their_name < name { &theirs.out } else { &said.out };
    assert_eq!(&space.read(&["long.md"]).out, first);
    assert!(store.join(&name).exists() && store.join(&their_name).exists());
}

// Mutation that fails it: the switch of the pass asked before what is kept.
#[test]
fn what_is_kept_is_printed_with_the_pass_off() {
    let space = Space::new();
    space.holds("long.md", &text_of(6000));
    let made = space.read(&["long.md"]);
    let manifest = fs::read_to_string(space.root.join("homma.toml")).unwrap();
    space.holds(
        "homma.toml",
        &manifest.replace("enabled = true", "enabled = false"),
    );
    let kept = space.read(&["long.md"]);
    assert_eq!(kept.out, made.out);
    assert!(kept.err.contains("an abstract, kept,"), "{kept:?}");
}

// Mutation that fails it: a read that fails, or says nothing, where what was made cannot be kept.
#[test]
fn a_store_that_cannot_be_written_fails_no_read() {
    let space = Space::new();
    space.holds("long.md", &text_of(6000));
    fs::write(space.root.join(".data"), "a file where the store goes").unwrap();
    let said = space.read(&["long.md"]);
    assert!(said.out.starts_with("> A list of lines."), "{said:?}");
    assert_eq!(said.code, Some(0));
    assert!(
        said.err.contains("homma: the abstract is not kept: "),
        "{said:?}"
    );

    let bare = Space::new();
    bare.holds("long.md", &text_of(6000));
    fs::remove_dir_all(bare.root.join(".git")).unwrap();
    let said = bare.read(&["long.md"]);
    assert!(said.out.starts_with("> A list of lines."), "{said:?}");
    assert_eq!(said.code, Some(0));
    assert!(
        said.err.contains("homma: the abstract is not kept: "),
        "{said:?}"
    );
    assert!(!bare.root.join(".data").exists());
}

// Mutation that fails it: the path asked about as it was written, whose own bytes in the repository are
// where the link leads and not the file's.
#[test]
fn a_link_to_a_committed_file_is_kept_as_the_file_is() {
    let space = Space::new();
    space.write("real/long.md", &text_of(6000));
    symlink("real/long.md", space.root.join("alias.md")).unwrap();
    space.commit("a file and a link to it");
    space.read(&["alias.md"]);
    assert_eq!((space.calls().len(), space.entries().len()), (1, 1));
}

// Mutation that fails it: the top of a tree taken as the repository, a file above the root taken as in
// it, or a file a filter of git's writes another way taken as the bytes it holds.
#[test]
fn another_repository_s_file_another_tree_s_and_a_filtered_one_stay_out_of_the_content() {
    let text = text_of(6000);
    let space = Space::with("\n[read]\nwhole_bytes = 5000\nmembers = true\n");

    // a repository inside a directory, which is no member
    let nested = space.root.join("private/nested");
    repository(&nested);
    fs::write(nested.join("long.md"), format!("nested\n{text}")).unwrap();
    git_in(&nested, &["add", "."]);
    git_in(&nested, &["commit", "-qm", "first"]);

    // a linked worktree of the workspace's own repository
    git_in(&space.root, &[
        "worktree",
        "add",
        "-q",
        "private/tree",
        "-b",
        "other",
    ]);
    let tree = space.root.join("private/tree");
    fs::write(tree.join("long.md"), format!("tree\n{text}")).unwrap();
    git_in(&tree, &["add", "."]);
    git_in(&tree, &["commit", "-qm", "of the tree"]);

    // one whose bytes git holds with other endings of its lines
    space.write(".gitattributes", "*.md text\n");
    space.holds("crlf.md", &text.replace('\n', "\r\n"));

    // a repository beside the workspace whose name differs by a newline alone
    let beside = space.aside("space\n");
    repository(&beside);
    fs::write(beside.join("long.md"), format!("beside\n{text}")).unwrap();
    git_in(&beside, &["add", "."]);
    git_in(&beside, &["commit", "-qm", "first"]);

    let beside = beside.join("long.md");
    for path in [
        "private/nested/long.md",
        "private/tree/long.md",
        "crlf.md",
        beside.to_str().unwrap(),
    ] {
        let said = space.read(&[path]);
        assert!(
            said.out.starts_with("> A list of lines."),
            "{path:?}: {said:?}"
        );
        assert!(space.entries().is_empty(), "{path:?}");
    }
}

// Mutation that fails it: the repository the root is in taken for the root.
#[test]
fn a_file_above_the_root_in_the_root_s_own_repository_is_outside() {
    let space = Space::new();
    let within = space.root.join("within");
    fs::create_dir(&within).unwrap();
    fs::copy(space.root.join("homma.toml"), within.join("homma.toml")).unwrap();
    fs::write(within.join("below.md"), text_of(6001)).unwrap();
    space.holds("above.md", &text_of(6000));
    space.run(&within, &["read", "../above.md"]);
    assert!(entries_at(&within).is_empty());
    space.run(&within, &["read", "below.md"]);
    assert_eq!(entries_at(&within).len(), 1);
    assert_eq!(space.calls().len(), 2);
}

// Mutation that fails it: git asked of the link and not of what it leads to.
#[test]
fn a_committed_link_to_a_file_that_is_not_leaves_nothing_with_the_content() {
    let space = Space::new();
    let text = text_of(6000);
    space.holds("edited.md", &text);
    for (link, to) in [("a.md", "edited.md"), ("b.md", "new.md"), ("c.md", "staged.md")] {
        symlink(to, space.root.join(link)).unwrap();
    }
    space.commit("links");
    for name in ["edited.md", "new.md", "staged.md"] {
        space.write(name, &format!("{name}\n{text}"));
    }
    git_in(&space.root, &["add", "staged.md"]);
    for link in ["a.md", "b.md", "c.md"] {
        space.read(&[link]);
        assert!(!space.root.join(".data").exists(), "{link}");
    }
    assert_eq!(space.calls().len(), 3);
}

// Mutation that fails it: the content written by where the root is no repository, since a member's
// file is committed in its own.
#[test]
fn a_root_in_no_repository_keeps_no_member_s_file() {
    let space = Space::with("\n[read]\nwhole_bytes = 5000\nmembers = true\n");
    let member = space.root.join("notch");
    repository(&member);
    fs::write(member.join("long.md"), text_of(6000)).unwrap();
    git_in(&member, &["add", "."]);
    git_in(&member, &["commit", "-qm", "first"]);
    fs::remove_dir_all(space.root.join(".git")).unwrap();
    let said = space.read(&["notch/long.md"]);
    assert!(said.out.starts_with("> A list of lines."), "{said:?}");
    assert!(
        said.err.contains("homma: the abstract is not kept: "),
        "{said:?}"
    );
    assert!(!space.root.join(".data").exists());
}

// Mutation that fails it: the places homma never writes asked for before what is kept is.
#[test]
fn with_no_home_a_long_file_is_read_and_a_kept_one_too() {
    let space = Space::new();
    space.holds("long.md", &text_of(6000));
    let homeless = || {
        let out = support::bin()
            .current_dir(&space.root)
            .env_remove("HOME")
            .args(["read", "long.md"])
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8(out.stdout).unwrap(),
            String::from_utf8(out.stderr).unwrap(),
        )
    };
    let (code, out, err) = homeless();
    assert_eq!(code, Some(0), "{err}");
    assert!(out.starts_with("> A list of lines."), "{out}");
    assert!(err.contains("homma: the abstract is not kept: "), "{err}");
    space.read(&["long.md"]);
    let (code, _, err) = homeless();
    assert_eq!(code, Some(0));
    assert!(err.contains("an abstract, kept,"), "{err}");
}

// Mutation that fails it: a run that lost the race for one entry saying that nothing is kept.
#[test]
fn runs_at_once_over_one_file_each_answer_and_none_says_it_is_not_kept() {
    let space = Space::new();
    for round in 1 ..= 12 {
        space.holds("long.md", &text_of(6000 + round));
        let said: Vec<_> = std::thread::scope(|scope| {
            let runs: Vec<_> = (0 .. 12)
                .map(|_| scope.spawn(|| space.read(&["long.md"])))
                .collect();
            runs.into_iter().map(|run| run.join().unwrap()).collect()
        });
        for said in said {
            assert!(said.out.starts_with("> A list of lines."), "{said:?}");
            assert!(!said.err.contains("is not kept"), "{said:?}");
        }
        assert_eq!(space.entries().len(), round);
    }
}

// Mutation that fails it: a kept entry of the content stamped as it is read, which git then reads
// again at every status.
#[test]
fn reading_an_entry_of_the_content_leaves_it_as_it_was() {
    let space = Space::new();
    space.holds("long.md", &text_of(6000));
    space.read(&["long.md"]);
    let entry = space
        .root
        .join(".data/summaries")
        .join(space.entries().remove(0));
    let old = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
    fs::File::options()
        .append(true)
        .open(&entry)
        .unwrap()
        .set_modified(old)
        .unwrap();
    space.read(&["long.md"]);
    assert_eq!(fs::metadata(&entry).unwrap().modified().unwrap(), old);
}

// Mutation that fails it: an entry written with no lock, so a run takes another's unfinished file away.
#[test]
fn a_run_that_keeps_an_entry_waits_while_another_does() {
    let space = Space::new();
    space.holds("long.md", &text_of(6000));
    fs::create_dir_all(space.root.join(".git/homma")).unwrap();
    let lock = fs::File::create(space.root.join(".git/homma/read.lock")).unwrap();
    lock.lock().unwrap();
    std::thread::scope(|scope| {
        let run = scope.spawn(|| space.read(&["long.md"]));
        let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while space.calls().is_empty() && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
        assert!(!run.is_finished() && space.entries().is_empty());
        drop(lock);
        let said = run.join().unwrap();
        assert!(!said.err.contains("is not kept"), "{said:?}");
    });
    assert_eq!(space.entries().len(), 1);
}

// Mutation that fails it: repositories compared by the top of their trees, which is the root's for one
// that has the root for its work tree.
#[test]
fn a_repository_whose_work_tree_is_the_root_leaves_nothing_with_the_content() {
    let space = Space::new();
    let within = space.root.join("private/within");
    repository(&within);
    fs::write(within.join("long.md"), text_of(6000)).unwrap();
    git_in(&within, &[
        "config",
        "core.worktree",
        space.root.to_str().unwrap(),
    ]);
    // The root ignores the directory, and it is the root's own list this repository reads.
    git_in(&within, &["add", "-f", "long.md"]);
    git_in(&within, &["commit", "-qm", "first"]);
    let held = support::git()
        .arg("-C")
        .arg(&within)
        .args(["rev-parse", "--verify", "HEAD:./long.md"])
        .output()
        .unwrap();
    assert!(
        held.status.success(),
        "the file is committed where it stands: {held:?}"
    );
    let said = space.read(&["private/within/long.md"]);
    assert!(said.out.starts_with("> A list of lines."), "{said:?}");
    assert!(space.entries().is_empty());
    space.read(&["private/within/long.md"]);
    assert_eq!(space.calls().len(), 1);
}

// Mutation that fails it: a read that never sweeps, under which the clone's entries stay for good.
#[test]
fn a_read_takes_away_what_the_clone_kept_too_long() {
    let space = Space::new();
    space.write("one.md", &text_of(6000));
    space.write("two.md", &text_of(6001));
    space.read(&["one.md"]);
    let store = space.root.join(".git/homma/read");
    let kept = || {
        let mut names: Vec<_> = fs::read_dir(&store)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        names.sort();
        names
    };
    let old = kept().remove(0);
    let long_ago = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
    fs::File::options()
        .append(true)
        .open(&old)
        .unwrap()
        .set_modified(long_ago)
        .unwrap();
    space.read(&["two.md"]);
    let left = kept();
    assert!(left.len() == 1 && left[0] != old, "{left:?}");
}

// Mutation that fails it: a wait with no bound, under which a stopped run holds every other.
#[test]
fn a_lock_that_is_never_let_go_costs_the_entry_and_not_the_answer() {
    let space = Space::new();
    space.holds("long.md", &text_of(6000));
    fs::create_dir_all(space.root.join(".git/homma")).unwrap();
    let lock = fs::File::create(space.root.join(".git/homma/read.lock")).unwrap();
    lock.lock().unwrap();
    let said = std::thread::scope(|scope| {
        let run = scope.spawn(|| space.read(&["long.md"]));
        let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while !run.is_finished() && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(run.is_finished(), "the run waits on a lock nobody lets go");
        run.join().unwrap()
    });
    assert!(said.out.starts_with("> A list of lines."), "{said:?}");
    assert!(
        said.err.contains("homma: the abstract is not kept: "),
        "{said:?}"
    );
    assert_eq!((said.code, space.entries().len()), (Some(0), 0));
}
