//! An index another writer holds: how long a run waits for one, and that it is asked as it stands.

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use muisti::repo::{DocClass, RepoIndex, Root, Words};
use muisti::{Corpus, Embedder, Error, Header, Store};

use super::current::{Brought, Currency, Wait};
use super::discover::Place;
use super::tests_alone::a_run;
use super::tests_framed::printed;
use super::{Asked, ask};

const BOUND: Duration = Duration::from_secs(10);

/// The waits asked of an index over the tries of one refresh, which gives `gives` of each in its turn.
fn waits(wait: &mut Wait, gives: &mut dyn FnMut(usize) -> Result<(), Error>) -> Vec<Duration> {
    let mut asked = Vec::new();
    let _ = wait.within(|within| {
        asked.push(within);
        gives(asked.len())
    });
    asked
}

fn held() -> Error {
    Error::Busy("held".to_string())
}

// Mutation that fails it: the bound given to each index and not to all of them, an index that is free
// waited for, a refusal that is no wait's tried again, or what a wait took left on the bound.
#[test]
fn what_a_run_waits_is_one_time_for_all_its_indexes() {
    let mut wait = Wait::of(10);
    assert_eq!(waits(&mut wait, &mut |_| Ok(())), [Duration::ZERO]);
    let refused = &mut |_| Err(Error::Cache("another reason".to_string()));
    assert_eq!(waits(&mut wait, refused), [Duration::ZERO]);
    // One that is let go in time, and the next may wait for what that left.
    let took = Duration::from_millis(5);
    let let_go = &mut |tried| {
        if tried == 1 {
            return Err(held());
        }
        std::thread::sleep(took);
        Ok(())
    };
    assert_eq!(waits(&mut wait, let_go), [Duration::ZERO, BOUND]);
    let [first, second] = waits(&mut wait, &mut |_| Err(held()))[..] else {
        panic!()
    };
    assert_eq!(first, Duration::ZERO);
    assert!(second <= BOUND - took, "{second:?}");
    // That was in vain, so the next is not waited for.
    assert_eq!(waits(&mut wait, &mut |_| Err(held())), [Duration::ZERO]);
    // And a run that waits for nothing tries once.
    assert_eq!(waits(&mut Wait::of(0), &mut |_| Err(held())), [
        Duration::ZERO
    ]);
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A writer of an index that is not let go before it is dropped.
enum Writer {
    Corpus(Store),
    Repository(RepoIndex),
}

/// The index of `dir` as a corpus's or, where `repository`, as a member's, with its writer.
fn written(dir: &Path, repository: bool) -> (PathBuf, Writer) {
    let file = dir.with_extension("index").join("index.sqlite");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let writer = if repository {
        let mut index = RepoIndex::open(&file).unwrap();
        index
            .refresh(&[Root::walked(dir, "", DocClass::Research)], None)
            .unwrap();
        Writer::Repository(index)
    } else {
        let dimension = NonZeroUsize::new(Words.dimension()).unwrap();
        let header = Header::new(Words.model(), dimension);
        let mut store = Store::open_writer(&file, header, Duration::ZERO).unwrap();
        muisti::index(&mut store, &Corpus::new(dir), &mut Words, |_| {}).unwrap();
        Writer::Corpus(store)
    };
    (file, writer)
}

// Mutation that fails it: an index that is held not asked, or its line without the reason, the bound and
// the key.
#[test]
fn an_index_another_writer_holds_is_asked_as_it_stands_and_its_line_says_so() {
    for repository in [false, true] {
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().join("c");
        write(&dir.join("a.md"), "# A\n\nsaturation alpha\n");
        let (file, writer) = written(&dir, repository);
        write(&dir.join("b.md"), "# B\n\nsaturation beta\n");
        let places = [Place::at("c".to_string(), file)];
        let asked = |mut brought: Brought| {
            ask(
                &places,
                &Asked::words("saturation"),
                10,
                SystemTime::now(),
                &mut brought,
            )
        };
        let paths = |out: &super::SearchOut| {
            let mut paths: Vec<_> = out.hits.iter().map(|h| h.path.clone()).collect();
            paths.sort();
            paths
        };
        let out = asked(Brought::waiting(0));
        assert_eq!(paths(&out), ["a.md"], "{out:?}");
        assert!(
            matches!(
                out.indexes[0].currency,
                Some(Currency::Behind {
                    files: 1,
                    ..
                })
            ),
            "{out:?}"
        );
        let said = printed(&out);
        assert!(
            said.contains(
                "behind by 1 file, not brought current: another writer holds it, and a search waits 0 s \
                 for all of them (`wait_secs` under `[search]`): busy: "
            ),
            "{said}"
        );
        // The crate's own words, which name the wait it was given.
        assert!(
            said.contains("is held by another open index past 0s"),
            "{said}"
        );
        // THE CONTROL: once it is let go it is brought current.
        match writer {
            Writer::Corpus(store) => drop(store),
            Writer::Repository(index) => drop(index),
        }
        assert_eq!(paths(&asked(a_run())), ["a.md", "b.md"]);
    }
}

// Mutation that fails it: an index asked with no wait and never again, or the wait not handed to the crate.
// The writer lets go only once the question may have been asked, and the bound is far from reached.
#[test]
fn an_index_let_go_within_the_bound_is_brought_current() {
    let t = tempfile::tempdir().unwrap();
    let dir = t.path().join("c");
    write(&dir.join("a.md"), "# A\n\nsaturation alpha\n");
    let (file, writer) = written(&dir, false);
    write(&dir.join("b.md"), "# B\n\nsaturation beta\n");
    let places = [Place::at("c".to_string(), file)];
    let letting_go = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(200));
        drop(writer);
    });
    let out = ask(
        &places,
        &Asked::words("saturation"),
        10,
        SystemTime::now(),
        &mut Brought::waiting(60),
    );
    letting_go.join().unwrap();
    assert!(
        matches!(
            out.indexes[0].currency,
            Some(Currency::Refreshed {
                added: 1,
                ..
            })
        ),
        "{out:?}"
    );
    assert_eq!(out.hits.len(), 2);
}
