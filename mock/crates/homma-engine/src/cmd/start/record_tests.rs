//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::record::{Outcome, Record, Step};

/// A record at work holding the steps `steps` with the outcomes given.
fn at_work(steps: &[(&str, Outcome)]) -> Record {
    Record {
        running: true,
        steps: steps.iter().map(|(id, o)| Step::of(id, *o)).collect(),
        ..Record::default()
    }
}

#[test]
fn the_end_of_one_process_of_the_steps_keeps_the_mark_while_a_step_is_pending() {
    let mut rec = at_work(&[("a", Outcome::Passed), ("b", Outcome::Pending)]);
    assert!(rec.end_of_steps().is_empty());
    assert!(
        rec.running,
        "another process of the steps owes the pending step"
    );
}

#[test]
fn the_end_of_one_process_of_the_steps_keeps_the_mark_while_a_step_runs() {
    let mut rec = at_work(&[("a", Outcome::Running)]);
    rec.end_of_steps();
    assert!(rec.running);
}

#[test]
fn the_end_of_the_last_process_of_the_steps_clears_the_mark() {
    let mut rec = at_work(&[
        ("a", Outcome::Passed),
        ("b", Outcome::Failed),
        ("c", Outcome::NotRun),
        ("d", Outcome::Waits),
    ]);
    assert!(rec.end_of_steps().is_empty());
    assert!(!rec.running);
}

#[test]
fn a_prompt_accepted_hands_the_second_part_on_and_keeps_the_mark() {
    let mut rec = at_work(&[("a", Outcome::Passed), ("b", Outcome::Waits)]);
    rec.accepted = true;
    assert_eq!(rec.end_of_steps(), ["b"]);
    assert!(rec.running);
    assert_eq!(rec.outcome("b"), Some(Outcome::Pending));
}

#[test]
fn the_file_of_every_step_lies_beside_the_record_whatever_its_id() {
    // Mutation: a file named by the id as it is puts `../x` outside the directory and `.` on the
    // directory itself.
    let record = std::path::Path::new("/g/homma/start.toml");
    for id in ["a", "a-b_c.d", "../x", "a/b", ".", "..", ""] {
        let file = super::record::step_file(record, id);
        assert_eq!(file.parent(), record.parent(), "{id:?}: {}", file.display());
        let name = file.file_name().unwrap().to_string_lossy().into_owned();
        assert!(
            name.starts_with("start-step.") && name.ends_with(".out"),
            "{id:?}: {name}"
        );
        assert!(!name.contains('/'), "{id:?}: {name}");
    }
    assert_ne!(
        super::record::step_file(record, "a/b"),
        super::record::step_file(record, "a_b"),
        "two ids, two files"
    );
}

#[test]
fn a_record_is_read_back_as_written_and_a_text_of_another_form_is_not_a_record() {
    let rec = at_work(&[("a", Outcome::Passed)]);
    let text = toml::to_string(&rec).unwrap();
    assert_eq!(Record::parse(&text), Ok(rec));
    for (what, text) in [
        ("an empty text", ""),
        ("no running mark", "sources = []\n"),
        (
            "a key it does not have",
            "running = false\nan_earlier_key = 1\n",
        ),
        (
            "an outcome word it does not know",
            "running = false\n[[steps]]\nid = \"a\"\noutcome = \"done\"\n",
        ),
    ] {
        assert!(Record::parse(text).is_err(), "{what}");
    }
}
