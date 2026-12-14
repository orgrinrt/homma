use super::*;

fn table(text: &str) -> toml::Value {
    toml::from_str(text).unwrap()
}

#[test]
fn a_workspace_attaches_only_where_it_declares_it() {
    // fails where an absent table, or one that says nothing, reads as declaring it
    assert!(!declared(None).unwrap());
    assert!(!declared(Some(&table(""))).unwrap());
    assert!(!declared(Some(&table("attach = false"))).unwrap());
    assert!(declared(Some(&table("attach = true"))).unwrap());
}

#[test]
fn a_release_table_that_does_not_read_is_an_error_naming_the_table() {
    // fails where an unknown key or a wrong type is read as no declaration
    let unknown = declared(Some(&table("attch = true"))).unwrap_err();
    assert!(format!("{unknown:#}").contains("[release]"), "{unknown:#}");
    assert!(declared(Some(&table("attach = \"yes\""))).is_err());
}

#[test]
fn the_flag_narrows_a_declaration_and_never_widens_it() {
    // fails where the flag attaches without a declaration, or does not narrow one
    assert!(attaches(true, false));
    assert!(!attaches(true, true));
    assert!(!attaches(false, false));
    assert!(!attaches(false, true));
}

fn file(name: &str, sha: &str) -> BuiltFile {
    BuiltFile {
        bin:     "tool".into(),
        pin_key: "tool".into(),
        target:  "x86_64-unknown-linux-gnu".into(),
        name:    name.into(),
        sha256:  sha.into(),
        kept:    std::path::PathBuf::from("/cache/release/r/v1").join(name),
    }
}

#[test]
fn a_run_says_each_kept_file_what_became_of_it() {
    // fails where a file's name, digest or, where it is not attached, kept path is dropped, a kept
    // path is named for a file that is attached, or the attached line names another tag or count
    let built = [file("tool-v1-a", "aa"), file("tool-v1-b", "bb")];
    let got = said(&built, true, "v1", true, false, &[]);
    assert_eq!(got, [
        "built `tool-v1-a` aa",
        "built `tool-v1-b` bb",
        "attached 2 file(s) to the release of `v1`",
    ]);
    let kept = said(&built, false, "v1", true, true, &[]);
    assert_eq!(kept[.. 2], [
        "built `tool-v1-a` aa, kept at /cache/release/r/v1/tool-v1-a",
        "built `tool-v1-b` bb, kept at /cache/release/r/v1/tool-v1-b",
    ]);
}

#[test]
fn a_run_that_attached_nothing_says_why_by_the_flag_or_the_declaration() {
    // fails where the two reasons are swapped or merged, or the flag is named with no declaration
    let built = [file("tool-v1-a", "aa")];
    let flag = said(&built, false, "v1", true, true, &[]);
    assert_eq!(flag[1], "attached nothing: `--no-attach` was given");
    let none = said(&built, false, "v1", false, false, &[]);
    assert_eq!(
        none[1],
        "attached nothing: the workspace declares no `[release] attach = true`"
    );
    let no_flag_no_decl = said(&built, false, "v1", false, true, &[]);
    assert_eq!(no_flag_no_decl[1], none[1]);
}

#[test]
fn a_run_that_built_nothing_says_nothing() {
    // fails where a repository declaring no file gets an attached-nothing line
    assert!(said(&[], false, "v1", false, false, &[]).is_empty());
}

const REV: &str = "0123456789abcdef0123456789abcdef01234567";
const SHA: &str = "89abcdef0123456789abcdef0123456789abcdef0123456789abcdef01234567";

#[test]
fn a_run_prints_the_rows_last_as_the_tag_holds_them() {
    // fails where the rows come before the attached line, are left out, or are printed in a form
    // other than the one `text` gives the tag's message
    let built = [file("tool-v1-a", "aa")];
    let rows = [
        Row::new(
            "tool_built",
            "x86_64-unknown-linux-gnu",
            REV,
            Some("https://forge.test/o/r/releases/download/v1/tool-v1-a"),
            SHA,
        )
        .unwrap(),
        Row::new("tool_built", "thumbv8m.main-none-eabi", REV, None, SHA).unwrap(),
    ];
    let got = said(&built, true, "v1", true, false, &rows);
    let from = got
        .iter()
        .position(|l| l.starts_with("attached "))
        .expect("the attached line")
        + 1;
    assert_eq!(got[from ..], [
        "[tool_built.x86_64-unknown-linux-gnu]".to_string(),
        format!("rev = \"{REV}\""),
        "url = \"https://forge.test/o/r/releases/download/v1/tool-v1-a\"".to_string(),
        format!("sha256 = \"{SHA}\""),
        "[tool_built.\"thumbv8m.main-none-eabi\"]".to_string(),
        format!("rev = \"{REV}\""),
        format!("sha256 = \"{SHA}\""),
    ]);
    assert_eq!(
        got[from ..].join("\n") + "\n",
        built_rows::text(&rows),
        "printed as the tag holds them"
    );
}
