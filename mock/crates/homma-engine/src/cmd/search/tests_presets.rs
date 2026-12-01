//! Presets and filters: a declared row composed with the flags, handed to the command as flags, and
//! every refusal surfacing with its field and value.

use clap::CommandFactory;
use homma_api::SearchConfig;

use super::discover::Place;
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

/// The flags `asked` hands the command, between the limit and the words.
fn handed(asked: &Asked) -> Vec<String> {
    let place = Place::at("a".to_string(), "/w/a.sqlite".into());
    let all = command::args(&[&place], asked, 10);
    let from = all.iter().position(|a| a.starts_with("--limit=")).unwrap() + 1;
    let to = all.iter().position(|a| a == "--").unwrap();
    all[from .. to].to_vec()
}

#[test]
fn a_declared_preset_row_is_read_and_handed_over_as_a_listing() {
    let table = search("[presets.notes]\nunder = [\"docs/\"]\nnewest = true\n");
    let asked = compose(&[], Some("notes"), &table, Vec::new()).unwrap();
    assert!(asked.lists());
    assert_eq!(asked.filters(), vec!["newest=true", "under=docs/"]);
    assert_eq!(handed(&asked), texts(&["--newest", "--under=docs/"]));
    // THE CONTROL: the same row with words is a question.
    let asked = compose(&["note"], Some("notes"), &table, Vec::new()).unwrap();
    assert!(!asked.lists());
    assert_eq!(handed(&asked), texts(&["--newest", "--under=docs/"]));
}

#[test]
fn a_flag_replaces_a_presets_field_and_adds_one_it_lacks() {
    let table = SearchConfig::default();
    let bare = compose(&[], Some("fresh"), &table, Vec::new()).unwrap();
    assert_eq!(handed(&bare), texts(&["--newest", "--since=2d"]));
    // A wider `since` replaces the preset's.
    let wide = compose(&[], Some("fresh"), &table, vec![("since", texts(&["29d"]))]).unwrap();
    assert_eq!(wide.fields, vec![
        ("newest".to_string(), texts(&["true"])),
        ("since".to_string(), texts(&["29d"])),
    ]);
    assert_eq!(handed(&wide), texts(&["--newest", "--since=29d"]));
    // A flag set false takes the preset's flag off, and is said as given.
    let unordered = compose(&[], Some("fresh"), &table, vec![(
        "newest",
        texts(&["false"]),
    )])
    .unwrap();
    assert_eq!(handed(&unordered), texts(&["--since=2d"]));
    assert_eq!(unordered.filters(), vec!["newest=false", "since=2d"]);
    // A class added to a preset joins it.
    let human = compose(&[], Some("fresh"), &table, vec![(
        "class",
        texts(&["human"]),
    )])
    .unwrap();
    assert_eq!(human.filters(), vec![
        "newest=true",
        "since=2d",
        "class=human"
    ]);
    assert_eq!(
        handed(&human),
        texts(&["--newest", "--since=2d", "--class=human"])
    );
}

#[test]
fn every_value_is_handed_over_as_the_flag_of_its_field_with_the_text_given() {
    // A field, its row as TOML, and the flags it is handed as.
    let cases: [(&str, &str, &[&str]); 6] = [
        ("colour", "\"red\"", &["--colour=red"]),
        ("class", "[\"nope\"]", &["--class=nope"]),
        ("since", "\"yesterday\"", &["--since=yesterday"]),
        ("newest", "\"maybe\"", &["--newest=maybe"]),
        ("under", "[\"\"]", &["--under="]),
        ("since", "[\"2d\", \"3d\"]", &["--since=2d", "--since=3d"]),
    ];
    for (field, row, flags) in cases {
        let table = search(&format!("[presets.p]\n{field} = {row}\n"));
        let from_row = compose(&[], Some("p"), &table, Vec::new()).unwrap();
        assert_eq!(handed(&from_row), texts(flags), "{field}");
        // The same flags, whichever way the value came.
        let values = from_row.fields[0].1.clone();
        let from_flag = compose(&["w"], None, &table, vec![(field, values)]).unwrap();
        assert_eq!(handed(&from_flag), texts(flags), "{field}");
    }
    // An empty list is no flag at all. That the command's refusal of a value surfaces in its words
    // is `tests_command`'s `a_refusal_of_the_command_is_the_searchs_refusal_in_its_words`.
    let table = search("[presets.p]\nunder = []\n");
    assert!(handed(&compose(&["w"], Some("p"), &table, Vec::new()).unwrap()).is_empty());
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
fn the_shipped_fresh_is_the_listing_of_the_last_three_days() {
    let shipped = compose(&[], Some("fresh"), &SearchConfig::default(), Vec::new()).unwrap();
    // Since two days before today, newest first.
    assert_eq!(shipped.fields, vec![
        ("newest".to_string(), texts(&["true"])),
        ("since".to_string(), texts(&["2d"])),
    ]);
    assert!(shipped.only.is_empty());
    assert!(shipped.lists());
}

#[test]
fn a_declared_fresh_replaces_the_shipped_one_whole() {
    let table = search("[presets.fresh]\nsince = \"6d\"\n");
    let asked = compose(&[], Some("fresh"), &table, Vec::new()).unwrap();
    assert_eq!(asked.fields, vec![("since".to_string(), texts(&["6d"]))]);
    assert_eq!(handed(&asked), texts(&["--since=6d"]));
    // THE CONTROL: with none declared the shipped row orders newest first.
    let shipped = compose(&[], Some("fresh"), &SearchConfig::default(), Vec::new()).unwrap();
    assert!(handed(&shipped).contains(&"--newest".to_string()));
}

#[test]
fn the_search_takes_every_field_of_the_command_as_a_flag_and_no_other() {
    // The command's fields, as its `search --help` lists them.
    let fields = ["under", "class", "since", "until", "spoken", "phrase", "newest"];
    let cli = crate::cli::Cli::command();
    let search = cli.find_subcommand("search").unwrap();
    let longs: Vec<&str> = search
        .get_arguments()
        .filter_map(|a| a.get_long())
        .collect();
    for field in fields {
        assert!(longs.contains(&field), "no flag for `{field}`: {longs:?}");
    }
    let own = ["in", "preset", "members", "limit", "summarise", "help"];
    let others: Vec<&str> = longs
        .iter()
        .copied()
        .filter(|l| !own.contains(l) && !fields.contains(l))
        .collect();
    assert!(others.is_empty(), "{others:?}");
    // THE CONTROL: the search's own flags are there, and none is a field.
    for o in own.iter().filter(|o| **o != "help") {
        assert!(longs.contains(o), "{o}: {longs:?}");
        assert!(!fields.contains(o));
    }
}

#[test]
fn a_declared_preset_no_run_takes_has_its_kinds_checked_when_the_table_is_read() {
    let cfg = |row: &str| {
        homma_core::Config::parse(&format!(
            "[workspace]\nname = \"w\"\n[search.presets.unused]\n{row}\n"
        ))
        .unwrap()
    };
    // A value of no text, refused by homma, names the preset though no run takes it.
    let e = discover::search_config(&cfg("since = 3"), false)
        .unwrap_err()
        .to_string();
    assert!(e.contains("`unused`") && e.contains("`since`"), "{e}");
    // A misspelled field is the command's to refuse, when a run takes it.
    assert!(discover::search_config(&cfg("undr = [\"docs/\"]"), false).is_ok());
    // THE CONTROL: a row that reads is taken, and the table with it.
    let read = discover::search_config(&cfg("under = [\"docs/\"]"), false).unwrap();
    assert!(read.presets.contains_key("unused"));
}
