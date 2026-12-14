//! The rows of the built files in the whole release: the tag's message holding them after the
//! tag's name, read back as a repository that pins the tool reads them, and printed last; and what
//! leaves a row's `url` out. The build goes through a recorder, as in `run_built_tests`.

use renki_config::{BuiltTable, Walk};
use renki_manifest::Toml;
use tomlfuse_parse::Node;

use super::attach::{contents, two};
use super::*;
use crate::release::built_build::{BuildError, sha256_hex};

/// The table `key` of `text`, read as the launcher library reads a manifest's table of built
/// files, from the nodes and the spelling the manifest crate's store sizes: one line a row, its
/// target, `rev`, `url` and `sha256`, or the line of the refusal that ended the walk.
fn read_back(text: &str, key: &str) -> Vec<String> {
    let mut nodes = vec![Node::EMPTY; Toml::nodes_for(text.len())];
    let spelling = Toml::spelling_for(text, &mut nodes).unwrap();
    let mut room = vec![0u8; spelling];
    let mut shelves = (&mut nodes[..], &mut room[..]);
    let doc = Toml::read(text, &mut shelves).unwrap();
    let mut table = BuiltTable::<Toml>::new(doc, key);
    let mut lines = Vec::new();
    while let Some(step) = table.step().map_or(None, Some) {
        lines.push(match Result::from(step) {
            Ok((target, row)) => {
                format!("{target} {} {} {}", row.rev(), row.url(), row.sha256())
            },
            Err(bad) => bad.to_string(),
        });
    }
    lines
}

/// The tag's message split into its name, the first line, and what follows it.
fn split(message: &str) -> (&str, &str) {
    message.split_once('\n').unwrap_or((message, ""))
}

/// The address a file of the fixture's repository has on the forge release of `v0.1.1`.
fn address(base: &str, file: &str) -> String {
    format!("{base}/o/x/releases/download/v0.1.1/{file}")
}

#[test]
fn the_tag_holds_the_rows_after_its_name_read_back_by_the_manifests_readers_and_printed_the_same() {
    // Mutation: a message that is the tag alone, rows before the name, a `rev` other than the
    // commit the tag names, a `url` other than the address the file will have, another digest or
    // a row left out fails the read back; rows printed that are not the ones in the message fail
    // the last assert.
    let mut r = two();
    r.attach = true;
    let done = r.release().unwrap();
    let message = contents(&r.f);
    let (name, rows) = split(&message);
    assert_eq!(name, "v0.1.1");
    let tagged = r.f.git(&["rev-parse", "v0.1.1^{commit}"]);
    assert_eq!(tagged, done.tag_sha);
    let digest = sha256_hex(BYTES);
    let base = "https://forge.test";
    assert_eq!(read_back(rows, "eng_built"), [format!(
        "x86_64-test {tagged} {} {digest}",
        address(base, "eng-v0.1.1-x86_64-test")
    )]);
    assert_eq!(read_back(rows, "eng2_built"), [format!(
        "x86_64-test {tagged} {} {digest}",
        address(base, "eng2-v0.1.1-x86_64-test")
    )]);
    assert_eq!(
        built_rows::text(&done.rows).trim_end(),
        rows.trim(),
        "the rows printed are the rows in the tag"
    );
}

#[test]
fn the_address_in_a_row_names_the_file_the_attach_uploads_under_the_tag_it_uploads_it_to() {
    // Mutation: an address whose last segment or tag segment differs from the name and the tag
    // the attach is asked with fails here.
    let mut r = two();
    r.attach = true;
    let done = r.release().unwrap();
    let attached = r.forge.attached.borrow();
    assert_eq!(attached.len(), 2);
    for ((tag, file, _), row) in attached.iter().zip(&done.rows) {
        assert_eq!(
            row.url(),
            Some(address("https://forge.test", file).as_str()),
            "{tag}"
        );
        assert_eq!(tag, "v0.1.1");
    }
}

#[test]
fn with_no_attach_every_url_is_left_out_and_no_row_is_whole() {
    // Mutation: a `url` written for a file nothing attaches fails the first assert and the
    // read back; a row of a missing `url` read as whole fails the second.
    let r = two();
    let done = r.release().unwrap();
    assert!(!done.attached);
    assert!(done.rows.iter().all(|row| row.url().is_none()));
    let message = contents(&r.f);
    let (_, rows) = split(&message);
    assert!(!rows.contains("url"), "{rows}");
    for key in ["eng_built", "eng2_built"] {
        assert_eq!(read_back(rows, key), ["x86_64-test has no url"], "{key}");
    }
    // the control: with the run attaching, the same rows are whole
    let mut r = two();
    r.attach = true;
    r.release().unwrap();
    let message = contents(&r.f);
    let (_, rows) = split(&message);
    assert!(read_back(rows, "eng_built")[0].starts_with("x86_64-test "));
}

#[test]
fn an_http_base_url_leaves_every_url_out_though_the_files_are_attached() {
    // Mutation: an address composed for an http forge fails the first two asserts; an attach
    // skipped for it, which is the forge's to refuse, fails the third.
    let mut r = two();
    r.attach = true;
    r.base_url = "http://forge.test";
    let done = r.release().unwrap();
    assert!(done.rows.iter().all(|row| row.url().is_none()));
    let message = contents(&r.f);
    assert!(!message.contains("url"), "{message}");
    assert!(done.attached && r.forge.attached.borrow().len() == 2);
}

#[test]
fn a_failed_attach_leaves_the_tags_rows_as_written_with_the_address_the_file_will_have() {
    // Mutation: rows written after the attach, or a message rewritten when the attach fails,
    // leaves the tag without its rows here.
    let mut r = two();
    r.attach = true;
    r.forge.attach_fails.set(true);
    r.release().unwrap_err();
    let message = contents(&r.f);
    let (name, rows) = split(&message);
    assert_eq!(name, "v0.1.1");
    let tagged = r.f.git(&["rev-parse", "v0.1.1^{commit}"]);
    assert_eq!(read_back(rows, "eng_built"), [format!(
        "x86_64-test {tagged} {} {}",
        address("https://forge.test", "eng-v0.1.1-x86_64-test"),
        sha256_hex(BYTES)
    )]);
}

#[test]
fn a_target_with_a_dot_is_one_quoted_segment_of_the_header_and_reads_back_as_one_target() {
    // Mutation: a header that leaves the segment bare reads the target as two keys and fails
    // the read back; one that quotes a target with no dot fails the control.
    let mut calls = Calls::new();
    calls.host = "thumbv8m.main-none-eabi".into();
    let mut r = Run::new(calls);
    r.attach = true;
    let done = r.release().unwrap();
    let message = contents(&r.f);
    let (_, rows) = split(&message);
    assert!(
        rows.starts_with("\n[eng_built.\"thumbv8m.main-none-eabi\"]\n"),
        "{rows}"
    );
    assert_eq!(read_back(rows, "eng_built"), [format!(
        "thumbv8m.main-none-eabi {} {} {}",
        done.tag_sha,
        address("https://forge.test", "eng-v0.1.1-thumbv8m.main-none-eabi"),
        sha256_hex(BYTES)
    )]);
    let plain = Run::new(Calls::new());
    plain.release().unwrap();
    assert!(contents(&plain.f).contains("[eng_built.x86_64-test]"));
}

#[test]
fn a_repository_declaring_no_file_asks_the_route_for_the_tag_alone_and_has_no_row() {
    // Mutation: a message that is the tag followed by a blank line and no rows, which git
    // trims from a tag it makes itself and the route is handed as it is, fails the route's call.
    let r = Run::on(Fixture::new(), Calls::new());
    let tip = r.f.git(&["rev-parse", "dev"]);
    let route = Routed::new(&r.f);
    let writes = ByRoute {
        route:  Path::new(ROUTE),
        runner: &route,
    };
    let p = published();
    let s = setup(&route, &writes, &p, "dev");
    let done = release(&s, r.f.root(), Level::Patch, Some(&green_run(&tip)), false)
        .unwrap()
        .unwrap();
    assert!(done.rows.is_empty() && done.built.is_empty());
    let root = r.f.root().to_string_lossy().into_owned();
    let tag = format!("{ROUTE} tag {root} v0.1.1 {} v0.1.1", done.tag_sha);
    assert!(
        route.calls.borrow().iter().any(|(c, _)| *c == tag),
        "{:?}",
        route.calls.borrow()
    );
}

#[test]
fn a_target_that_is_no_target_refuses_the_file_before_anything_is_merged() {
    // Mutation: taking the target on trust fails the refusal; checking it only at the tag, after
    // the merge, leaves `main` moved and fails the stop at the bump.
    let mut calls = Calls::new();
    calls.host = "weird".into();
    let r = Run::new(calls);
    let main_before = r.f.git(&["rev-parse", "main"]);
    let err = r.release().unwrap_err();
    assert!(
        matches!(&err, ReleaseError::Built(BuildError::Refused { bin, why })
            if bin == "eng" && why.contains("its row cannot be written")),
        "{err}"
    );
    assert_stopped_at_the_bump(&r, &main_before);
    assert!(r.calls.made("cargo").is_empty(), "nothing was built");
}

#[test]
fn a_pin_key_no_header_holds_refuses_the_file_before_anything_is_merged() {
    // Mutation: a key written into a header as it is declared fails the refusal and leaves a
    // tag no reader reads.
    let r = Run::on(
        declaring(&MANIFEST.replace("eng_built", "eng built")),
        Calls::new(),
    );
    let main_before = r.f.git(&["rev-parse", "main"]);
    let err = r.release().unwrap_err();
    assert!(
        matches!(&err, ReleaseError::Built(BuildError::Refused { why, .. })
            if why.contains("no key a table header holds")),
        "{err}"
    );
    assert_stopped_at_the_bump(&r, &main_before);
}
