//! What a search hands the command, what it reads back, each refusal, and how each state the
//! command gives an index is said on its line.

use std::time::SystemTime;

use homma_api::SearchConfig;

use super::command::{self, State};
use super::discover::Place;
use super::tests::{answer_of, answers, current_index, hit, unasked};
use super::*;

fn texts(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| (*v).to_string()).collect()
}

#[test]
fn the_command_is_handed_every_open_place_the_version_the_limit_the_filters_and_the_words() {
    let places = [
        Place::at("a".to_string(), "/w/a.sqlite".into()),
        Place {
            shut: Some("no clone at /w/m".to_string()),
            ..Place::at("m".to_string(), "/w/m".into())
        },
        Place::at("b".to_string(), "/w/b.sqlite".into()),
    ];
    let asked = Asked::compose(
        &texts(&["how", "it", "works"]),
        None,
        &SearchConfig::default(),
        vec![
            ("under", texts(&["docs/", "mock/"])),
            ("class", texts(&["human,canon"])),
            ("since", texts(&["7d"])),
            ("spoken", texts(&["true"])),
            ("newest", texts(&["false"])),
            ("phrase", texts(&["maybe"])),
        ],
        Vec::new(),
    )
    .unwrap();
    let mut handed = Vec::new();
    ask(&places, &asked, 25, SystemTime::now(), |args| {
        handed = args.to_vec();
        Ok(answer_of(Vec::new(), vec![
            current_index("a"),
            current_index("b"),
        ]))
    })
    .unwrap();
    assert_eq!(
        handed,
        texts(&[
            "search",
            "--index=a=/w/a.sqlite",
            "--index=b=/w/b.sqlite",
            "--refresh",
            "--json=1",
            "--limit=25",
            "--under=docs/",
            "--under=mock/",
            "--class=human,canon",
            "--since=7d",
            "--spoken",
            "--phrase=maybe",
            "--",
            "how it works",
        ])
    );
}

#[test]
fn with_no_place_to_hand_over_the_command_is_not_run() {
    let shut = [Place {
        shut: Some("no clone at /w/m".to_string()),
        ..Place::at("m".to_string(), "/w/m".into())
    }];
    let out = ask(
        &shut,
        &Asked::words("anything"),
        10,
        SystemTime::now(),
        |_| -> Result<command::Answer, String> { panic!("the command was run") },
    )
    .unwrap();
    assert!(!out.indexes[0].answered);
    assert_eq!(out.indexes[0].notes, vec!["no clone at /w/m".to_string()]);
}

#[test]
fn a_refusal_of_the_command_is_the_searchs_refusal_in_its_words() {
    let places = [Place::at("a".to_string(), "/w/a.sqlite".into())];
    let e = ask(&places, &Asked::words("x"), 10, SystemTime::now(), |_| {
        Err("muisti: `--phrase` takes no value".to_string())
    })
    .unwrap_err();
    assert_eq!(e.to_string(), "muisti: `--phrase` takes no value");
}

#[test]
fn only_the_version_homma_reads_is_read_and_every_other_answer_is_refused_saying_why() {
    let good = serde_json::json!({
        "output": 1, "words": "x", "listing": false, "today": 20000,
        "reads": {"crate": "0.1.0", "chunker": 3, "extraction": 2},
        "embedder": {"model": "potion", "loaded": true, "why": null},
        "hits": [{"index": "a", "path": "p.md", "line": 2, "class": null, "day": 19999,
                  "changed": null, "excerpt": "e", "rank": 1, "score": 0.25,
                  "copies": [{"index": "b", "path": "q.md"}]}],
        "indexes": [{"name": "a", "file": "/w/a.sqlite", "answered": true, "documents": 4,
                     "model": "potion", "asked_by": "meaning", "state": {"state": "current"},
                     "caveats": [], "why": null}]
    })
    .to_string();
    let read = command::read("muisti", &good, true, "").unwrap();
    assert_eq!(read.hits[0].copies[0].path, "q.md");
    assert_eq!(read.indexes[0].state, State::Current);
    // The version refusal is said in the command's sentence, and wins over the exit status.
    let refusal = r#"{"output":1,"asked":2,"refused":"the caller reads a newer shape"}"#;
    let e = command::read("muisti", refusal, false, "").unwrap_err();
    assert!(
        e.contains("writes output version 1 and homma reads 2")
            && e.contains("the caller reads a newer shape"),
        "{e}"
    );
    // A run that failed with no answer says what it said on stderr.
    let e = command::read("muisti", "", false, "muisti: no flag `--undr`\n").unwrap_err();
    assert_eq!(e, "muisti: no flag `--undr`");
    let e = command::read("muisti", "", false, "  ").unwrap_err();
    assert!(e.contains("failed and said nothing"), "{e}");
    // An answer of another version, or no answer at all, is refused and never read in part.
    let other = good.replacen("\"output\":1", "\"output\":2", 1);
    assert!(
        command::read("muisti", &other, true, "")
            .unwrap_err()
            .contains("output version 2")
    );
    let e = command::read("muisti", "hits: none", true, "").unwrap_err();
    assert!(e.contains("not output version 1"), "{e}");
}

#[test]
fn a_command_that_is_not_installed_is_named_with_where_it_comes_from() {
    let t = tempfile::tempdir().unwrap();
    let e = command::run("muisti-not-here-at-all", t.path(), &texts(&["search"])).unwrap_err();
    assert!(
        e.contains("`muisti-not-here-at-all`") && e.contains("the stand-up installs it"),
        "{e}"
    );
}

#[cfg(unix)]
#[test]
fn the_command_is_run_in_the_root_and_its_answer_read() {
    use std::os::unix::fs::PermissionsExt;
    let t = tempfile::tempdir().unwrap();
    let script = t.path().join("stand-in");
    // Prints its working directory and arguments as the words of an answer of no index.
    std::fs::write(
        &script,
        "#!/bin/sh\nprintf '{\"output\":1,\"words\":\"%s %s\",\"listing\":false,\"today\":1,\"embedder\":{\"model\":\"m\",\"loaded\":true,\"why\":null},\
         \"hits\":[],\"indexes\":[]}' \"$(pwd)\" \"$*\"\n",
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let root = t.path().canonicalize().unwrap();
    let got = command::run(
        script.to_str().unwrap(),
        &root,
        &texts(&["search", "--", "x"]),
    )
    .unwrap();
    assert_eq!(got.words, format!("{} search -- x", root.display()));
}

fn line(state: State, answered: bool, build: Option<&str>) -> IndexOut {
    let place = match build {
        Some(b) => Place::at("a".to_string(), "/w/a.sqlite".into()).built_by(b.to_string()),
        None => Place::at("a".to_string(), "/w/a.sqlite".into()),
    };
    let said = if answered {
        command::Index {
            state,
            ..current_index("a")
        }
    } else {
        unasked("a", state, "the command's words")
    };
    index_out(&place, Some(&said), SystemTime::now())
}

#[test]
fn each_state_the_command_gives_is_said_on_the_line() {
    let said = |o: &IndexOut| o.currency.as_ref().map(current::Currency::said);
    assert_eq!(
        said(&line(State::Current, true, None)).as_deref(),
        Some("current")
    );
    let moved = line(
        State::Refreshed {
            added:   2,
            changed: 1,
            removed: 0,
            commits: 3,
        },
        true,
        None,
    );
    assert_eq!(
        said(&moved).as_deref(),
        Some("brought current: 2 added, 1 changed, 0 removed, 3 commits read")
    );
    let behind = line(
        State::Behind {
            files:   4,
            commits: 0,
            why:     Some("its vectors are of another model".to_string()),
        },
        true,
        None,
    );
    assert_eq!(
        said(&behind).as_deref(),
        Some("behind by 4 files, not brought current: its vectors are of another model")
    );
    // A file that records no definition names the command that writes one, where it is known.
    let unknown = State::Unknown {
        why: "it records no definition".to_string(),
    };
    assert_eq!(
        said(&line(unknown.clone(), true, Some("`muisti index` in /w"))).as_deref(),
        Some(
            "how far behind is not known: it records no definition; `muisti index` in /w writes one"
        )
    );
    assert_eq!(
        said(&line(unknown, true, None)).as_deref(),
        Some("how far behind is not known: it records no definition")
    );
    // Not asked: the command's words first, then what moves it.
    let not_built = line(State::NotBuilt, false, Some("`muisti index` in /w"));
    assert!(!not_built.answered && not_built.currency.is_none());
    assert_eq!(
        not_built.notes,
        texts(&["the command's words", "built by `muisti index` in /w"])
    );
    let refused = line(
        State::Refused {
            why: "the command's words".to_string(),
        },
        false,
        Some("b"),
    );
    assert_eq!(refused.notes, texts(&["the command's words"]));
    let older = line(
        State::OtherFormat {
            field:  "chunker".to_string(),
            stored: 2,
            reads:  3,
        },
        false,
        Some("`muisti index` in /w"),
    );
    assert!(
        older.notes[1]
            .starts_with("written again by `muisti index` in /w; the command reads chunker 3")
    );
    let newer = line(
        State::OtherFormat {
            field:  "extraction".to_string(),
            stored: 5,
            reads:  3,
        },
        false,
        None,
    );
    assert!(newer.notes[1].starts_with("the command reads extraction 3; a command built"));
    // THE CONTROL: the same versions on both sides add nothing past the command's words.
    let same = line(
        State::OtherFormat {
            field:  "chunker".to_string(),
            stored: 3,
            reads:  3,
        },
        false,
        None,
    );
    assert_eq!(same.notes.len(), 1);
}

#[test]
fn an_index_asked_by_meaning_says_so_and_one_the_command_did_not_name_did_not_answer() {
    let place = Place::at("a".to_string(), "/w/a.sqlite".into());
    let meaning = command::Index {
        asked_by: Some("meaning".to_string()),
        ..current_index("a")
    };
    assert!(index_out(&place, Some(&meaning), SystemTime::now()).meaning);
    assert!(!index_out(&place, Some(&current_index("a")), SystemTime::now()).meaning);
    let silent = index_out(&place, None, SystemTime::now());
    assert!(!silent.answered);
    assert_eq!(silent.notes, texts(&["the command said nothing of it"]));
}

#[test]
fn a_listing_dates_each_hit_by_the_day_it_changed_and_ages_it_from_the_commands_today() {
    let places = [Place::at("a".to_string(), "/w/a.sqlite".into())];
    let mut changed = hit("a", "new.md", "New");
    changed.changed = Some(19_998);
    changed.day = Some(19_000);
    let listing = Asked::compose(
        &[],
        None,
        &SearchConfig::default(),
        vec![("newest", texts(&["true"]))],
        Vec::new(),
    )
    .unwrap();
    assert!(listing.lists());
    let out = ask(
        &places,
        &listing,
        1,
        SystemTime::now(),
        answers(answer_of(vec![changed.clone()], vec![current_index("a")])),
    )
    .unwrap();
    assert_eq!(out.hits[0].date.as_deref(), Some("2024-10-02"));
    assert_eq!(out.hits[0].age.as_deref(), Some("2 days ago"));
    // A listing at its limit may have been cut, and says so.
    assert_eq!(out.cut, Some(1));
    // THE CONTROL: a question dates a hit by the day it was written and gives no age.
    let out = ask(
        &places,
        &Asked::words("new"),
        10,
        SystemTime::now(),
        answers(answer_of(vec![changed], vec![current_index("a")])),
    )
    .unwrap();
    assert_eq!(out.hits[0].date.as_deref(), Some("2022-01-08"));
    assert_eq!(out.hits[0].age, None);
    assert_eq!(out.cut, None);
}

#[test]
fn an_answer_the_command_printed_reads_field_for_field() {
    // Printed by the command over an index, its paths and text then replaced by neutral ones.
    let recorded = include_str!("fixtures/answer-v1.json");
    let read = command::read("muisti", recorded, true, "").unwrap();
    assert_eq!(read.output, command::OUTPUT);
    assert_eq!((read.today, read.listing), (20_788, false));
    assert_eq!(read.embedder, command::Embedder {
        model:  "bge-small-en-v1.5".to_string(),
        loaded: true,
        why:    None,
    });
    assert_eq!(read.hits.len(), 2);
    assert_eq!(
        (read.hits[0].line, read.hits[0].rank, read.hits[0].changed),
        (55, 1, Some(20_786))
    );
    assert_eq!(read.indexes[0].asked_by.as_deref(), Some("words"));
    assert_eq!(read.indexes[0].state, State::Behind {
        files:   16,
        commits: 0,
        why:     None,
    });
}

#[test]
fn a_place_whose_name_holds_an_equals_sign_is_not_handed_over() {
    let places = [
        Place::at("a=b".to_string(), "/w/ab.sqlite".into()),
        Place::at("c".to_string(), "/w/c.sqlite".into()),
    ];
    let mut handed = Vec::new();
    let out = ask(&places, &Asked::words("x"), 10, SystemTime::now(), |args| {
        handed = args.to_vec();
        Ok(answer_of(Vec::new(), vec![current_index("c")]))
    })
    .unwrap();
    assert!(!handed.iter().any(|a| a.contains("a=b")), "{handed:?}");
    assert!(!out.indexes[0].answered);
    assert!(
        out.indexes[0].notes[0].contains("holds `=`"),
        "{:?}",
        out.indexes[0].notes
    );
    // THE CONTROL: the other place is handed over and answers.
    assert!(handed.contains(&"--index=c=/w/c.sqlite".to_string()));
    assert!(out.indexes[1].answered);
}

#[test]
fn an_embedder_that_did_not_load_is_said_on_every_line_the_command_answered() {
    let places = [
        Place::at("a".to_string(), "/w/a.sqlite".into()),
        Place::at("gone".to_string(), "/w/gone.sqlite".into()),
    ];
    let mut said = answer_of(Vec::new(), vec![
        current_index("a"),
        unasked("gone", State::NotBuilt, "not built"),
    ]);
    said.embedder = command::Embedder {
        model:  "bge-small-en-v1.5".to_string(),
        loaded: false,
        why:    Some("no model file".to_string()),
    };
    let out = ask(
        &places,
        &Asked::words("x"),
        10,
        SystemTime::now(),
        answers(said),
    )
    .unwrap();
    assert!(
        out.indexes[0].notes.contains(
            &"asked by its words: `bge-small-en-v1.5` did not load: no model file".to_string()
        ),
        "{:?}",
        out.indexes[0].notes
    );
    // An index not asked says nothing of the embedder.
    assert!(
        !out.indexes[1]
            .notes
            .iter()
            .any(|n| n.contains("did not load"))
    );
    // THE CONTROL: with the embedder loaded no line says so.
    let loaded = ask(
        &places,
        &Asked::words("x"),
        10,
        SystemTime::now(),
        answers(answer_of(Vec::new(), vec![current_index("a")])),
    )
    .unwrap();
    assert!(
        !loaded.indexes[0]
            .notes
            .iter()
            .any(|n| n.contains("did not load"))
    );
}

#[test]
fn a_refusal_under_a_preset_names_the_preset_before_the_commands_words() {
    let places = [Place::at("a".to_string(), "/w/a.sqlite".into())];
    let asked = Asked::compose(
        &[],
        Some("fresh"),
        &SearchConfig::default(),
        Vec::new(),
        Vec::new(),
    )
    .unwrap();
    let e = ask(&places, &asked, 10, SystemTime::now(), |_| {
        Err("muisti: `--since` holds no day".to_string())
    })
    .unwrap_err();
    assert_eq!(
        e.to_string(),
        "the search under the preset `fresh`: muisti: `--since` holds no day"
    );
}
