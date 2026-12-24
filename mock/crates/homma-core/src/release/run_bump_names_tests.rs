//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What a refusal asks of each name before it takes it away or writes to it.

use super::again::stepped;
use super::moved::{NOTES, left, tracking};
use super::*;

const TOKEN: &str = "a token of the person's\n";

#[test]
fn the_last_name_of_a_file_stays_where_two_were_moved_over_tracked_files() {
    // Mutation: a file with two names left for git to write over with the rest, in one call that
    // takes both.
    for (script, first, last) in [
        ("mv private/a a.rs\nmv private/b b.rs", "a.rs", "b.rs"),
        (
            "mv private/a s/t/a.rs\nmv private/b s/t/b.rs",
            "s/t/a.rs",
            "s/t/b.rs",
        ),
        ("rm -r cfg\nmv private cfg", "cfg/a", "cfg/b"),
        // a command that ends well, whose bump the manifest then refuses
        (
            "mv private/a a.rs\nmv private/b b.rs\necho broken > Cargo.toml\nexit 0",
            "a.rs",
            "b.rs",
        ),
    ] {
        let (f, plan) = tracking(script, &[
            "a.rs", "b.rs", "s/t/a.rs", "s/t/b.rs", "cfg/a", "cfg/b",
        ]);
        // of another length than the tracked ones: git can be told to compare no more than that and the
        // second a file was written in
        put(&f, "private/a", TOKEN);
        std::fs::hard_link(f.root().join("private/a"), f.root().join("private/b")).unwrap();
        let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
        assert_eq!(read(&f, last), TOKEN, "{script}: {said}");
        assert_eq!(read(&f, first), "tracked\n", "{script}: {said}");
        let named = format!("{last} (it was there before");
        assert!(left(&said).contains(&named), "{script}: {said}");
    }
}

#[test]
fn a_text_written_beside_is_not_written_over_by_a_held_file_of_that_name() {
    // Mutation: a text written beside at the name of a held file, whose place it then has. Where the
    // disk gives that text the number of the held one it was taken for it, which is the disk's to do
    // or not: the test of a held file by its number holds it.
    let (f, plan) = tracking("rm notes.was\nmv ignored.txt notes", &[]);
    put(&f, "ignored.txt", "a token\n");
    put(&f, "notes", NOTES);
    put(&f, "notes.was", "an older text\n");
    let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
    assert_eq!(read(&f, "notes"), "a token\n", "{said}");
    assert_eq!(read(&f, "notes.was"), "an older text\n", "{said}");
    assert_eq!(read(&f, "notes.was.was"), NOTES, "{said}");
    for named in ["notes (", "notes.was.was ("] {
        assert!(left(&said).contains(named), "{named}: {said}");
    }
    assert!(!left(&said).contains("notes.was ("), "{said}");
}
