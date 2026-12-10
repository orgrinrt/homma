//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A denial row in its row form, as the binding record holds it: read back through the read of a
//! row it is the row of every form it was made from, and the rows a record holds are the rows it
//! was made from.

use homma_org::seats::{self, Content, RecordedRows, Rows};
use homma_org::surface_keys::{DenialRowForm, Shown};

use super::put;

/// One denial of each of the forms a denial takes.
const DENIALS: &str = "
[[denial]]
id = \"no_tool\"
reason = \"A tool is denied whole.\"
instead = \"Use the other.\"
tool = \"WebFetch\"

[[denial]]
id = \"no_words\"
reason = \"These words are denied.\"
instead = \"Say it another way.\"
words = [\"git\", \"restore\"]
options = [\"--force\", \"-f\"]

[[denial]]
id = \"no_lines\"
reason = \"These lines are denied.\"
instead = \"Write them down.\"
lines = [\"Bash(rm:*)\", \"Write(/etc/**)\"]
";

fn loaded() -> Rows {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "registry/denials.toml", DENIALS);
    seats::load(&Content::new(d.path(), Vec::new())).unwrap()
}

// Fails if the form drops or reorders a field of a row: the row read back is then another row.
#[test]
fn a_denial_row_in_its_row_form_reads_back_as_the_row_of_every_form_it_was_made_from() {
    let rows = loaded();
    assert_eq!(rows.denials().len(), 3);
    for row in rows.denials().values() {
        let read = DenialRowForm::of(row)
            .read()
            .expect("a form of a row reads");
        assert_eq!(&read, row);
    }
}

/// The rows `rows` made into their row forms and read back, as a binding record holds them.
fn recorded(rows: &Rows) -> RecordedRows {
    let forms: Vec<DenialRowForm> = rows.denials().values().map(DenialRowForm::of).collect();
    RecordedRows::read(&[], &forms).expect("the forms read")
}

// Fails if a line carries anything but the two texts as their denial row writes them, or the
// texts of another denial.
#[test]
fn a_line_carries_the_reason_and_the_allowed_form_of_the_denial_row_as_the_row_writes_them() {
    let rows = recorded(&loaded());
    let line = |id: &str| {
        Shown::line()
            .reason(&rows.denial_reason(id).unwrap())
            .allowed(&rows.allowed_form(id).unwrap())
            .to_string()
    };
    assert_eq!(line("no_tool"), "A tool is denied whole. Use the other.");
    assert_eq!(
        line("no_words"),
        "These words are denied. Say it another way."
    );
    assert!(rows.denial_reason("no_such_denial").is_none());
    assert!(rows.allowed_form("no_such_denial").is_none());
}

// Fails if the rows a record is read into drop a denial, or keep one the record does not hold.
#[test]
fn the_rows_a_record_holds_are_the_denials_it_was_made_from_and_no_others() {
    let rows = loaded();
    let forms: Vec<DenialRowForm> = rows.denials().values().map(DenialRowForm::of).collect();
    let back = RecordedRows::read(&[], &forms).expect("the forms read");
    assert_eq!(back.denials(), rows.denials());
    let fewer = RecordedRows::read(&[], &forms[1 ..]).expect("the forms read");
    assert_eq!(fewer.denials().len(), 2);
    assert!(RecordedRows::read(&[], &[]).unwrap().denials().is_empty());
}
