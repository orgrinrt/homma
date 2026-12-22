use super::*;

fn read(text: &str) -> Result<CommitTexts, String> {
    toml::from_str(text).map_err(|e| e.to_string())
}

fn row(text: &str) -> CommitRow {
    read(&format!("[[rows]]\n{text}")).unwrap().rows.remove(0)
}

#[test]
fn a_subject_row_is_broken_by_a_subject_that_does_not_match_and_by_no_merge() {
    // Mutation: the match negated, the message read for the subject, or a merge read as any other.
    let r = row("subject = '^(feat|fix): [a-z]'\nwhy = \"a type first\"\n");
    assert!(!r.is_broken_by("feat: x", "feat: x", false));
    assert!(r.is_broken_by("Feat x", "Feat x\n\nfix: y", false));
    assert!(!r.is_broken_by("Merge branch 'x'", "Merge branch 'x'", true));
}

#[test]
fn a_refusing_row_reads_every_line_of_a_message_a_merge_s_too() {
    // Mutation: the subject alone read, a merge passed over, or `^` and `$` read over the whole text.
    let r = row("refuses = '^badger$'\nwhy = \"names the sett\"\n");
    assert!(!r.is_broken_by("fix: x", "fix: x\n\na badger", false));
    for merge in [false, true] {
        assert!(r.is_broken_by("fix: x", "fix: x\n\nbadger\nmore", merge));
    }
}

#[test]
fn a_row_is_for_the_repositories_it_names_and_for_every_one_where_it_names_none() {
    // Mutation: `repos` read and never asked, or an absent one read as none.
    let one = row("refuses = 'x'\nwhy = \"w\"\nrepos = [\"a\", \"b\"]\n");
    assert!(one.is_for("a") && one.is_for("b") && !one.is_for("c"));
    assert!(row("refuses = 'x'\nwhy = \"w\"\n").is_for("c"));
}

#[test]
fn a_row_that_says_or_holds_nothing_is_refused_by_name() {
    // Mutation: any one check taken out of the reading of a row lets its line through.
    for (text, said) in [
        ("why = \"w\"\n", "takes one of `subject` and `refuses`"),
        (
            "subject = 'a'\nrefuses = 'b'\nwhy = \"w\"\n",
            "takes one of `subject` and `refuses`",
        ),
        ("refuses = 'a'\nwhy = \" \"\n", "`why` is blank"),
        ("refuses = '('\nwhy = \"w\"\n", "does not read"),
        ("refuses = 'a*'\nwhy = \"w\"\n", "the empty text matches"),
        ("subject = ''\nwhy = \"w\"\n", "the empty text matches"),
        (
            "refuses = 'a'\nwhy = \"w\"\nrepos = []\n",
            "an empty `repos`",
        ),
        (
            "refuses = 'a'\nwhy = \"w\"\nrepo = \"x\"\n",
            "unknown field",
        ),
        ("refuses = 'a'\n", "missing field `why`"),
    ] {
        let e = read(&format!("[[rows]]\n{text}")).unwrap_err();
        assert!(e.contains(said), "{text}: {e}");
    }
    assert!(read("row = []\n").is_err());
}

#[test]
fn a_kept_commit_is_a_whole_id() {
    // Mutation: the length or the digits unread, so a prefix or a branch's name is taken.
    let sha1 = "0123456789abcdef0123456789abcdef01234567";
    let sha256 = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    let kept = read(&format!("kept = [\"{sha1}\", \"{sha256}\"]\n"))
        .unwrap()
        .kept;
    assert_eq!(kept.iter().map(CommitId::as_str).collect::<Vec<_>>(), [
        sha1, sha256
    ]);
    for bad in ["", "0123456", "main", &sha1.to_uppercase(), &sha1.replace('f', "g")] {
        let e = read(&format!("kept = [\"{bad}\"]\n")).unwrap_err();
        assert!(e.contains("no whole commit id"), "{bad}: {e}");
    }
}

#[test]
fn a_table_reads_back_as_it_was_written() {
    // Mutation: a row written out by its compiled pattern, or its `repos` dropped.
    let text = "[[rows]]\nsubject = \"^feat\"\nwhy = \"w\"\nrepos = [\"a\"]\n";
    let first = read(text).unwrap();
    let again = read(&toml::to_string(&first).unwrap()).unwrap();
    assert_eq!(first, again);
    assert_eq!(read("").unwrap(), CommitTexts::default());
}
