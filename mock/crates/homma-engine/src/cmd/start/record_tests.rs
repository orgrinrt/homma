//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::record::{Outcome, Record, Step};

/// A record holding the steps `steps` with the outcomes given.
fn at_work(steps: &[(&str, Outcome)]) -> Record {
    Record {
        steps: steps.iter().map(|(id, o)| Step::of(id, *o)).collect(),
        ..Record::default()
    }
}

#[test]
fn a_prompt_accepted_releases_the_second_part_as_pending() {
    let mut rec = at_work(&[("a", Outcome::Passed), ("b", Outcome::Waits)]);
    assert!(rec.release().is_empty(), "no prompt is accepted yet");
    rec.accepted = true;
    assert_eq!(rec.release(), ["b"]);
    assert_eq!(rec.outcome("b"), Some(Outcome::Pending));
}

#[test]
fn a_start_that_binds_keeps_the_sources_of_the_starts_that_wait_and_its_own_first() {
    // Mutation: a record begun afresh with its own source alone drops `resume`; one that keeps
    // every source keeps `clear` of the run before.
    let mut rec = at_work(&[("a", Outcome::Passed)]);
    rec.run = 3;
    rec.sources = vec!["clear".to_string()];
    for (token, source) in [("one", "startup"), ("two", "resume")] {
        rec.sources.push(source.to_string());
        rec.waiting.push(super::record::Waiting {
            token:  token.to_string(),
            source: source.to_string(),
        });
    }
    rec.afresh("one", Some("startup"));
    assert_eq!(rec.run, 4);
    assert_eq!(rec.sources, ["startup", "resume"]);
    assert!(rec.steps.is_empty());
    assert!(rec.waiting.is_empty(), "the kept sources wait no more");
    // A waiting start that binds after it finds its entry gone and still puts its source first.
    rec.afresh("two", Some("resume"));
    assert_eq!(rec.sources, ["resume"]);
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
    assert!(
        !text.contains("running"),
        "no running mark is written: {text}"
    );
    assert_eq!(Record::parse(&text), Ok(rec));
    // A record written before the run count, its running mark read and dropped.
    let earlier = Record::parse("running = true\nsources = [\"startup\"]\n").unwrap();
    assert_eq!(earlier.run, 0);
    assert_eq!(earlier.sources, ["startup"]);
    for (what, text) in [
        ("an empty text", ""),
        ("neither a run count nor a running mark", "sources = []\n"),
        ("a running mark of another type", "running = 1\n"),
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

/// `at_work` with the removals `removals` holding the outcomes given.
fn removing(removals: &[(&str, Outcome)], steps: &[(&str, Outcome)]) -> Record {
    Record {
        removals: removals
            .iter()
            .map(|(id, o)| {
                super::removed::Removal {
                    outcome: *o,
                    ..super::removed::Removal::pending(id)
                }
            })
            .collect(),
        ..at_work(steps)
    }
}

// Mutation: a state that reads the steps alone answers passed for the first, failed by the step for
// the second and passed for the third; an `unfinished` that reads the steps alone fails the fourth.
#[test]
fn a_removal_counts_in_the_record_s_state_as_a_step_does_and_before_the_steps() {
    use super::record::State;
    let failed = removing(&[("r", Outcome::Failed)], &[("a", Outcome::Passed)]);
    assert_eq!(failed.state(), State::RemovalFailed("r".into()));
    let both = removing(&[("r", Outcome::Failed)], &[("a", Outcome::Failed)]);
    assert_eq!(both.state(), State::RemovalFailed("r".into()));
    let running = removing(&[("r", Outcome::Running)], &[("a", Outcome::Passed)]);
    assert_eq!(running.state(), State::Running);
    assert!(running.unfinished());
    let passed = removing(&[("r", Outcome::Passed)], &[("a", Outcome::Passed)]);
    assert_eq!(passed.state(), State::Passed);
}

// Mutation: a run that ended marking no removal left has a later process take it, which fails the
// first assertion; one that names the step it was at before the removal fails the second.
#[test]
fn a_removal_owed_by_a_run_that_ended_is_left_and_named_where_the_run_was() {
    let mut rec = removing(&[("r", Outcome::Running)], &[("a", Outcome::Pending)]);
    rec.removals[0].outcome = Outcome::Pending;
    assert_eq!(rec.left_by_an_ended_run().as_deref(), Some("r"));
    assert!(rec.next_removal().is_none(), "no later process takes it");
    assert!(rec.unfinished(), "it stays owed until a start binds");
}

// Mutation: a run that ended marking no listing left fails the first assertion over a pending
// listing, which a later process would take, and the second over a running one.
#[test]
fn a_removal_listing_owed_by_a_run_that_ended_is_left_as_a_removal_is() {
    for owed in [Outcome::Pending, Outcome::Running] {
        let mut rec = removing(&[("r", Outcome::Passed)], &[("a", Outcome::Pending)]);
        rec.found = Some(super::removed::Found {
            outcome: owed,
            ..super::removed::Found::pending()
        });
        rec.left_by_an_ended_run();
        assert!(
            !rec.listing_pending(),
            "{owed:?}: no later process takes it"
        );
        assert!(
            rec.found.as_ref().is_some_and(|f| f.left),
            "{owed:?}: it is marked left"
        );
        assert!(
            rec.unfinished(),
            "{owed:?}: it stays owed until a start binds"
        );
    }
}
