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

/// What `--fresh <days>` asks: the shipped preset `fresh` over the last `days` counting today.
pub(super) fn fresh(days: u32) -> Asked {
    let (preset, since) = crate::cli::preset_of(None, Some(Some(window(days))));
    let flags = since.map(|s| ("since", vec![s])).into_iter().collect();
    Asked::compose(
        &[],
        preset.as_deref(),
        &SearchConfig::default(),
        flags,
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

/// The repository index of `dir`, built with its history read, beside it.
pub(super) fn built(dir: &Path) -> PathBuf {
    let file = dir.with_extension("index").join("search.sqlite");
    let mut index = RepoIndex::open(&file).unwrap();
    index
        .refresh(&[Root::walked(dir, "", DocClass::Research)], Some(dir))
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
        "newest".to_string(),
        "since 2d".to_string()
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
            "nothing any index holds is kept by the preset `fresh` (`newest`, `since 0d`)\n"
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

#[test]
fn a_corpus_is_listed_by_its_own_days_and_an_undated_document_is_outside_every_window() {
    let t = tempfile::tempdir().unwrap();
    let file = t.path().join("corpus.sqlite");
    let mut store = Store::open(&file, Header::new("words", std::num::NonZeroUsize::MIN)).unwrap();
    store
        .upsert(
            &muisti::Source::new("one.md", "# One\n\nsaturation\n".as_bytes()),
            &mut Words,
        )
        .unwrap();
    drop(store);
    let places = vec![Place::at("corpus".to_string(), file), planted(t.path(), "r")];
    let out = list(&places, 3, None, at(NOW));
    // The corpus is asked, and its one document carries no day, so no window holds it.
    assert!(out.indexes[0].answered, "{:?}", out.indexes[0].notes);
    assert!(out.hits.iter().all(|h| h.index == "r"), "{:?}", paths(&out));
    // THE CONTROL: the repository beside it is listed and answered.
    assert!(out.indexes[1].answered);
    assert!(paths(&out).contains(&"new.md"));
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
fn the_limit_bounds_a_listing_and_none_lists_up_to_the_listing_limit() {
    let t = tempfile::tempdir().unwrap();
    let places = vec![planted(t.path(), "r")];
    let all = list(&places, 30, None, at(NOW));
    // THE CONTROL: with no limit every file and commit of the window is there.
    assert_eq!(all.hits.len(), 4, "{:?}", paths(&all));
    let one = list(&places, 30, Some(1), at(NOW));
    assert_eq!(paths(&one), paths(&all)[.. 1].to_vec());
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
            .contains("everything the preset `fresh` (`newest`, `since 2d`) keeps across"),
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
fn fresh_parses_bare_or_with_a_number_and_takes_words_before_it() {
    let parse = |args: &[&str]| {
        crate::cli::Cli::try_parse_from(
            ["homma-engine", "search"]
                .iter()
                .chain(args)
                .copied()
                .collect::<Vec<_>>(),
        )
    };
    // Bare, it is the preset as declared, with no days of its own.
    assert!(matches!(
        parse(&["--fresh"]).unwrap().command,
        crate::cli::Command::Search {
            fresh: Some(None),
            limit: None,
            ..
        }
    ));
    assert_eq!(
        crate::cli::preset_of(None, Some(None)),
        (Some("fresh".to_string()), None)
    );
    // With a number, the last so many days counting today.
    assert!(matches!(
        parse(&["--fresh", "7"]).unwrap().command,
        crate::cli::Command::Search {
            fresh: Some(Some(n)),
            ..
        } if n.get() == 7
    ));
    assert_eq!(
        crate::cli::preset_of(None, Some(Some(window(7)))),
        (Some("fresh".to_string()), Some("6d".to_string()))
    );
    assert_eq!(
        crate::cli::preset_of(None, Some(Some(window(1))))
            .1
            .as_deref(),
        Some("0d")
    );
    assert!(parse(&["--fresh", "0"]).is_err());
    // Words go before it, or after its number, and narrow the listing into a question.
    assert!(matches!(
        parse(&["word", "--fresh"]).unwrap().command,
        crate::cli::Command::Search { fresh: Some(None), ref words, .. } if words == &["word"]
    ));
    assert!(parse(&["--fresh", "3", "word"]).is_ok());
    // THE CONTROL: a word right after it is read as its days and refused, it takes no second
    // preset nor a `--since` beside its own, and a search with nothing asked is refused.
    assert!(parse(&["--fresh", "word"]).is_err());
    assert!(parse(&["--fresh", "--preset", "other"]).is_err());
    assert!(parse(&["--fresh", "3", "--since", "1d"]).is_err());
    assert!(parse(&[]).is_err());
    assert!(matches!(
        parse(&["word"]).unwrap().command,
        crate::cli::Command::Search {
            fresh: None,
            preset: None,
            ..
        }
    ));
    assert_eq!(
        crate::cli::preset_of(Some("p"), None),
        (Some("p".to_string()), None)
    );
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
        one.brief().contains("`since 0d`) keeps across"),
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
            && json["filters"][1] == "since 0d",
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
