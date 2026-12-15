//! A listing of what changed in the last days, the shipped preset `fresh`, over planted
//! repositories with dated commits.

use std::cell::Cell;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use clap::Parser;
use homma_api::config::tables::LISTING_LIMIT;
use homma_api::{SearchConfig, SummaryConfig};
use muisti::repo::{DocClass, RepoIndex, Root, Words};
use muisti::{Header, Store};

use super::current::Currency;
use super::discover::Place;
use super::*;
use crate::output::HumanRender;

pub(super) fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// The moment `at` names, an RFC 3339 instant.
pub(super) fn at(when: &str) -> SystemTime {
    let t: jiff::Timestamp = when.parse().unwrap();
    SystemTime::UNIX_EPOCH + Duration::from_secs(u64::try_from(t.as_second()).unwrap())
}

/// The day the listings below are made on.
pub(super) const NOW: &str = "2026-11-22T12:00:00Z";

/// A window of `n` days, at least one.
pub(super) fn window(n: u32) -> NonZeroU32 {
    NonZeroU32::new(n).unwrap()
}

/// What `--preset fresh --since <days - 1>d` asks: the shipped preset `fresh` over the last `days`
/// counting today.
pub(super) fn fresh(days: u32) -> Asked {
    let since = format!("{}d", window(days).get() - 1);
    Asked::compose(
        &[],
        Some("fresh"),
        &SearchConfig::default(),
        vec![("since", vec![since])],
        Vec::new(),
    )
    .unwrap()
}

/// [`ask`] of [`fresh`] over a window of `days`, at the limit the run gives.
pub(super) fn list(
    places: &[Place],
    days: u32,
    limit: Option<usize>,
    now: SystemTime,
) -> SearchOut {
    let asked = fresh(days);
    ask(places, &asked, asked.limit(limit, LISTING_LIMIT), now)
}

/// [`answer`] of [`fresh`] over a window of `days`.
pub(super) fn answer_fresh<M: crate::cmd::summary::OneShot>(
    places: &[Place],
    days: u32,
    limit: Option<usize>,
    summarise: Option<(&SummaryConfig, &M)>,
    now: SystemTime,
) -> SearchOut {
    let asked = fresh(days);
    answer(
        places,
        &asked,
        asked.limit(limit, LISTING_LIMIT),
        summarise,
        now,
    )
}

/// Commit everything under `dir` with `message`, authored and committed at `when`.
pub(super) fn commit(dir: &Path, message: &str, when: &str) {
    for args in [&["add", "."][..], &["commit", "-q", "-m", message][..]] {
        let ok = std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
            .args(args)
            .env("GIT_AUTHOR_DATE", when)
            .env("GIT_COMMITTER_DATE", when)
            .output()
            .unwrap()
            .status
            .success();
        assert!(ok, "git {args:?}");
    }
}

/// A repository at `dir` with `files` committed one commit each, at the instant beside each.
pub(super) fn repository(dir: &Path, files: &[(&str, &str, &str)]) {
    std::fs::create_dir_all(dir).unwrap();
    let ok = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["init", "-q"])
        .status()
        .unwrap()
        .success();
    assert!(ok);
    for (path, text, when) in files {
        write(&dir.join(path), text);
        commit(dir, &format!("add {path}"), when);
    }
}

/// The repository index of `dir`, built with its history read, beside it, its files research.
pub(super) fn built(dir: &Path) -> PathBuf {
    built_as(dir, DocClass::Research)
}

/// The repository index of `dir`, built with its history read, beside it, its files of `class`.
pub(super) fn built_as(dir: &Path, class: DocClass) -> PathBuf {
    let file = dir.with_extension("index").join("search.sqlite");
    let mut index = RepoIndex::open(&file).unwrap();
    index
        .refresh(&[Root::walked(dir, "", class)], Some(dir))
        .unwrap();
    file
}

/// A repository with a file from three weeks back and one from yesterday, indexed.
pub(super) fn planted(t: &Path, name: &str) -> Place {
    let dir = t.join(name);
    repository(&dir, &[
        (
            "old.md",
            "# Old note\n\nwritten long ago\n",
            "2026-11-01T10:00:00Z",
        ),
        (
            "new.md",
            "# New note\n\nwritten yesterday\n",
            "2026-11-21T10:00:00Z",
        ),
    ]);
    Place::at(name.to_string(), built(&dir))
}

pub(super) fn paths(out: &SearchOut) -> Vec<&str> {
    out.hits.iter().map(|h| h.path.as_str()).collect()
}

#[test]
fn a_listing_holds_what_changed_in_the_window_and_the_commits_of_it() {
    let t = tempfile::tempdir().unwrap();
    let places = vec![planted(t.path(), "r")];
    let out = list(&places, 3, None, at(NOW));
    let got = paths(&out);
    assert!(got.contains(&"new.md"), "{got:?}");
    let commits: Vec<&HitOut> = out
        .hits
        .iter()
        .filter(|h| h.path.starts_with(".git/"))
        .collect();
    assert_eq!(commits.len(), 1, "{got:?}");
    assert_eq!(commits[0].excerpt, "add new.md");
    assert_eq!(commits[0].date.as_deref(), Some("2026-11-21"));
    assert_eq!(out.preset.as_deref(), Some("fresh"));
    assert_eq!(out.filters, vec![
        "newest=true".to_string(),
        "since=2d".to_string()
    ]);
    // THE CONTROL: what changed three weeks back is not in a window of three days.
    assert!(!got.contains(&"old.md"), "{got:?}");
    // and it is in one of thirty, with its commit.
    let wide = list(&places, 30, None, at(NOW));
    assert!(paths(&wide).contains(&"old.md"), "{:?}", paths(&wide));
    assert_eq!(
        wide.hits
            .iter()
            .filter(|h| h.path.starts_with(".git/"))
            .count(),
        2
    );
}

#[test]
fn a_window_counts_today_as_its_first_day() {
    let t = tempfile::tempdir().unwrap();
    let places = vec![planted(t.path(), "r")];
    // Yesterday is the second day of a window of two.
    assert!(paths(&list(&places, 2, None, at(NOW))).contains(&"new.md"));
    // THE CONTROL: a window one day short of it holds only today, and nothing changed today.
    let one = list(&places, 1, None, at(NOW));
    assert!(one.hits.is_empty(), "{:?}", paths(&one));
    assert!(
        render(&one).contains(
            "nothing any index holds is kept by the preset `fresh` (`newest=true`, `since=0d`)\n"
        ),
        "{}",
        render(&one)
    );
}

#[test]
fn the_newest_comes_first_across_places_and_a_day_keeps_the_place_order() {
    let t = tempfile::tempdir().unwrap();
    let a = t.path().join("a");
    repository(&a, &[("a.md", "# A\n\nfrom a\n", "2026-11-20T10:00:00Z")]);
    let b = t.path().join("b");
    repository(&b, &[("b.md", "# B\n\nfrom b\n", "2026-11-22T09:00:00Z")]);
    let c = t.path().join("c");
    repository(&c, &[("c.md", "# C\n\nfrom c\n", "2026-11-20T11:00:00Z")]);
    let places = vec![
        Place::at("a".to_string(), built(&a)),
        Place::at("b".to_string(), built(&b)),
        Place::at("c".to_string(), built(&c)),
    ];
    let out = list(&places, 5, None, at(NOW));
    let files: Vec<(&str, &str)> = out
        .hits
        .iter()
        .filter(|h| !h.path.starts_with(".git/"))
        .map(|h| (h.index.as_str(), h.path.as_str()))
        .collect();
    // b changed today and comes first though it is the second place.
    assert_eq!(files, vec![("b", "b.md"), ("a", "a.md"), ("c", "c.md")]);
    // THE CONTROL: a and c changed the same day, and keep the order the places came in.
    let reversed = vec![places[2].clone(), places[1].clone(), places[0].clone()];
    let out = list(&reversed, 5, None, at(NOW));
    let files: Vec<&str> = out
        .hits
        .iter()
        .filter(|h| !h.path.starts_with(".git/"))
        .map(|h| h.index.as_str())
        .collect();
    assert_eq!(files, vec!["b", "c", "a"]);
}

/// The seconds since 1970-01-01 of the instant `when` names.
fn seconds(when: &str) -> i64 {
    when.parse::<jiff::Timestamp>().unwrap().as_second()
}

/// A corpus at `file` holding `one.md`, changed yesterday, and `old.md`, three weeks back.
fn dated_corpus(file: &Path) {
    let mut store = Store::open(file, Header::new("words", std::num::NonZeroUsize::MIN)).unwrap();
    for (path, text, when) in [
        ("one.md", "# One\n\nsaturation\n", "2026-11-21T10:00:00Z"),
        (
            "old.md",
            "# Old\n\nsaturation long ago\n",
            "2026-11-01T10:00:00Z",
        ),
    ] {
        let t = seconds(when);
        let source = muisti::Source::new(path, text.as_bytes())
            .modified(t)
            .fetched(format!("https://example.invalid/{path}"), t);
        store.upsert(&source, &mut Words).unwrap();
    }
}

#[test]
fn a_corpus_is_listed_by_the_day_its_documents_carry() {
    let t = tempfile::tempdir().unwrap();
    let file = t.path().join("corpus.sqlite");
    dated_corpus(&file);
    let places = vec![Place::at("corpus".to_string(), file), planted(t.path(), "r")];
    let out = list(&places, 3, None, at(NOW));
    assert!(out.indexes[0].answered, "{:?}", out.indexes[0].notes);
    let one = out
        .hits
        .iter()
        .find(|h| h.index == "corpus" && h.path == "one.md")
        .unwrap_or_else(|| panic!("{:?}", paths(&out)));
    assert_eq!(one.date.as_deref(), Some("2026-11-21"));
    assert_eq!(one.age.as_deref(), Some("1 day ago"));
    // THE CONTROL: its document of three weeks back is outside the window, and inside a wider one.
    assert!(!paths(&out).contains(&"old.md"), "{:?}", paths(&out));
    assert!(paths(&list(&places, 30, None, at(NOW))).contains(&"old.md"));
}

#[test]
fn a_corpus_asked_under_a_class_or_spoken_says_so_on_its_line() {
    let t = tempfile::tempdir().unwrap();
    let file = t.path().join("corpus.sqlite");
    dated_corpus(&file);
    let places = vec![Place::at("corpus".to_string(), file)];
    for (field, value) in [("class", "human"), ("spoken", "true")] {
        let asked = Asked::compose(
            &[],
            Some("fresh"),
            &SearchConfig::default(),
            vec![(field, vec![value.to_string()])],
            Vec::new(),
        )
        .unwrap();
        let out = ask(&places, &asked, 10, at(NOW));
        assert!(out.hits.is_empty(), "{field}: {:?}", paths(&out));
        assert!(
            out.indexes[0]
                .notes
                .iter()
                .any(|n| n.contains(&format!("`{field}`"))),
            "{field}: {:?}",
            out.indexes[0].notes
        );
    }
    // THE CONTROL: with neither, its line says nothing of them and its document is listed.
    let out = list(&places, 3, None, at(NOW));
    assert!(out.indexes[0].notes.iter().all(|n| !n.contains("`class`")));
    assert!(paths(&out).contains(&"one.md"), "{:?}", paths(&out));
}

#[test]
fn an_index_is_brought_current_before_it_is_listed() {
    let t = tempfile::tempdir().unwrap();
    let place = planted(t.path(), "r");
    let dir = t.path().join("r");
    write(&dir.join("later.md"), "# Later\n\nwritten today\n");
    commit(&dir, "add later.md", "2026-11-22T08:00:00Z");
    let out = list(std::slice::from_ref(&place), 3, None, at(NOW));
    assert!(
        matches!(
            out.indexes[0].currency,
            Some(Currency::Refreshed {
                commits: 1 ..,
                ..
            })
        ),
        "{:?}",
        out.indexes[0].currency
    );
    assert_eq!(
        out.hits[0].age.as_deref(),
        Some("today"),
        "{:?}",
        paths(&out)
    );
    assert!(paths(&out).contains(&"later.md"), "{:?}", paths(&out));
    // THE CONTROL: listed again with nothing committed, no commit is read and the same is listed.
    let again = list(std::slice::from_ref(&place), 3, None, at(NOW));
    assert!(matches!(
        again.indexes[0].currency,
        Some(Currency::Refreshed {
            commits: 0,
            ..
        })
    ));
    assert_eq!(paths(&again), paths(&out));
}

#[test]
fn the_limit_bounds_a_listing_and_says_where_it_cut() {
    let t = tempfile::tempdir().unwrap();
    let places = vec![planted(t.path(), "r")];
    let all = list(&places, 30, None, at(NOW));
    // Every file and commit of the window, under the listing's limit, and nothing said of a cut.
    assert_eq!(all.hits.len(), 4, "{:?}", paths(&all));
    assert_eq!(all.cut, None);
    assert!(
        !render(&all).contains("cut at the limit"),
        "{}",
        render(&all)
    );
    let one = list(&places, 30, Some(1), at(NOW));
    assert_eq!(paths(&one), paths(&all)[.. 1].to_vec());
    // THE CONTROL: at its limit it says it was cut and how to raise it, in the JSON too.
    assert_eq!(one.cut, Some(1));
    let text = render(&one);
    assert!(
        text.contains(
            "cut at the limit, 1: more may be kept, so raise it with `--limit`, or \
             `listing_limit` under `[search]`"
        ),
        "{text}"
    );
    assert_eq!(serde_json::to_value(&one).unwrap()["cut"], 1);
    assert!(serde_json::to_value(&all).unwrap().get("cut").is_none());
}

/// A model that answers with the first hit's place, as a summary line.
struct Echo;

impl crate::cmd::summary::OneShot for Echo {
    fn ask(&self, _: &str, content: &str) -> Result<String, String> {
        let first = content
            .lines()
            .find(|l| l.contains(':'))
            .unwrap_or_default();
        Ok(format!(
            "- {}",
            first.split_whitespace().last().unwrap_or_default()
        ))
    }
}

#[test]
fn a_summarised_listing_at_its_limit_still_says_it_was_cut() {
    let t = tempfile::tempdir().unwrap();
    let places = vec![planted(t.path(), "r")];
    let on = SummaryConfig {
        enabled: true,
        ..SummaryConfig::default()
    };
    let out = answer_fresh(&places, 30, Some(1), Some((&on, &Echo)), at(NOW));
    assert!(out.summary.is_some(), "{:?}", out.summary_note);
    assert_eq!(out.cut, Some(1));
    let text = render(&out);
    assert!(text.contains("cut at the limit, 1: "), "{text}");
    // THE CONTROL: summarised under its limit, nothing is said of a cut.
    let whole = answer_fresh(&places, 30, None, Some((&on, &Echo)), at(NOW));
    assert!(whole.summary.is_some());
    assert!(
        !render(&whole).contains("cut at the limit"),
        "{}",
        render(&whole)
    );
}

#[test]
fn a_question_at_its_limit_says_nothing_of_a_cut() {
    let t = tempfile::tempdir().unwrap();
    let places = vec![planted(t.path(), "r")];
    let asked = Asked::words("note");
    let out = ask(&places, &asked, 1, at(NOW));
    assert_eq!(out.hits.len(), 1, "{:?}", paths(&out));
    assert_eq!(out.cut, None);
    assert!(
        !render(&out).contains("cut at the limit"),
        "{}",
        render(&out)
    );
    assert!(serde_json::to_value(&out).unwrap().get("cut").is_none());
    // THE CONTROL: a listing at the same limit says it.
    assert_eq!(list(&places, 30, Some(1), at(NOW)).cut, Some(1));
}

#[test]
fn a_listing_limit_set_under_search_bounds_a_run_with_no_limit_given() {
    let t = tempfile::tempdir().unwrap();
    let places = vec![planted(t.path(), "r")];
    let value: toml::Value = toml::from_str("listing_limit = 2").unwrap();
    let table: SearchConfig = value.try_into().unwrap();
    let asked = fresh(30);
    let limit = asked.limit(None, table.listing_limit);
    assert_eq!(limit, 2);
    let out = ask(&places, &asked, limit, at(NOW));
    assert_eq!(out.hits.len(), 2, "{:?}", paths(&out));
    assert_eq!(out.cut, Some(2));
    // THE CONTROL: the default table gives the thousand, and every hit of the window.
    let wide = asked.limit(None, SearchConfig::default().listing_limit);
    assert_eq!(wide, 1000);
    assert_eq!(ask(&places, &asked, wide, at(NOW)).hits.len(), 4);
    // A question's limit is its own, whatever the listing's.
    assert_eq!(Asked::words("w").limit(None, table.listing_limit), 10);
}

#[test]
fn an_age_is_said_in_days_before_today() {
    assert_eq!(age(0), "today");
    assert_eq!(age(1), "1 day ago");
    assert_eq!(age(5), "5 days ago");
    let t = tempfile::tempdir().unwrap();
    let out = list(&[planted(t.path(), "r")], 3, None, at(NOW));
    let new = out.hits.iter().find(|h| h.path == "new.md").unwrap();
    assert_eq!(new.age.as_deref(), Some("1 day ago"));
    assert!(render(&out).contains("1 day ago"), "{}", render(&out));
    // THE CONTROL: a question's hits carry no age.
    let asked = ask(
        &[planted(t.path(), "q")],
        &Asked::words("yesterday"),
        10,
        at(NOW),
    );
    assert!(!asked.hits.is_empty());
    assert!(asked.hits.iter().all(|h| h.age.is_none()));
}

/// A model that counts its calls and answers each with one placed line, keeping the brief.
struct Counted(Cell<usize>, std::cell::RefCell<String>);

impl crate::cmd::summary::OneShot for Counted {
    fn ask(&self, system: &str, _: &str) -> Result<String, String> {
        self.0.set(self.0.get() + 1);
        *self.1.borrow_mut() = system.to_string();
        Ok("- new.md:1 a new note".to_string())
    }
}

#[test]
fn a_listing_goes_through_the_pass_with_its_own_brief() {
    let t = tempfile::tempdir().unwrap();
    let places = vec![planted(t.path(), "r")];
    let on = SummaryConfig {
        enabled: true,
        ..SummaryConfig::default()
    };
    let model = Counted(Cell::new(0), std::cell::RefCell::default());
    let out = answer_fresh(&places, 3, None, Some((&on, &model)), at(NOW));
    assert_eq!(model.0.get(), 1);
    assert!(out.summary.is_some());
    assert!(
        model
            .1
            .borrow()
            .contains("everything the preset `fresh` (`newest=true`, `since=2d`) keeps across"),
        "{}",
        model.1.borrow()
    );
    // THE CONTROL: with no pass given the listing is whole and says nothing of a summary.
    let whole = answer_fresh::<Counted>(&places, 3, None, None, at(NOW));
    assert_eq!(model.0.get(), 1);
    assert!(whole.summary.is_none() && whole.summary_note.is_none());
    assert!(render(&whole).contains("new.md"), "{}", render(&whole));
}

#[test]
fn the_shipped_fresh_is_taken_by_name_and_widened_by_since() {
    let parse = |args: &[&str]| {
        crate::cli::Cli::try_parse_from(
            ["homma-engine", "search"]
                .iter()
                .chain(args)
                .copied()
                .collect::<Vec<_>>(),
        )
    };
    // `--preset fresh --since 6d` is the last week counting today, newest first.
    assert!(matches!(
        parse(&["--preset", "fresh", "--since", "6d"]).unwrap().command,
        crate::cli::Command::Search { ref preset, ref since, limit: None, .. }
            if preset.as_deref() == Some("fresh") && since.as_deref() == Some("6d")
    ));
    let week = Asked::compose(
        &[],
        Some("fresh"),
        &SearchConfig::default(),
        vec![("since", vec!["6d".to_string()])],
        Vec::new(),
    )
    .unwrap();
    assert_eq!(
        week.narrowing,
        muisti::layer::Narrowing::from_row([("newest", vec!["true"]), ("since", vec!["6d"])])
            .unwrap()
    );
    assert_eq!(week.filters(), vec!["newest=true", "since=6d"]);
    // Words beside it narrow the listing into a question, wherever they stand.
    assert!(matches!(
        parse(&["word", "--preset", "fresh"]).unwrap().command,
        crate::cli::Command::Search { ref words, .. } if words == &["word"]
    ));
    assert!(matches!(
        parse(&["--preset", "fresh", "word"]).unwrap().command,
        crate::cli::Command::Search { ref words, .. } if words == &["word"]
    ));
    // THE CONTROL: no flag stands for a preset any more.
    assert!(parse(&["--fresh"]).is_err());
    assert!(parse(&["--preset"]).is_err());
}

#[test]
fn a_listing_takes_the_pass_wherever_it_is_on_and_a_question_only_when_asked() {
    let table = |enabled: bool| {
        move || {
            Ok(SummaryConfig {
                enabled,
                ..SummaryConfig::default()
            })
        }
    };
    let listing = fresh(3);
    let question = Asked::words("word");
    // A listing goes through the pass where it is on, without `--summarise`.
    assert!(pass_for(&listing, false, table(true)).unwrap().is_some());
    // THE CONTROL: where it is off the listing is whole and nothing is said of the pass.
    assert!(pass_for(&listing, false, table(false)).unwrap().is_none());
    // Asked for, the pass is given even where off, so it says why.
    assert!(
        pass_for(&listing, true, table(false))
            .unwrap()
            .is_some_and(|s| !s.enabled)
    );
    // A question takes it only when asked, and the table is not read otherwise.
    assert!(
        pass_for(&question, false, || -> anyhow::Result<SummaryConfig> {
            panic!("read")
        })
        .unwrap()
        .is_none()
    );
    assert!(pass_for(&question, true, table(true)).unwrap().is_some());
}

#[test]
fn a_listing_says_its_days_in_their_number_and_is_listed_not_asked() {
    let t = tempfile::tempdir().unwrap();
    let places = vec![planted(t.path(), "r")];
    let one = list(&places, 1, None, at(NOW));
    assert!(
        one.brief().contains("`since=0d`) keeps across"),
        "{}",
        one.brief()
    );
    let text = render(&one);
    assert!(text.contains("listed by the days they changed"), "{text}");
    // THE CONTROL: a question's line says it was asked, and a listing's JSON carries no question.
    let asked = ask(&places, &Asked::words("note"), 10, at(NOW));
    assert!(
        render(&asked).contains("asked by words"),
        "{}",
        render(&asked)
    );
    let json = serde_json::to_value(&one).unwrap();
    assert!(
        json.get("question").is_none()
            && json["preset"] == "fresh"
            && json["filters"][1] == "since=0d",
        "{json}"
    );
    let json = serde_json::to_value(&asked).unwrap();
    assert!(
        json.get("question").is_some()
            && json.get("preset").is_none()
            && json.get("filters").is_none(),
        "{json}"
    );
}

pub(super) fn render(out: &SearchOut) -> String {
    let mut text = Vec::new();
    out.render_human(&mut text).unwrap();
    String::from_utf8(text).unwrap()
}
