//! An index that cannot be brought current: asked as it stands, and said how far behind and why.

use std::time::SystemTime;

use homma_api::SearchConfig;
use muisti::repo::Words;
use muisti::{Embedder, Header, Store};

use super::current::Currency;
use super::discover::Place;
use super::tests_alone::ask;
use super::tests_current::{Other, built, git, line, write};
use super::*;
use crate::output::HumanRender;

#[test]
fn an_index_of_another_model_is_asked_as_it_stands_and_said_behind() {
    let t = tempfile::tempdir().unwrap();
    let dir = t.path().join("c");
    write(&dir.join("a.md"), "# A\n\nsaturation alpha\n");
    let file = built(&dir, &mut Other);
    write(&dir.join("b.md"), "# B\n\nsaturation beta\n");
    let places = vec![Place::at("c".to_string(), file)];
    let out = ask(&places, &Asked::words("saturation"), 10, SystemTime::now());
    let paths: Vec<&str> = out.hits.iter().map(|h| h.path.as_str()).collect();
    // THE CONTROL: what the index held answers, so it was asked; what it did not hold does not.
    assert_eq!(paths, vec!["a.md"]);
    assert!(
        matches!(
            &out.indexes[0].currency,
            Some(Currency::Behind {
                files: 1,
                ..
            })
        ),
        "{:?}",
        out.indexes[0].currency
    );
    let text = line(&out);
    assert!(text.contains("behind by 1 file,"), "{text}");
    assert!(text.contains("`other`"), "{text}");
}

#[test]
fn an_index_recording_no_definition_says_how_far_behind_is_not_known() {
    let t = tempfile::tempdir().unwrap();
    let file = t.path().join("old.sqlite");
    let mut store = Store::open(&file, Header::new("words", std::num::NonZeroUsize::MIN)).unwrap();
    store
        .upsert(
            &muisti::Source::new("one.md", "# One\n\nsaturation\n".as_bytes()),
            &mut Words,
        )
        .unwrap();
    drop(store);
    let places = vec![Place::at("old".to_string(), file)];
    let out = ask(&places, &Asked::words("saturation"), 10, SystemTime::now());
    // THE CONTROL: it still answers from what it holds.
    assert_eq!(out.hits.len(), 1);
    assert!(
        matches!(out.indexes[0].currency, Some(Currency::Unknown { .. })),
        "{:?}",
        out.indexes[0].currency
    );
    assert!(
        line(&out).contains("how far behind is not known"),
        "{}",
        line(&out)
    );
}

#[test]
fn a_refresh_that_fails_gives_its_words_and_the_index_is_asked_as_it_stands() {
    let t = tempfile::tempdir().unwrap();
    let dir = t.path().join("c");
    write(&dir.join("a.md"), "# A\n\nsaturation\n");
    let file = built(&dir, &mut Words);
    // The recorded root is gone, so the refresh under it cannot walk.
    std::fs::rename(&dir, t.path().join("moved")).unwrap();
    let places = vec![Place::at("c".to_string(), file)];
    let out = ask(&places, &Asked::words("saturation"), 10, SystemTime::now());
    // THE CONTROL: what the index held still answers.
    assert_eq!(out.hits.len(), 1);
    // With its root gone the measure cannot walk either, so how far behind is not known, and the
    // line gives both the refresh's words and the measure's.
    let currency = out.indexes[0].currency.clone().unwrap();
    assert!(matches!(currency, Currency::Unknown { .. }), "{currency:?}");
    let text = line(&out);
    assert!(text.contains("how far behind is not known"), "{text}");
    assert!(text.contains("; and measuring it: "), "{text}");
    assert!(
        text.contains(&dir.display().to_string()),
        "the crate's words name the root: {text}"
    );
}

#[test]
fn a_file_recording_no_definition_names_the_command_that_writes_one() {
    let t = tempfile::tempdir().unwrap();
    let file = t.path().join("old.sqlite");
    let mut store = Store::open(&file, Header::new("words", std::num::NonZeroUsize::MIN)).unwrap();
    store
        .upsert(
            &muisti::Source::new("one.md", "# One\n\nsaturation\n".as_bytes()),
            &mut Words,
        )
        .unwrap();
    drop(store);
    let named =
        Place::at("old".to_string(), file.clone()).built_by("`muisti index` in /c".to_string());
    let out = ask(&[named], &Asked::words("saturation"), 10, SystemTime::now());
    assert!(
        line(&out).contains("`muisti index` in /c writes one"),
        "{}",
        line(&out)
    );
    // THE CONTROL: with no command known, none is named.
    let bare = ask(
        &[Place::at("old".to_string(), file)],
        &Asked::words("saturation"),
        10,
        SystemTime::now(),
    );
    assert!(!line(&bare).contains("writes one"), "{}", line(&bare));
}

#[test]
fn an_index_of_another_model_recording_no_definition_names_the_command_that_writes_one() {
    // The crate refuses the refresh for its model first, and only the measure after finds the
    // file records no definition; the command is named all the same.
    let t = tempfile::tempdir().unwrap();
    let file = t.path().join("old.sqlite");
    let mut store = Store::open(&file, Header::new("other", std::num::NonZeroUsize::MIN)).unwrap();
    store
        .upsert(
            &muisti::Source::new("one.md", "# One\n\nsaturation\n".as_bytes()),
            &mut Other,
        )
        .unwrap();
    drop(store);
    let named =
        Place::at("old".to_string(), file.clone()).built_by("`muisti index` in /c".to_string());
    let out = ask(&[named], &Asked::words("saturation"), 10, SystemTime::now());
    let text = line(&out);
    assert!(text.contains("`other`"), "{text}");
    assert!(text.contains("`muisti index` in /c writes one"), "{text}");
    // THE CONTROL: with no command known, none is named.
    let bare = ask(
        &[Place::at("old".to_string(), file)],
        &Asked::words("saturation"),
        10,
        SystemTime::now(),
    );
    assert!(!line(&bare).contains("writes one"), "{}", line(&bare));
}

/// The words embedder's model at a dimension the words embedder does not bring, so a writer of
/// the verb's embedder is refused the file for its header and not for its model.
struct WideWords;

impl Embedder for WideWords {
    fn model(&self) -> &str {
        Words.model()
    }

    fn dimension(&self) -> usize {
        2
    }

    fn fingerprint(&self) -> &str {
        self.model()
    }

    fn embed(&mut self, _: &str, out: &mut [f32]) -> Result<(), muisti::Error> {
        out.fill(0.0);
        Ok(())
    }
}

#[test]
fn a_refresh_refused_while_the_measure_reads_is_said_behind_with_its_words() {
    let t = tempfile::tempdir().unwrap();
    let dir = t.path().join("c");
    write(&dir.join("a.md"), "# A\n\nsaturation alpha\n");
    let file = built(&dir, &mut WideWords);
    write(&dir.join("b.md"), "# B\n\nsaturation beta\n");
    let out = ask(
        &[Place::at("c".to_string(), file)],
        &Asked::words("saturation"),
        10,
        SystemTime::now(),
    );
    // THE CONTROL: what the index held answers, and the file written after it does not.
    let paths: Vec<&str> = out.hits.iter().map(|h| h.path.as_str()).collect();
    assert_eq!(paths, vec!["a.md"]);
    assert!(
        matches!(
            &out.indexes[0].currency,
            Some(Currency::Behind {
                files: 1,
                ..
            })
        ),
        "{:?}",
        out.indexes[0].currency
    );
    let text = line(&out);
    assert!(
        text.contains("behind by 1 file, not brought current: "),
        "{text}"
    );
    assert!(
        text.contains("dimension"),
        "the crate's words on the header: {text}"
    );
    assert!(
        !text.contains("its vectors are"),
        "refused for its header, not its model: {text}"
    );
}

// Mutation that fails it: a history that could not be measured read as one behind by nothing.
#[test]
fn an_index_whose_history_cannot_be_measured_is_not_said_to_be_current() {
    use muisti::repo::{DocClass, RepoIndex, Root};
    let t = tempfile::tempdir().unwrap();
    let dir = t.path().join("r");
    write(&dir.join("a.md"), "# A\n\nsaturation\n");
    git(&dir, &["init", "-q"]);
    git(&dir, &["add", "."]);
    git(&dir, &["commit", "-q", "-m", "first"]);
    let file = t.path().join("r.index/search.sqlite");
    let roots = [Root::walked(&dir, "", DocClass::Research)];
    let mut index = RepoIndex::open_with(&file, std::time::Duration::ZERO, &Other).unwrap();
    index.refresh_with(&roots, Some(&dir), &mut Other).unwrap();
    drop(index);
    let places = vec![Place::at("r".to_string(), file)];
    let said = || {
        line(&ask(
            &places,
            &Asked::words("saturation"),
            10,
            SystemTime::now(),
        ))
    };
    // THE CONTROL: with its history there it holds every file and commit.
    assert!(
        said().contains("current by its files, not refreshed: "),
        "{}",
        said()
    );
    std::fs::rename(dir.join(".git"), t.path().join("away")).unwrap();
    let text = said();
    assert!(
        text.contains("how far behind is not known: its vectors are `other`"),
        "{text}"
    );
    assert!(!text.contains("current by its files"), "{text}");
}

// Mutation that fails it: an index that holds every file as it is said to be behind, by none.
#[test]
fn an_index_measured_to_hold_every_file_is_current_by_them_and_says_why_it_was_not_refreshed() {
    let t = tempfile::tempdir().unwrap();
    let dir = t.path().join("c");
    write(&dir.join("a.md"), "# A\n\nsaturation alpha\n");
    let places = vec![Place::at("c".to_string(), built(&dir, &mut Other))];
    let out = ask(&places, &Asked::words("saturation"), 10, SystemTime::now());
    let text = line(&out);
    assert!(
        text.contains("current by its files, not refreshed: its vectors are `other`"),
        "{text}"
    );
    assert!(!text.contains("behind"), "{text}");
    let json = serde_json::to_value(&out).unwrap();
    assert_eq!(json["indexes"][0]["currency"]["state"], "behind");
    assert_eq!(json["indexes"][0]["currency"]["files"], 0);
    // THE CONTROL: a commit it does not hold leaves it behind, with no file moved.
    let behind = Currency::Behind {
        files:   0,
        commits: 1,
        why:     "why".to_string(),
    };
    assert!(behind.said().starts_with("behind by 0 files and 1 commit,"));
}

// Mutation that fails it: an index asked behind its files passed over in the line of an answer with no hit,
// one that is current by its files counted, or one that was not asked counted with them.
#[test]
fn an_answer_with_no_hit_says_how_many_indexes_were_asked_as_they_stood() {
    let t = tempfile::tempdir().unwrap();
    let of = |name: &str, late: bool| {
        let dir = t.path().join(name);
        write(&dir.join("a.md"), "# A\n\nsaturation alpha\n");
        let file = built(&dir, &mut Other);
        if late {
            write(&dir.join("b.md"), "# B\n\nxylophone\n");
        }
        Place::at(name.to_string(), file)
    };
    let (still, one, two) = (of("still", false), of("one", true), of("two", true));
    let gone = Place::at("gone".to_string(), t.path().join("gone.sqlite"));
    let words = Asked::words("xylophone");
    let under = vec![("under", vec!["nowhere/".to_string()])];
    let listed = Asked::compose(&[], None, &SearchConfig::default(), under, Vec::new()).unwrap();
    for (places, said) in [
        (
            vec![still.clone(), one.clone()],
            "; 1 of the 2 indexes was asked as it stood, as said below",
        ),
        (
            vec![one.clone(), two.clone()],
            "; 2 of the 2 indexes were asked as they stood, as said below",
        ),
        (
            vec![gone, still.clone(), one, two],
            "; 1 of the 4 indexes was not asked and 2 were asked as they stood, as said below",
        ),
        // THE CONTROL: one that holds every file as it is says nothing of itself there.
        (vec![still], ""),
    ] {
        for (asked, opens) in [
            (&words, "nothing in any index answers `xylophone`"),
            (&listed, "nothing any index holds is kept by "),
        ] {
            let mut text = Vec::new();
            ask(&places, asked, 10, SystemTime::now())
                .render_human(&mut text)
                .unwrap();
            let text = String::from_utf8(text).unwrap();
            let first = text.lines().next().unwrap();
            assert!(first.starts_with(opens), "{first}");
            assert!(first.ends_with(said), "{first}");
            assert_eq!(first.contains("; "), !said.is_empty(), "{first}");
        }
    }
}
