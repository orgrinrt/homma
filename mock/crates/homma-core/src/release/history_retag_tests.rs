//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The tags a rewrite left behind: which they are, where each belongs, and what one that is moved
//! says and leaves to undo it by.

use super::tests::{TRUNKS, init, rewritten, sh};
use super::*;

#[test]
fn the_tag_is_on_branch_before_the_rewrite() {
    let d = rewritten();
    assert!(orphans(d.path(), TRUNKS).unwrap().is_empty());
}

#[test]
fn after_a_rewrite_the_tag_is_orphaned_and_relocatable() {
    let d = rewritten();
    let before = sh(d.path(), &["rev-list", "-n1", "v0.0.2"]);
    sh(d.path(), &[
        "-c",
        "gc.auto=0",
        "filter-branch",
        "-f",
        "--msg-filter",
        "sed 's/release/shipped/'",
        "--",
        "--all",
    ]);
    let found = orphans(d.path(), TRUNKS).unwrap();
    assert_eq!(found.len(), 1, "the rewrite orphans exactly the one tag");
    let o = &found[0];
    assert!(
        o.recoverable(),
        "no tree match for a tag whose content still exists"
    );
    assert_eq!(o.matched, Matched::Tree);
    let target = retarget(d.path(), o, "2026-11-23T00:00:00Z").unwrap();
    assert!(
        orphans(d.path(), TRUNKS).unwrap().is_empty(),
        "still orphaned"
    );
    let after = sh(d.path(), &["show", "v0.0.2:Cargo.toml"]);
    assert!(after.contains("version = \"0.0.2\""), "{after}");
    assert!(!before.starts_with(&target), "the rewrite is the premise");
    let journal = sh(d.path(), &["rev-parse", "--git-path", JOURNAL]);
    let undo = std::fs::read_to_string(d.path().join(journal)).unwrap();
    assert!(
        undo.starts_with(&format!("git tag -f v0.0.2 {}", &before[.. 9])),
        "{undo}"
    );
}

#[test]
fn a_tag_with_two_matching_commits_is_refused_rather_than_guessed() {
    let o = Orphan {
        tag:        "v1".into(),
        old_sha:    "aaaaaaaaa".into(),
        tree:       "bbbbbbbbb".into(),
        candidates: vec!["ccccccccc".into(), "ddddddddd".into()],
        held_by:    vec![],
        matched:    Matched::Tree,
    };
    let d = init();
    assert!(matches!(
        retarget(d.path(), &o, "now"),
        Err(Refused::Ambiguous(2))
    ));
    let journal = sh(d.path(), &["rev-parse", "--git-path", JOURNAL]);
    assert!(
        !d.path().join(journal).exists(),
        "nothing journalled for a refusal"
    );
}

/// `v0.0.2` of a repository made anew as the tag object that holds `said` as its text, and the
/// orphan that has it moved to where it is.
fn orphan_saying(d: &Path, said: &str) -> Orphan {
    let at = sh(d, &["rev-list", "-n1", "v0.0.2"]);
    let object = format!("object {at}\ntype commit\ntag v0.0.2\ntagger t <t@t> 0 +0000\n\n{said}");
    let write = ["hash-object", "-t", "tag", "-w", "--stdin"];
    let made = git::named(d, &write, &[], Some(&object)).unwrap();
    sh(d, &["update-ref", "refs/tags/v0.0.2", made.stdout.trim()]);
    Orphan {
        tag:        "v0.0.2".into(),
        old_sha:    at[.. 9].into(),
        tree:       "bbbbbbbbb".into(),
        candidates: vec![at[.. 9].into()],
        held_by:    vec![],
        matched:    Matched::Tree,
    }
}

/// The whole text of the tag `v0.0.2`, as its object holds it.
fn text_of_the_tag(d: &Path) -> String {
    let object = git::named(d, &["cat-file", "tag", "v0.0.2"], &[], None).unwrap();
    let (_, said) = object.stdout.split_once("\n\n").unwrap();
    said.to_string()
}

#[test]
fn a_signed_orphan_is_tagged_again_with_its_message_and_not_its_signature() {
    // Mutation: everything the tag holds carried over has the new tag's message end in a signature
    // over another object; or git left to clean it, which takes a heading for a comment.
    let d = rewritten();
    let block = "-----BEGIN PGP SIGNATURE-----\n\nabc\n-----END PGP SIGNATURE-----\n";
    let message = "0.0.2\n\n## feat\n\nWhat it holds.\n";
    let orphan = orphan_saying(d.path(), &format!("{message}{block}"));
    retarget(d.path(), &orphan, "now").unwrap();
    assert_eq!(text_of_the_tag(d.path()), message);
}

#[test]
fn a_moved_tag_keeps_the_white_space_inside_its_message() {
    // Mutation: git left to clean the message, which takes the spaces off the end of a line, a line
    // break in markdown, and makes one blank line of several.
    let d = rewritten();
    let message = "0.0.2  \n\n\n\n## feat\r\n\n  # kept\t\nWhat it holds.";
    let orphan = orphan_saying(d.path(), &format!("{message}  \n\n\n"));
    retarget(d.path(), &orphan, "now").unwrap();
    assert_eq!(text_of_the_tag(d.path()), format!("{message}\n"));
}
