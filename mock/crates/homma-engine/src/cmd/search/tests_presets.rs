//! Presets and filters: a declared row composed with the flags, handed to the index crate, and every
//! refusal surfacing with its field and value.

use clap::CommandFactory;
use homma_api::SearchConfig;
use homma_api::config::tables::LISTING_LIMIT;
use muisti::layer::Narrowing;
use muisti::repo::DocClass;

use super::discover::Place;
use super::tests_fresh::{NOW, at, built, built_as, fresh, paths, planted, repository};
use super::*;

/// The `[search]` table `text` declares.
fn search(text: &str) -> SearchConfig {
    let value: toml::Value = toml::from_str(text).unwrap();
    value.try_into().unwrap()
}

/// What `words`, the preset `preset` of `table` and `flags` ask, over every index.
fn compose(
    words: &[&str],
    preset: Option<&str>,
    table: &SearchConfig,
    flags: Vec<(&str, Vec<String>)>,
) -> anyhow::Result<Asked> {
    let words: Vec<String> = words.iter().map(|w| (*w).to_string()).collect();
    Asked::compose(&words, preset, table, flags, Vec::new())
}

fn texts(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| (*v).to_string()).collect()
}

/// A repository with a note under `docs/` and one beside it, both committed yesterday.
fn docs_and_beside(t: &std::path::Path) -> Place {
    let dir = t.join("d");
    repository(&dir, &[
        (
            "docs/kept.md",
            "# Kept note\n\nunder docs\n",
            "2026-11-21T10:00:00Z",
        ),
        (
            "beside.md",
            "# Beside note\n\nnot under docs\n",
            "2026-11-21T11:00:00Z",
        ),
    ]);
    Place::at("d".to_string(), built(&dir))
}

/// What `asked` lists or answers of `places`, at the limit the run gives.
fn run_over(places: &[Place], asked: &Asked) -> SearchOut {
    ask(places, asked, asked.limit(None, LISTING_LIMIT), at(NOW))
}

#[test]
fn a_declared_preset_row_is_read_and_applied_as_a_listing() {
    let t = tempfile::tempdir().unwrap();
    let places = vec![docs_and_beside(t.path())];
    let table = search("[presets.notes]\nunder = [\"docs/\"]\nnewest = true\n");
    let asked = compose(&[], Some("notes"), &table, Vec::new()).unwrap();
    assert!(asked.lists());
    assert_eq!(asked.filters(), vec!["newest=true", "under=docs/"]);
    let out = run_over(&places, &asked);
    let files: Vec<&str> = paths(&out)
        .into_iter()
        .filter(|p| !p.starts_with(".git/"))
        .collect();
    assert_eq!(files, vec!["docs/kept.md"], "{:?}", paths(&out));
    // The crate keeps the commit that changed a path under the prefix, and no other.
    let commits: Vec<&str> = out
        .hits
        .iter()
        .filter(|h| h.path.starts_with(".git/"))
        .map(|h| h.excerpt.as_str())
        .collect();
    assert_eq!(commits, vec!["add docs/kept.md"]);
    assert_eq!(out.preset.as_deref(), Some("notes"));
    // THE CONTROL: a listing with no prefix holds the file beside it too.
    let wide = compose(&[], None, &table, vec![("newest", texts(&["true"]))]).unwrap();
    let listed = run_over(&places, &wide);
    let got = paths(&listed);
    assert!(
        got.contains(&"beside.md") && got.contains(&"docs/kept.md"),
        "{got:?}"
    );
}

#[test]
fn words_with_a_preset_narrow_the_question() {
    let t = tempfile::tempdir().unwrap();
    let places = vec![docs_and_beside(t.path())];
    let table = search("[presets.notes]\nunder = [\"docs/\"]\n");
    let asked = compose(&["note"], Some("notes"), &table, Vec::new()).unwrap();
    assert!(!asked.lists());
    let out = run_over(&places, &asked);
    assert!(!out.hits.is_empty());
    assert!(
        out.hits.iter().all(|h| h.path.starts_with("docs/")),
        "{:?}",
        paths(&out)
    );
    // A question keeps its rank order and carries no age, preset or no.
    assert!(out.hits.iter().all(|h| h.age.is_none()));
    assert!(
        out.brief().contains("\"note\" kept by the preset `notes`"),
        "{}",
        out.brief()
    );
    // THE CONTROL: the same words with no preset reach the file beside it.
    let plain = run_over(&places, &Asked::words("note"));
    assert!(paths(&plain).contains(&"beside.md"), "{:?}", paths(&plain));
}

#[test]
fn a_flag_replaces_a_presets_field_and_adds_one_it_lacks() {
    let t = tempfile::tempdir().unwrap();
    let places = vec![planted(t.path(), "r")];
    let table = SearchConfig::default();
    // The shipped three days miss the file of three weeks back.
    let bare = compose(&[], Some("fresh"), &table, Vec::new()).unwrap();
    assert!(!paths(&run_over(&places, &bare)).contains(&"old.md"));
    // A wider `since` replaces the preset's and reaches it.
    let wide = compose(&[], Some("fresh"), &table, vec![("since", texts(&["29d"]))]).unwrap();
    assert_eq!(wide.fields, vec![
        ("newest".to_string(), texts(&["true"])),
        ("since".to_string(), texts(&["29d"])),
    ]);
    assert!(paths(&run_over(&places, &wide)).contains(&"old.md"));
    // A flag set false takes the preset's flag off, and is said as given.
    let unordered = compose(&[], Some("fresh"), &table, vec![(
        "newest",
        texts(&["false"]),
    )])
    .unwrap();
    assert!(!unordered.narrowing.newest());
    assert!(bare.narrowing.newest());
    assert_eq!(unordered.filters(), vec!["newest=false", "since=2d"]);
}

#[test]
fn a_class_flag_added_to_a_preset_keeps_that_class_and_leaves_out_the_rest() {
    let t = tempfile::tempdir().unwrap();
    // One repository indexed as research, one as human writing, both changed yesterday.
    let research = planted(t.path(), "r");
    let dir = t.path().join("h");
    repository(&dir, &[(
        "said.md",
        "# Said\n\nwritten by a person yesterday\n",
        "2026-11-21T10:00:00Z",
    )]);
    let human = Place::at("h".to_string(), built_as(&dir, DocClass::Human));
    let places = vec![research, human];
    let asked = compose(&[], Some("fresh"), &SearchConfig::default(), vec![(
        "class",
        texts(&["human"]),
    )])
    .unwrap();
    assert_eq!(asked.filters(), vec![
        "newest=true",
        "since=2d",
        "class=human"
    ]);
    let out = run_over(&places, &asked);
    assert!(paths(&out).contains(&"said.md"), "{:?}", paths(&out));
    assert!(
        out.hits.iter().all(|h| h.class.as_deref() == Some("human")),
        "{:?}",
        paths(&out)
    );
    // THE CONTROL: the research file of the same day is left out, and is there without the flag.
    assert!(!paths(&out).contains(&"new.md"), "{:?}", paths(&out));
    let bare = compose(&[], Some("fresh"), &SearchConfig::default(), Vec::new()).unwrap();
    let all = run_over(&places, &bare);
    assert!(
        paths(&all).contains(&"new.md") && paths(&all).contains(&"said.md"),
        "{:?}",
        paths(&all)
    );
}

#[test]
fn in_replaces_a_presets_in_and_narrows_the_places() {
    let table = search("[presets.one]\nin = [\"a\"]\nnewest = true\n");
    let words: Vec<String> = Vec::new();
    let preset = Asked::compose(&words, Some("one"), &table, Vec::new(), Vec::new()).unwrap();
    assert_eq!(preset.only, vec!["a"]);
    let flag = Asked::compose(&words, Some("one"), &table, Vec::new(), vec![
        "b".to_string(),
    ])
    .unwrap();
    assert_eq!(flag.only, vec!["b"]);
    // The places a run asks are the ones its `in` names.
    let places = vec![
        Place::at("a".to_string(), "a.sqlite".into()),
        Place::at("b".to_string(), "b.sqlite".into()),
    ];
    let names = |only: &[String]| -> Vec<String> {
        discover::narrowed(places.clone(), only)
            .unwrap()
            .into_iter()
            .map(|p| p.name)
            .collect()
    };
    assert_eq!(names(&preset.only), vec!["a"]);
    assert_eq!(names(&flag.only), vec!["b"]);
    // THE CONTROL: a preset with no `in` asks every index.
    let every = compose(&[], Some("fresh"), &table, Vec::new()).unwrap();
    assert!(every.only.is_empty());
    assert_eq!(names(&every.only), vec!["a", "b"]);
}

/// The crate's own words after homma's prefix.
fn crates_words(e: &anyhow::Error) -> String {
    let text = e.to_string();
    text.split_once(": ")
        .map_or(text.clone(), |(_, w)| w.to_string())
}

#[test]
fn every_refusal_of_the_crate_surfaces_with_its_field_and_value_from_a_row_and_a_flag_alike() {
    // A field, its row as TOML, the values a flag gives, and the words the refusal must hold.
    let cases: [(&str, &str, Vec<String>, &[&str]); 11] = [
        ("colour", "\"red\"", texts(&["red"]), &["colour"]),
        ("class", "[\"nope\"]", texts(&["nope"]), &["class", "nope"]),
        ("since", "\"yesterday\"", texts(&["yesterday"]), &[
            "yesterday",
        ]),
        ("until", "\"2026-02-30\"", texts(&["2026-02-30"]), &[
            "2026-02-30",
        ]),
        ("newest", "\"maybe\"", texts(&["maybe"]), &[
            "newest", "maybe",
        ]),
        ("under", "[]", Vec::new(), &["under"]),
        ("under", "[\"\"]", texts(&[""]), &["under"]),
        ("spoken", "\"maybe\"", texts(&["maybe"]), &[
            "spoken", "maybe",
        ]),
        ("phrase", "\"maybe\"", texts(&["maybe"]), &[
            "phrase", "maybe",
        ]),
        ("until", "\"soon\"", texts(&["soon"]), &["soon"]),
        ("since", "[\"2d\", \"3d\"]", texts(&["2d", "3d"]), &[
            "since", "2",
        ]),
    ];
    for (field, row, flag, words) in cases {
        let table = search(&format!("[presets.p]\n{field} = {row}\n"));
        let from_row = compose(&[], Some("p"), &table, Vec::new()).unwrap_err();
        let from_flag = compose(&["w"], None, &table, vec![(field, flag)]).unwrap_err();
        for w in words {
            assert!(from_row.to_string().contains(w), "{field}: {from_row}");
            assert!(from_flag.to_string().contains(w), "{field}: {from_flag}");
        }
        assert!(from_row.to_string().contains("`p`"), "{from_row}");
        // The same refusal in the same words, whichever way the value came.
        assert_eq!(crates_words(&from_row), crates_words(&from_flag), "{field}");
    }
    // THE CONTROL: the same fields with good values compose.
    let table = search(
        "[presets.p]\nclass = [\"human\"]\nsince = \"3d\"\nuntil = \"2026-02-28\"\nnewest = \
         \"true\"\nunder = [\"docs/\"]\nspoken = false\nphrase = \"true\"\n",
    );
    assert!(compose(&[], Some("p"), &table, Vec::new()).is_ok());
}

#[test]
fn a_value_with_no_text_is_refused_naming_the_preset_the_field_and_the_value() {
    for (row, value) in [("since = 3", "3"), ("under = [1]", "[1]"), ("class = { a = \"b\" }", "a")]
    {
        let table = search(&format!("[presets.p]\n{row}\n"));
        let e = compose(&[], Some("p"), &table, Vec::new())
            .unwrap_err()
            .to_string();
        let field = row.split(' ').next().unwrap();
        assert!(e.contains("`p`"), "{e}");
        assert!(e.contains(&format!("`{field}`")), "{e}");
        assert!(e.contains(value), "{e}");
    }
    // THE CONTROL: a boolean and a list of text have their text.
    let table = search("[presets.p]\nnewest = true\nclass = [\"human\", \"canon\"]\n");
    let asked = compose(&[], Some("p"), &table, Vec::new()).unwrap();
    assert_eq!(asked.filters(), vec!["class=human,canon", "newest=true"]);
}

#[test]
fn a_name_no_preset_carries_is_refused_with_the_presets_there_are() {
    let table = search("[presets.notes]\nnewest = true\n");
    let e = compose(&[], Some("nope"), &table, Vec::new())
        .unwrap_err()
        .to_string();
    assert!(e.contains("`nope`"), "{e}");
    assert!(e.contains("fresh, notes"), "{e}");
    // THE CONTROL: both names it gives are taken.
    assert!(compose(&[], Some("notes"), &table, Vec::new()).is_ok());
    assert!(compose(&[], Some("fresh"), &table, Vec::new()).is_ok());
}

#[test]
fn a_search_with_no_words_no_preset_and_no_filter_is_refused() {
    let table = SearchConfig::default();
    assert!(compose(&[], None, &table, Vec::new()).is_err());
    assert!(compose(&["  "], None, &table, Vec::new()).is_err());
    // THE CONTROL: any one of the three is enough.
    assert!(compose(&["w"], None, &table, Vec::new()).is_ok());
    assert!(compose(&[], Some("fresh"), &table, Vec::new()).is_ok());
    assert!(compose(&[], None, &table, vec![("newest", texts(&["true"]))]).is_ok());
    // The argument parser lets a bare search through; the refusal is the composition's.
    let bare = <crate::cli::Cli as clap::Parser>::try_parse_from(["homma-engine", "search"]);
    assert!(matches!(
        bare.unwrap().command,
        crate::cli::Command::Search { ref words, preset: None, .. } if words.is_empty()
    ));
}

#[test]
fn the_shipped_fresh_is_the_listing_of_the_last_three_days() {
    let t = tempfile::tempdir().unwrap();
    let places = vec![planted(t.path(), "r")];
    let shipped = compose(&[], Some("fresh"), &SearchConfig::default(), Vec::new()).unwrap();
    // Since two days before today, newest first.
    assert_eq!(
        shipped.narrowing,
        Narrowing::from_row([("newest", vec!["true"]), ("since", vec!["2d"])]).unwrap()
    );
    assert!(shipped.only.is_empty());
    let out = run_over(&places, &shipped);
    assert!(paths(&out).contains(&"new.md"));
    // THE CONTROL: a window of one day, today alone, does not reach yesterday.
    assert!(!paths(&run_over(&places, &fresh(1))).contains(&"new.md"));
}

#[test]
fn a_declared_fresh_replaces_the_shipped_one_whole() {
    let table = search("[presets.fresh]\nsince = \"6d\"\n");
    let asked = compose(&[], Some("fresh"), &table, Vec::new()).unwrap();
    assert_eq!(asked.fields, vec![("since".to_string(), texts(&["6d"]))]);
    assert!(!asked.narrowing.newest());
    // THE CONTROL: with none declared the shipped row orders newest first.
    let shipped = compose(&[], Some("fresh"), &SearchConfig::default(), Vec::new()).unwrap();
    assert!(shipped.narrowing.newest());
}

#[test]
fn the_search_takes_every_field_of_the_crate_as_a_flag_and_no_other() {
    let cli = crate::cli::Cli::command();
    let search = cli.find_subcommand("search").unwrap();
    let longs: Vec<&str> = search
        .get_arguments()
        .filter_map(|a| a.get_long())
        .collect();
    for field in Narrowing::FIELDS {
        assert!(longs.contains(&field), "no flag for `{field}`: {longs:?}");
    }
    // And no other: every flag but the search's own is a field of the crate.
    let own = ["in", "preset", "members", "limit", "summarise", "help"];
    let others: Vec<&str> = longs
        .iter()
        .copied()
        .filter(|l| !own.contains(l) && !Narrowing::FIELDS.contains(l))
        .collect();
    assert!(others.is_empty(), "{others:?}");
    // THE CONTROL: the search's own flags are there, and none is a field.
    for o in own.iter().filter(|o| **o != "help") {
        assert!(longs.contains(o), "{o}: {longs:?}");
        assert!(!Narrowing::FIELDS.contains(o));
    }
}

#[test]
fn a_flag_parsed_bare_is_true_and_takes_a_value_only_after_an_equals() {
    let parse = |args: &[&str]| {
        let all: Vec<&str> = ["homma-engine", "search"]
            .iter()
            .chain(args)
            .copied()
            .collect();
        <crate::cli::Cli as clap::Parser>::try_parse_from(all)
            .unwrap()
            .command
    };
    assert!(matches!(
        parse(&["--spoken", "word"]),
        crate::cli::Command::Search { spoken: Some(ref v), ref words, .. }
            if v == "true" && words == &["word"]
    ));
    assert!(matches!(
        parse(&["--preset", "p", "--newest=false"]),
        crate::cli::Command::Search { newest: Some(ref v), ref preset, .. }
            if v == "false" && preset.as_deref() == Some("p")
    ));
    assert!(matches!(
        parse(&["--class", "human,canon", "--class", "design"]),
        crate::cli::Command::Search { ref class, ref words, .. }
            if class == &["human", "canon", "design"] && words.is_empty()
    ));
    // THE CONTROL: with no flag a word is a question and nothing is set.
    assert!(matches!(
        parse(&["word"]),
        crate::cli::Command::Search { spoken: None, newest: None, ref class, .. } if class.is_empty()
    ));
}

#[test]
fn a_declared_preset_no_run_takes_is_checked_when_the_table_is_read() {
    let cfg = |row: &str| {
        homma_core::Config::parse(&format!(
            "[workspace]\nname = \"w\"\n[search.presets.unused]\n{row}\n"
        ))
        .unwrap()
    };
    // A misspelled field, refused by the index crate, names the preset though no run takes it.
    let e = discover::search_config(&cfg("undr = [\"docs/\"]"), false)
        .unwrap_err()
        .to_string();
    assert!(e.contains("`unused`") && e.contains("undr"), "{e}");
    // A value of no text, refused by homma, the same.
    let e = discover::search_config(&cfg("since = 3"), false)
        .unwrap_err()
        .to_string();
    assert!(e.contains("`unused`") && e.contains("`since`"), "{e}");
    // THE CONTROL: a row that reads is taken, and the table with it.
    let read = discover::search_config(&cfg("under = [\"docs/\"]"), false).unwrap();
    assert!(read.presets.contains_key("unused"));
}
