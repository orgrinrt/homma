//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A denial row in its row form, as the binding record holds it: written by the bind's write of the
//! record and read back through the read of a row it is the row of every form it was made from,
//! the rows a record holds are the denials of the seat's classes and no others, and the debug form
//! of a row carries neither of its texts.

use homma_org::seats::{ComposedSeat, RecordedRows, Rows};
use homma_org::surface_keys::Shown;

use super::check::checked_rows;
use super::recorded;

/// One denial of each of the forms a denial takes, a class denying all three and a class denying
/// one, and a seat holding each.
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

[[seat_class]]
id = \"denier\"
description = \"Denies all three.\"
denies = [\"no_tool\", \"no_words\", \"no_lines\"]

[[seat_class]]
id = \"one_denier\"
description = \"Denies one.\"
denies = [\"no_words\"]

[[seat]]
id = \"denying\"
description = \"Holds the three.\"
classes = [\"denier\"]

[[seat]]
id = \"denying_one\"
description = \"Holds the one.\"
classes = [\"one_denier\"]
";

/// The rows the denials load into, and the seat `id`.
fn loaded(id: &str) -> (Rows, ComposedSeat) {
    let (rows, seats) = checked_rows(DENIALS, Some("Bash"), &[]).expect("the rows check");
    let seat = seats
        .into_iter()
        .find(|s| s.row_id().as_str() == id)
        .expect("the seat");
    (rows, seat)
}

/// The rows the seat `id` is given as the binding record holds them.
fn recorded_of(id: &str) -> RecordedRows {
    let (rows, seat) = loaded(id);
    recorded(&rows, &seat)
}

// Fails if the form drops or reorders a field of a row: the row read back is then another row.
#[test]
fn a_denial_row_in_its_row_form_reads_back_as_the_row_of_every_form_it_was_made_from() {
    let (rows, seat) = loaded("denying");
    assert_eq!(rows.denials().len(), 3);
    let back = recorded(&rows, &seat);
    for row in rows.denials().values() {
        assert_eq!(back.denials().get(&row.id), Some(row));
    }
}

// Fails if a line carries anything but the two texts as their denial row writes them, or the
// texts of another denial.
#[test]
fn a_line_carries_the_reason_and_the_allowed_form_of_the_denial_row_as_the_row_writes_them() {
    let rows = recorded_of("denying");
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

// Fails if the write records a denial the seat's classes do not give, or drops one they give.
#[test]
fn the_rows_a_record_holds_are_the_denials_of_the_seat_s_classes_and_no_others() {
    let (rows, seat) = loaded("denying");
    assert_eq!(recorded(&rows, &seat).denials(), rows.denials());
    let one = recorded_of("denying_one");
    assert_eq!(
        one.denials().keys().map(String::as_str).collect::<Vec<_>>(),
        ["no_words"]
    );
    assert!(one.denial_reason("no_tool").is_none());
}

// Mutation that fails it: `Debug` derived again on a denial row, which prints its reason and its
// allowed form as text.
// Fails if the write answers any text but the one it wrote, which a start takes the digest of its
// binding from: the answer then names bytes the file never held.
#[test]
fn the_write_of_a_record_answers_the_bytes_it_wrote() {
    let (rows, seat) = loaded("denying");
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("seat.toml");
    let mut record = toml::Table::new();
    record.insert("keys".into(), toml::Value::Array(Vec::new()));
    let text = RecordedRows::write(&file, &record, &rows, &seat).unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), text);
    assert!(
        text.contains("no_words"),
        "the answer is the whole record: {text}"
    );
}

#[test]
fn the_debug_form_of_a_denial_row_carries_neither_of_its_texts() {
    let (rows, _) = loaded("denying");
    let loaded = format!("{rows:?}");
    let held = format!("{:?}", recorded_of("denying"));
    for shown in [loaded, held] {
        assert!(shown.contains("no_words"), "{shown}");
        for text in ["These words are denied.", "Say it another way.", "A tool is denied whole."] {
            assert!(!shown.contains(text), "{shown}");
        }
    }
}
