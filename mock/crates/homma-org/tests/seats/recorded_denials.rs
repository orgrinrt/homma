//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A denial row in its row form, as the binding record holds it: read back through the read of a
//! row it is the row of every form it was made from, and the rows a record holds are the rows it
//! was made from.

use homma_org::seats::{self, Content, Rows};
use homma_org::surface_keys::DenialRowForm;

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

// Fails if the rows a record is read into drop a denial, or keep one the record does not hold.
#[test]
fn the_rows_a_record_holds_are_the_denials_it_was_made_from_and_no_others() {
    let rows = loaded();
    let forms: Vec<DenialRowForm> = rows.denials().values().map(DenialRowForm::of).collect();
    let back = Rows::recorded(&[], &forms).expect("the forms read");
    assert_eq!(back.denials(), rows.denials());
    let fewer = Rows::recorded(&[], &forms[1 ..]).expect("the forms read");
    assert_eq!(fewer.denials().len(), 2);
    assert!(Rows::recorded(&[], &[]).unwrap().denials().is_empty());
}
