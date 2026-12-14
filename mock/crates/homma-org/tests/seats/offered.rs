//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The verbs a seat is offered: a tool row its classes give that no deny line of the seat matches,
//! the line matched through the one matcher against the command's text whole; and the rows a binding
//! record holds of the tools and the removals, read back as the denial rows are.

use std::collections::BTreeSet;

use homma_org::seats::{ComposedSeat, Rows};

use super::check::checked_rows;
use super::recorded;

/// A tool row of `id` with `verb`.
fn tool(id: &str, verb: &str) -> String {
    let words: Vec<String> = verb.split(' ').map(|w| format!("\"{w}\"")).collect();
    format!(
        "[[tool]]\nid = \"{id}\"\ndescription = \"d\"\nreach = \"host\"\nverb = [{}]\n\n",
        words.join(", ")
    )
}

/// A denial of `id` whose one field is `field`.
fn denial(id: &str, field: &str) -> String {
    format!("[[denial]]\nid = \"{id}\"\nreason = \"r\"\ninstead = \"i\"\n{field}\n\n")
}

/// The rows and the seat `s` whose one class gives the `tools` and the `denies`.
fn seat_of(extra: &str, tools: &[&str], denies: &[&str]) -> (Rows, ComposedSeat) {
    let list = |ids: &[&str]| {
        let quoted: Vec<String> = ids.iter().map(|i| format!("\"{i}\"")).collect();
        format!("[{}]", quoted.join(", "))
    };
    let rows = format!(
        "{extra}[[seat_class]]\nid = \"offerer\"\ndescription = \"d\"\ntools = {}\ndenies = \
         {}\n\n[[seat]]\nid = \"s\"\ndescription = \"d\"\nclasses = [\"offerer\"]\n",
        list(tools),
        list(denies)
    );
    let (rows, seats) = checked_rows(&rows, Some("Bash"), &[]).expect("the rows check");
    let seat = seats
        .into_iter()
        .find(|s| s.row_id().as_str() == "s")
        .unwrap();
    (rows, seat)
}

/// The ids offered and the ids taken off with the denial that took each, for the seat.
fn split(rows: &Rows, seat: &ComposedSeat) -> (Vec<String>, Vec<(String, String)>) {
    let class = &rows.classes()["offerer"];
    let tools: BTreeSet<&str> = class.tools.iter().map(String::as_str).collect();
    let denials: BTreeSet<&str> = class.denies.iter().map(String::as_str).collect();
    let got = rows.offered(&tools, &denials, "Bash", |l| {
        seat.calls().denied.contains_key(l)
    });
    (
        got.offered.iter().map(|t| t.id.clone()).collect(),
        got.taken
            .iter()
            .map(|(t, d)| (t.id.clone(), (*d).to_string()))
            .collect(),
    )
}

const TOOLS: &str =
    "[[tool]]\nid = \"search\"\ndescription = \"d\"\nreach = \"host\"\nverb = [\"search\"]\n\n";

#[test]
fn a_verb_is_offered_where_no_deny_line_matches_its_command_and_taken_off_where_one_does() {
    // Mutation: an offer that reads no denial offers both; one that matches the line against the
    // verb's id and not its command takes neither off.
    let extra = [
        TOOLS.to_string(),
        tool("surface_check", "surface check"),
        denial("no_surface", "words = [\"homma\", \"surface\"]"),
    ]
    .concat();
    let (rows, seat) = seat_of(&extra, &["search", "surface_check"], &["no_surface"]);
    let (offered, taken) = split(&rows, &seat);
    assert_eq!(offered, ["search"]);
    assert_eq!(taken, [(
        "surface_check".to_string(),
        "no_surface".to_string()
    )]);
}

#[test]
fn a_line_narrower_than_the_verb_s_own_takes_nothing_off_and_a_broader_one_takes_it() {
    // The line `Bash(homma surface check extra *)` matches a command that goes on past the verb, not
    // the verb. Mutation: matching by prefix in the other direction takes the verb off.
    let narrow = denial("narrow", "lines = [\"Bash(homma surface check extra *)\"]");
    let broad = denial("broad", "lines = [\"Bash(homma *)\"]");
    let rows = [TOOLS.to_string(), tool("surface_check", "surface check")].concat();
    let (r, s) = seat_of(
        &[rows.clone(), narrow.clone()].concat(),
        &["surface_check"],
        &["narrow"],
    );
    assert_eq!(split(&r, &s).0, ["surface_check"]);
    let (r, s) = seat_of(&[rows, narrow, broad].concat(), &["surface_check"], &[
        "narrow", "broad",
    ]);
    let (offered, taken) = split(&r, &s);
    assert!(offered.is_empty(), "{offered:?}");
    assert_eq!(taken, [("surface_check".to_string(), "broad".to_string())]);
}

#[test]
fn a_denial_of_the_shell_tool_whole_takes_every_verb_off() {
    // Mutation: a line with no parentheses matched against no call leaves both offered.
    let extra = [
        TOOLS.to_string(),
        tool("surface_check", "surface check"),
        denial("no_shell", "tool = \"Bash\""),
    ]
    .concat();
    let (rows, seat) = seat_of(&extra, &["search", "surface_check"], &["no_shell"]);
    let (offered, taken) = split(&rows, &seat);
    assert!(offered.is_empty(), "{offered:?}");
    assert_eq!(taken.len(), 2);
}

#[test]
fn of_two_denials_that_take_a_verb_off_the_first_by_id_is_named() {
    // Mutation: naming the last, or every one, fails the assertion.
    let extra = [
        TOOLS.to_string(),
        denial("b_second", "lines = [\"Bash(homma search *)\"]"),
        denial("a_first", "words = [\"homma\", \"search\"]"),
    ]
    .concat();
    let (rows, seat) = seat_of(&extra, &["search"], &["b_second", "a_first"]);
    assert_eq!(split(&rows, &seat).1, [(
        "search".to_string(),
        "a_first".to_string()
    )]);
}

#[test]
fn a_denial_the_seat_s_calls_do_not_deny_or_its_classes_do_not_give_takes_nothing_off() {
    // Mutation: matching every denial row of the rows, not the seat's, or ignoring what the seat's
    // calls deny, takes `search` off in one of the two.
    let extra =
        [TOOLS.to_string(), denial("no_search", "words = [\"homma\", \"search\"]")].concat();
    let (rows, seat) = seat_of(&extra, &["search"], &[]);
    let class = &rows.classes()["offerer"];
    let tools: BTreeSet<&str> = class.tools.iter().map(String::as_str).collect();
    let none: BTreeSet<&str> = BTreeSet::new();
    let every: BTreeSet<&str> = ["no_search"].into();
    // A denial the class does not give.
    assert_eq!(
        rows.offered(&tools, &none, "Bash", |_| true).offered.len(),
        1
    );
    // A denial the class gives and the seat's calls do not deny.
    assert_eq!(
        rows.offered(&tools, &every, "Bash", |_| false)
            .offered
            .len(),
        1
    );
    // The control: given and denied, the verb is taken off.
    assert!(
        rows.offered(&tools, &every, "Bash", |_| true)
            .offered
            .is_empty()
    );
    let _ = seat;
}

#[test]
fn the_read_of_the_rows_refuses_a_record_without_the_tool_rows_or_the_removal_rows() {
    // Mutation: `#[serde(default)]` on `HeldTools::tools` lets a record without tool rows read as a
    // seat given none, and the same on `HeldRemovals::removals` for the removal rows. This is the
    // read of the rows alone; the engine's own read of the record has its test in `seat_offered.rs`.
    let (rows, seat) = seat_of(TOOLS, &["search"], &[]);
    for field in ["tools", "removals"] {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().canonicalize().unwrap();
        let file = dir.join("seat.toml");
        let mut record = toml::Table::new();
        record.insert("keys".into(), toml::Value::Array(Vec::new()));
        homma_org::seats::RecordedRows::write(&file, &record, &rows, &seat).unwrap();
        let mut held: toml::Table = std::fs::read_to_string(&file).unwrap().parse().unwrap();
        assert!(held.remove(field).is_some(), "the record holds its {field}");
        std::fs::write(&file, toml::to_string(&held).unwrap()).unwrap();
        let home = tempfile::tempdir().unwrap();
        let home = homma_api::AbsPath::new(home.path().canonicalize().unwrap()).unwrap();
        let root = homma_api::Root::new(
            &homma_api::AbsPath::new(dir).unwrap(),
            homma_api::Denied::under_home(&home),
        )
        .unwrap();
        let file = root
            .contain(&homma_api::AbsPath::new(file).unwrap())
            .unwrap();
        match homma_org::seats::RecordedRows::recorded_in(&file) {
            Err(homma_org::seats::RecordUnread::File(line)) => {
                assert!(line.contains("does not read"), "{field}: {line}");
            },
            other => panic!("{field}: a record without it reads: {other:?}"),
        }
    }
}

#[test]
fn the_binding_record_holds_the_tool_rows_and_the_removal_rows_of_the_seat_s_classes_and_no_other()
{
    // Mutation: a record that writes every row of the rows, and not the classes' own, holds `other`
    // and `elsewhere`; one that writes no removal row of a keep loses `kept`.
    let extra = [
        TOOLS.to_string(),
        tool("other", "other verb"),
        "[[removal]]\nid = \"taken\"\ndescription = \"d\"\npaths = [\"/a/b\"]\nlimit = 7\n\n".into(),
        "[[removal]]\nid = \"kept\"\ndescription = \"d\"\npaths = [\"/c/d\", \"/e\"]\nlimit = 3\n\n"
            .to_string(),
        "[[removal]]\nid = \"elsewhere\"\ndescription = \"d\"\npaths = [\"/f\"]\nlimit = 2\n\n"
            .to_string(),
    ]
    .concat();
    let rows = format!(
        "{extra}[[seat_class]]\nid = \"offerer\"\ndescription = \"d\"\ntools = [\"search\"]\nremoves \
         = [\"taken\"]\nkeeps = [\"kept\"]\n\n[[seat]]\nid = \"s\"\ndescription = \"d\"\nclasses = \
         [\"offerer\"]\n"
    );
    // The roots hold the paths, so the check passes them.
    let d = tempfile::tempdir().unwrap();
    super::put(d.path(), "registry/rows.toml", &rows);
    let content = homma_org::seats::Content::new(d.path(), Vec::new())
        .removal_roots(Some(vec!["/".to_string()]))
        .home(Some("/home/glade".into()))
        .shell_tool(Some("Bash".to_string()));
    let loaded = homma_org::seats::load(&content).unwrap();
    let ws = homma_api::Workspace::parse("content_repo = \"git@example.invalid:someone/c.git\"\n")
        .unwrap();
    let seats = homma_org::seats::check(&loaded, &ws, &[]);
    // `/` is a root and `/a/b` lies under it, so the check refuses nothing of them but the root
    // itself; the seat composes.
    let seats =
        seats.unwrap_or_else(|r| panic!("{:?}", r.iter().map(|l| l.line()).collect::<Vec<_>>()));
    let seat = seats.iter().find(|s| s.row_id().as_str() == "s").unwrap();
    let held = recorded(&loaded, seat);
    assert_eq!(held.tools().keys().collect::<Vec<_>>(), ["search"]);
    assert_eq!(held.removals().keys().collect::<Vec<_>>(), [
        "kept", "taken"
    ]);
    assert_eq!(held.removals()["taken"].paths, ["/a/b"]);
    assert_eq!(held.removals()["taken"].limit, 7);
    assert_eq!(held.removals()["kept"].paths, ["/c/d", "/e"]);
    assert_eq!(held.tools()["search"].verb, ["search"]);
    // The removals the composed seat holds are the law's: the kept one on the denying side.
    assert_eq!(seat.removals().allowed.keys().collect::<Vec<_>>(), [
        "taken"
    ]);
    assert_eq!(seat.removals().denied.keys().collect::<Vec<_>>(), ["kept"]);
}
