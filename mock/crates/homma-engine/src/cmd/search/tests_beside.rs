//! What stands beside a question's hits: each preset's top hits apart, none of them given twice, no
//! filter of the run over them, and the names and places that are refused or cannot be asked.

use homma_api::SearchConfig;

use super::current::Brought;
use super::discover::{self, Place};
use super::tests_alone::ask;
use super::tests_fresh::{NOW, at, built, repository};
use super::*;

const WHEN: &str = "2026-11-21T10:00:00Z";

/// The `[search]` table of a workspace whose rules are the index `rules`, two hits of them beside.
const TABLE: &str = "beside = [\"rules\"]\nbeside_limit = 2\n\n[presets.rules]\nin = [\"rules\"]\n";

fn search(text: &str) -> SearchConfig {
    let value: toml::Value = toml::from_str(text).unwrap();
    value.try_into().unwrap()
}

/// An index of notes and one of three rules, a rule and a note on lanterns among them.
fn notes_and_rules(t: &std::path::Path) -> Vec<Place> {
    let (notes, rules) = (t.join("notes"), t.join("rules"));
    repository(&notes, &[
        (
            "lantern.md",
            "# A lantern\n\nthe lantern of the pier\n",
            WHEN,
        ),
        ("oar.md", "# An oar\n\nthe oar of the boat\n", WHEN),
    ]);
    repository(&rules, &[
        ("lit.md", "# A lantern is lit at dusk\n\nlantern\n", WHEN),
        ("kept.md", "# A lantern is kept dry\n\nlantern\n", WHEN),
        ("hung.md", "# A lantern is hung high\n\nlantern\n", WHEN),
    ]);
    vec![
        Place::at("notes".to_string(), built(&notes)),
        Place::at("rules".to_string(), built(&rules)),
    ]
}

/// What a run of `asked` over the indexes named in it gives, and the groups of `table` beside it.
fn run_over(places: &[Place], table: &SearchConfig, asked: &Asked) -> (SearchOut, String) {
    let beside = Beside::named(table, asked, |_| Ok(places.to_vec()));
    let main = discover::narrowed(places.to_vec(), &asked.only).unwrap();
    let mut brought = Brought::waiting(0);
    let mut out = super::ask(&main, asked, 10, at(NOW), &mut brought);
    out.beside = beside.of(&out.hits, &out.indexes, at(NOW), &mut brought);
    let mut text = Vec::new();
    crate::output::HumanRender::render_human(&out, &mut text).unwrap();
    (out, String::from_utf8(text).unwrap())
}

fn asked(table: &SearchConfig, words: &str, preset: Option<&str>, only: &[&str]) -> Asked {
    let words: Vec<String> = words.split_whitespace().map(str::to_string).collect();
    let only = only.iter().map(|n| (*n).to_string()).collect();
    Asked::compose(&words, preset, table, Vec::new(), only).unwrap()
}

// Mutation that fails it: the group left out of the answer, its limit not held, or its hits put among
// the others.
#[test]
fn a_question_with_a_rule_on_its_subject_shows_the_rules_apart_and_at_most_the_limit() {
    let t = tempfile::tempdir().unwrap();
    let places = notes_and_rules(t.path());
    let table = search(TABLE);
    let (out, text) = run_over(&places, &table, &asked(&table, "lantern", None, &["notes"]));
    assert!(out.hits.iter().all(|h| h.index == "notes"));
    assert!(!out.hits.is_empty());
    let [group] = &out.beside[..] else { panic!("{:?}", out.beside) };
    assert_eq!(group.preset, "rules");
    assert_eq!(group.hits.len(), 2, "{group:?}");
    assert!(group.hits.iter().all(|h| h.index == "rules"));
    let (hits, rest) = text.split_once("BESIDE, by the preset `rules`").unwrap();
    assert!(!hits.contains("is lit") && !hits.contains("is kept") && !hits.contains("is hung"));
    assert!(rest.contains("INDEXES"), "{rest}");
    // THE CONTROL: with none named nothing stands beside, in the text or the JSON.
    let bare = SearchConfig::default();
    let (none, text) = run_over(&places, &bare, &asked(&bare, "lantern", None, &["notes"]));
    assert!(none.beside.is_empty() && !text.contains("BESIDE"));
    assert!(serde_json::to_value(&none).unwrap().get("beside").is_none());
}

// Mutation that fails it: the hits of the main list not taken off, or taken off after the limit, which
// leaves the group short.
#[test]
fn a_hit_of_the_main_list_is_not_given_again_and_the_group_is_filled_past_it() {
    let t = tempfile::tempdir().unwrap();
    let places = notes_and_rules(t.path());
    let table = search(TABLE);
    let question = asked(&table, "lantern", None, &["rules"]);
    let beside = Beside::named(&table, &question, |_| Ok(places.clone()));
    let main = discover::narrowed(places, &question.only).unwrap();
    let one = ask(&main, &question, 1, at(NOW));
    let [held] = &one.hits[..] else { panic!("{:?}", one.hits) };
    let groups = beside.of(&one.hits, &one.indexes, at(NOW), &mut Brought::waiting(0));
    assert_eq!(groups[0].hits.len(), 2, "{groups:?}");
    assert!(
        groups[0]
            .hits
            .iter()
            .all(|h| (&h.path, h.line) != (&held.path, held.line)),
        "{groups:?}"
    );
}

// Mutation that fails it: the copies asked of one of the two hits alone, which gives a passage again
// where the other names it.
#[test]
fn a_copy_of_a_hit_of_the_main_list_is_not_given_again_whichever_index_leads() {
    let t = tempfile::tempdir().unwrap();
    let (one, two) = (t.path().join("one"), t.path().join("two"));
    let copied = "# A lantern\n\nthe lantern of the pier is lit at dusk by the keeper\n";
    for at in [&one, &two] {
        repository(at, &[("lantern.md", copied, WHEN)]);
    }
    let places = [
        Place::at("one".to_string(), built(&one)),
        Place::at("two".to_string(), built(&two)),
    ];
    let table = search("beside = [\"both\"]\n[presets.both]\nin = [\"one\", \"two\"]\n");
    // THE CONTROL: asked together the two are one hit, which names the other as its copy.
    let (both, _) = run_over(
        &places,
        &SearchConfig::default(),
        &asked(&table, "lantern", None, &[]),
    );
    assert!(
        both.hits.iter().any(|h| !h.copies.is_empty()),
        "{:?}",
        both.hits
    );
    for index in ["one", "two"] {
        let (out, _) = run_over(&places, &table, &asked(&table, "lantern", None, &[index]));
        assert!(!out.hits.is_empty());
        assert!(out.beside[0].hits.is_empty(), "{index}: {:?}", out.beside);
    }
}

// Mutation that fails it: the run's own fields handed on to a group, which keeps nothing of it here.
#[test]
fn a_filter_of_the_run_narrows_the_hits_and_no_group() {
    let t = tempfile::tempdir().unwrap();
    let places = notes_and_rules(t.path());
    let table = search(TABLE);
    let question = Asked::compose(
        &["lantern".to_string()],
        None,
        &table,
        vec![("under", vec!["nowhere/".to_string()])],
        Vec::new(),
    )
    .unwrap();
    let (out, _) = run_over(&places, &table, &question);
    assert!(out.hits.is_empty(), "{:?}", out.hits);
    assert_eq!(out.beside[0].hits.len(), 2);
}

// Mutation that fails it: a group asked beside a listing, or the preset a run took asked twice.
#[test]
fn nothing_stands_beside_a_listing_and_the_preset_taken_is_no_group() {
    let t = tempfile::tempdir().unwrap();
    let places = notes_and_rules(t.path());
    let table = search(TABLE);
    let (listed, _) = run_over(&places, &table, &asked(&table, "", Some("rules"), &[]));
    assert!(listed.listing && listed.beside.is_empty());
    let (took, _) = run_over(
        &places,
        &table,
        &asked(&table, "lantern", Some("rules"), &[]),
    );
    assert!(!took.hits.is_empty() && took.beside.is_empty());
}

// Mutation that fails it: a group with no hit printed as a heading with nothing under it, or one that
// could not be asked passed over in silence.
#[test]
fn a_group_with_no_hit_is_an_empty_list_and_one_not_asked_says_why() {
    let t = tempfile::tempdir().unwrap();
    let mut places = notes_and_rules(t.path());
    let table = search(TABLE);
    let (out, text) = run_over(&places, &table, &asked(&table, "oar", None, &["notes"]));
    assert!(!text.contains("BESIDE"), "{text}");
    let json = serde_json::to_value(&out).unwrap();
    assert_eq!(json["beside"][0]["preset"], "rules");
    assert_eq!(json["beside"][0]["hits"], serde_json::json!([]));
    places[1] = Place::at("rules".to_string(), t.path().join("nowhere.sqlite"));
    let (_, text) = run_over(&places, &table, &asked(&table, "lantern", None, &["notes"]));
    assert!(
        text.contains("BESIDE, by the preset `rules`\n  not asked: rules: "),
        "{text}"
    );
}

// Mutation that fails it: a preset of no index refusing the whole question, which leaves every search
// of a workspace with nothing.
#[test]
fn a_group_whose_index_is_not_there_says_so_and_the_question_is_answered() {
    let t = tempfile::tempdir().unwrap();
    let places = notes_and_rules(t.path());
    let table = search("beside = [\"gone\"]\n[presets.gone]\nin = [\"nowhere\"]\n");
    let (out, text) = run_over(&places, &table, &asked(&table, "lantern", None, &["notes"]));
    assert!(!out.hits.is_empty());
    assert!(
        text.contains("BESIDE, by the preset `gone`\n  not asked: no index is named `nowhere`"),
        "{text}"
    );
}

// Mutation that fails it: the hits of one group not taken off the next, or a name asked twice.
#[test]
fn two_groups_give_no_hit_twice_and_a_name_listed_twice_is_one_group() {
    let t = tempfile::tempdir().unwrap();
    let places = notes_and_rules(t.path());
    let table = search(
        "beside = [\"rules\", \"again\", \"rules\"]\nbeside_limit = 2\n[presets.rules]\nin = \
         [\"rules\"]\n[presets.again]\nin = [\"rules\"]\n",
    );
    let (out, _) = run_over(&places, &table, &asked(&table, "lantern", None, &["notes"]));
    let named: Vec<&str> = out.beside.iter().map(|g| g.preset.as_str()).collect();
    assert_eq!(named, ["rules", "again"]);
    let mut given: Vec<_> = out
        .beside
        .iter()
        .flat_map(|g| &g.hits)
        .map(|h| (h.path.clone(), h.line))
        .collect();
    let all = given.len();
    given.sort();
    given.dedup();
    assert_eq!((given.len(), all), (all, 2 + out.beside[1].hits.len()));
    assert!(!out.beside[1].hits.is_empty());
}

// Mutation that fails it: a group handed a run of its own by the answer, or an index brought current again
// by a group after the question or a group before it did.
#[test]
fn an_index_is_brought_current_once_in_a_run() {
    let t = tempfile::tempdir().unwrap();
    let places = notes_and_rules(t.path());
    let table = search(
        "beside = [\"one\"]\nbeside_limit = 9\n[presets.one]\nin = [\"rules\", \"notes\"]\n",
    );
    let question = asked(&table, "lantern", None, &["notes"]);
    let beside = Beside::named(&table, &question, |_| Ok(places.clone()));
    let main = discover::narrowed(places.clone(), &question.only).unwrap();
    let written = |dir: &str, name: &str| {
        let text = format!("# A lantern of the {dir} in {name}\n\nlantern\n");
        std::fs::write(t.path().join(dir).join(name), text).unwrap();
    };
    let gives = |out: &SearchOut, name: &str| {
        let groups = out.beside.iter().flat_map(|g| &g.hits);
        out.hits.iter().chain(groups).any(|h| h.path == name)
    };
    let mut brought = Brought::waiting(0);
    let answer = |brought: &mut Brought| {
        super::answer::<crate::cmd::summary::call::Asked>(
            &main,
            &question,
            10,
            &beside,
            None,
            at(NOW),
            brought,
        )
    };
    super::ask(&main, &question, 10, at(NOW), &mut brought);
    // The run has asked the notes, and not yet the rules.
    written("notes", "late.md");
    written("rules", "new.md");
    let out = answer(&mut brought);
    assert!(!gives(&out, "late.md"), "{out:?}");
    assert!(gives(&out, "new.md"), "{out:?}");
    // The group has asked the rules, so what comes to them after it is not read either.
    written("rules", "later.md");
    let out = answer(&mut brought);
    assert!(!gives(&out, "later.md"), "{out:?}");
    // THE CONTROL: a run of its own reads all three.
    let out = answer(&mut Brought::waiting(0));
    for name in ["late.md", "new.md", "later.md"] {
        assert!(gives(&out, name), "{name}: {out:?}");
    }
}

// Mutation that fails it: a group that asked an index behind its files passed over in silence, where it holds
// no hit above all, or one the answer has a line of said twice.
#[test]
fn a_group_says_which_of_its_indexes_are_behind_where_the_answer_does_not() {
    use super::tests_current::{Other, built as corpus, write};
    let t = tempfile::tempdir().unwrap();
    let (notes, rules) = (t.path().join("notes"), t.path().join("rules"));
    write(&notes.join("pier.md"), "# The pier\n\nlantern\n");
    write(&rules.join("oar.md"), "# An oar\n\noar\n");
    let places = [
        Place::at(
            "notes".to_string(),
            corpus(&notes, &mut muisti::repo::Words),
        ),
        // Of another model, so it is never brought current.
        Place::at("rules".to_string(), corpus(&rules, &mut Other)),
    ];
    let table = search(TABLE);
    let of_notes = asked(&table, "lantern", None, &["notes"]);
    // THE CONTROL: with every file held as it is there is nothing to say of the rules.
    let (out, text) = run_over(&places, &table, &of_notes);
    assert!(
        out.beside[0].behind.is_empty() && !text.contains("BESIDE"),
        "{text}"
    );
    write(&rules.join("lit.md"), "# Lit at dusk\n\nlantern\n");
    let (out, text) = run_over(&places, &table, &of_notes);
    assert!(out.beside[0].hits.is_empty());
    assert!(
        text.contains(
            "BESIDE, by the preset `rules`\n  rules: behind by 1 file, not brought current: "
        ),
        "{text}"
    );
    let json = serde_json::to_value(&out).unwrap();
    assert_eq!(
        json["beside"][0]["behind"].as_array().unwrap().len(),
        1,
        "{json}"
    );
    let (out, _) = run_over(&places, &table, &asked(&table, "lantern", None, &[]));
    assert_eq!(out.indexes.len(), 2);
    assert!(out.beside[0].behind.is_empty(), "{out:?}");
}

// Mutation that fails it: the names of `beside` not checked where the table is read.
#[test]
fn a_name_no_preset_carries_is_refused_where_the_table_is_read() {
    let table = search("beside = [\"ruels\"]\n[presets.rules]\nin = [\"rules\"]\n");
    let refused = format!("{:#}", preset::check_declared(&table).unwrap_err());
    assert!(
        refused.contains("`beside` under `[search]`") && refused.contains("`ruels`"),
        "{refused}"
    );
    assert!(refused.contains("rules"), "{refused}");
    preset::check_declared(&search(TABLE)).unwrap();
}
