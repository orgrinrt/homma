//! A row, its text and the message of the tag that holds it, apart from the run that makes them.

use super::*;

const REV: &str = "0123456789abcdef0123456789abcdef01234567";
const SHA: &str = "89abcdef0123456789abcdef0123456789abcdef0123456789abcdef01234567";
const URL: &str =
    "https://forge.test/o/x/releases/download/v1.0.0/tool-v1.0.0-x86_64-unknown-linux-gnu";
const LINUX: &str = "x86_64-unknown-linux-gnu";

fn row(url: Option<&str>) -> Row {
    Row::new("tool_built", LINUX, REV, url, SHA).unwrap()
}

#[cfg(unix)]
#[test]
fn a_row_holds_only_fields_its_kinds_read() {
    // Mutation: any field taken as written, with no kind to read it, passes one of these.
    let refused = |pin_key, target, rev, url, sha: &str| {
        Row::new(pin_key, target, rev, url, sha).unwrap_err()
    };
    assert!(refused("tool_built", LINUX, "abc1234", None, SHA).contains("no full commit"));
    assert!(refused("tool_built", "linux", REV, None, SHA).contains("target"));
    assert!(
        refused("tool_built", LINUX, REV, Some("http://forge.test/f"), SHA).contains("https"),
        "an address that is neither https nor local"
    );
    assert!(refused("tool_built", LINUX, REV, None, "abcd").contains("sha256"));
    assert!(refused("tool built", LINUX, REV, None, SHA).contains("no key a table header holds"));
    assert!(refused("", LINUX, REV, None, SHA).contains("no key a table header holds"));
    // the control: the same fields, each as its kind reads it, are a row
    assert_eq!(row(Some(URL)).url(), Some(URL));
}

#[cfg(unix)]
#[test]
fn a_row_is_a_table_of_its_fields_and_a_row_with_no_url_has_no_such_line() {
    // Mutation: a `url` line written with nothing in it, a field out of order or a header with
    // the key and the target the other way round fails the text.
    assert_eq!(row(Some(URL)).lines(), [
        format!("[tool_built.{LINUX}]"),
        format!("rev = \"{REV}\""),
        format!("url = \"{URL}\""),
        format!("sha256 = \"{SHA}\""),
    ]);
    assert_eq!(row(None).lines(), [
        format!("[tool_built.{LINUX}]"),
        format!("rev = \"{REV}\""),
        format!("sha256 = \"{SHA}\""),
    ]);
}

#[cfg(unix)]
#[test]
fn the_rows_text_is_each_rows_lines_in_order_and_the_message_is_the_name_then_the_rows() {
    // Mutation: rows reordered, a message that drops the name or the blank line after it, or one
    // that has a blank line where there are no rows fails here.
    let rows = [row(Some(URL)), row(None)];
    let text = text(&rows);
    assert_eq!(
        text,
        format!(
            "[tool_built.{LINUX}]\nrev = \"{REV}\"\nurl = \"{URL}\"\nsha256 = \"{SHA}\"\n\
             [tool_built.{LINUX}]\nrev = \"{REV}\"\nsha256 = \"{SHA}\"\n"
        )
    );
    assert_eq!(message("v1.0.0", &rows), format!("v1.0.0\n\n{text}"));
    assert_eq!(message("v1.0.0", &[]), "v1.0.0");
    assert_eq!(super::text(&[]), "");
}

#[cfg(unix)]
#[test]
fn a_header_is_the_key_the_manifest_store_writes_for_the_row_and_a_key_it_would_quote_is_refused() {
    // Mutation: a header spelt by hand with a dotted target bare, or with every target quoted,
    // fails the two spellings; a key check that lets a segment through that the store would quote
    // fails the refusals.
    let header = |target: &str| {
        Row::new("tool_built", target, REV, None, SHA)
            .unwrap()
            .lines()
            .remove(0)
    };
    assert_eq!(header(LINUX), format!("[tool_built.{LINUX}]"));
    assert_eq!(
        header("thumbv8m.main-none-eabi"),
        "[tool_built.\"thumbv8m.main-none-eabi\"]"
    );
    for target in [LINUX, "thumbv8m.main-none-eabi"] {
        let key = store::row_key("tool_built", target);
        assert_eq!(header(target), format!("[{key}]"), "{target}");
    }
    // a declared key of dotted segments the store writes bare is a header key
    let dotted = Row::new("tool.built", LINUX, REV, None, SHA).unwrap();
    assert_eq!(dotted.lines()[0], format!("[tool.built.{LINUX}]"));
    for key in ["tool..built", ".tool", "tool.", "to ol", "tool.\"built\"", "tool\u{f6}"] {
        let why = Row::new(key, LINUX, REV, None, SHA).unwrap_err();
        assert!(why.contains("no key a table header holds"), "{key}: {why}");
    }
}

#[cfg(unix)]
#[test]
fn what_a_message_holds_is_read_back_as_the_rows_it_was_made_of() {
    // Mutation: the name line read as part of a row, rows read in another order, a row with no
    // `url` dropped or left holding the address it is read on, a rule that the rows come after
    // the first line held anywhere but here, or a target with a dot read as two segments fails
    // here.
    let of =
        |target: &str, url: Option<&str>| Row::new("tool_built", target, REV, url, SHA).unwrap();
    let rows = [
        of(LINUX, Some(URL)),
        of("thumbv8m.main-none-eabi", None),
        of("aarch64-apple-darwin", Some(URL)),
    ];
    let said = message("v1.0.0", &rows);
    assert_eq!(read::of_message(&said, "tool_built").unwrap(), rows);
    // a message that is its name alone, and a key the rows are not under, hold none
    assert_eq!(read::of_message("v1.0.0", "tool_built").unwrap(), []);
    assert_eq!(read::of_message(&said, "other_built").unwrap(), []);
    // a row the kinds refuse is refused by their line, whichever row it is
    let bad = said.replacen(REV, "abc1234", 1);
    let line = read::of_message(&bad, "tool_built").unwrap_err();
    assert!(
        line.starts_with(&format!("tool_built.{LINUX}.rev: ")),
        "{line}"
    );
    assert_eq!(after_name("v1.0.0\n\nrows"), "\nrows");
    assert_eq!(after_name("v1.0.0"), "");
}
