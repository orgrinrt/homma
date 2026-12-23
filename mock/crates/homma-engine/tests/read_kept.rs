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
        assert!(said.out.starts_with("A list of lines."), "{path}: {said:?}");
        made += 1;
        assert_eq!(space.calls().len(), made, "{path}");
        space.read(&[path]);
        assert_eq!(space.calls().len(), made, "{path} again");
        assert!(!space.root.join(".data").exists(), "{path}");
    }
    for link in ["link.md", "within.md"] {
        let said = space.read(&[link]);
        assert!(said.out.starts_with("A list of lines."), "{link}: {said:?}");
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
    assert!(said.out.starts_with("A list of lines."), "{said:?}");
    assert_eq!(said.code, Some(0));
    assert!(
        said.err.contains("homma: the abstract is not kept: "),
        "{said:?}"
    );

    let bare = Space::new();
    bare.holds("long.md", &text_of(6000));
    fs::remove_dir_all(bare.root.join(".git")).unwrap();
    let said = bare.read(&["long.md"]);
    assert!(said.out.starts_with("A list of lines."), "{said:?}");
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
