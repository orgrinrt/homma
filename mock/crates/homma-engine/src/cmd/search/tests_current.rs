//! An index brought current before it is asked, and what its line says of that.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use muisti::repo::Words;
use muisti::{Corpus, Embedder, Header, Store};

use super::current::Currency;
use super::discover::Place;
use super::tests_alone::ask;
use super::*;
use crate::output::HumanRender;

pub(super) fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// An embedder of a model the verb does not bring.
pub(super) struct Other;

impl Embedder for Other {
    fn model(&self) -> &str {
        "other"
    }

    fn dimension(&self) -> usize {
        1
    }

    fn fingerprint(&self) -> &str {
        self.model()
    }

    fn embed(&mut self, _: &str, out: &mut [f32]) -> Result<(), muisti::Error> {
        out.fill(1.0);
        Ok(())
    }
}

/// The index of the corpus over `dir`, built through the walk by `embedder`, so its file records
/// the definition it was built from. It sits beside the corpus, not in it, so what the store
/// writes next to its file is no document of the corpus.
pub(super) fn built<E: Embedder>(dir: &Path, embedder: &mut E) -> PathBuf {
    let file = dir.with_extension("index").join("index.sqlite");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let dimension = std::num::NonZeroUsize::new(embedder.dimension()).unwrap();
    let mut store = Store::open(&file, Header::new(embedder.model(), dimension)).unwrap();
    muisti::index(&mut store, &Corpus::new(dir), embedder, |_| {}).unwrap();
    file
}

pub(super) fn line(out: &SearchOut) -> String {
    let mut text = Vec::new();
    out.render_human(&mut text).unwrap();
    String::from_utf8(text).unwrap()
}

#[test]
fn an_index_of_the_verbs_model_is_brought_current_before_it_is_asked() {
    let t = tempfile::tempdir().unwrap();
    let dir = t.path().join("c");
    write(&dir.join("a.md"), "# A\n\nalpha\n");
    let file = built(&dir, &mut Words);
    write(&dir.join("b.md"), "# B\n\nsaturation of the air\n");
    let places = vec![Place::at("c".to_string(), file)];
    let out = ask(&places, &Asked::words("saturation"), 10, SystemTime::now());
    let paths: Vec<&str> = out.hits.iter().map(|h| h.path.as_str()).collect();
    assert_eq!(
        paths,
        vec!["b.md"],
        "the file written after the build answers"
    );
    assert!(
        matches!(
            out.indexes[0].currency,
            Some(Currency::Refreshed {
                added: 1,
                changed: 0,
                removed: 0,
                ..
            })
        ),
        "{:?}",
        out.indexes[0].currency
    );
    assert!(
        line(&out).contains("brought current: 1 added"),
        "{}",
        line(&out)
    );
    // THE CONTROL: asked again with nothing moved, it was current and its line says so.
    let again = ask(&places, &Asked::words("saturation"), 10, SystemTime::now());
    assert!(line(&again).contains(", current"), "{}", line(&again));
    assert!(
        !line(&again).contains("brought current"),
        "{}",
        line(&again)
    );
}

#[test]
fn an_index_not_built_names_the_command_that_builds_it() {
    let t = tempfile::tempdir().unwrap();
    let gone = t.path().join("gone.sqlite");
    let named =
        Place::at("gone".to_string(), gone.clone()).built_by("`muisti index` in /c".to_string());
    let out = ask(&[named], &Asked::words("saturation"), 10, SystemTime::now());
    assert!(!out.indexes[0].answered);
    assert_eq!(
        out.indexes[0].currency, None,
        "a file that is not there is not refreshed"
    );
    assert!(!gone.exists(), "the question built no index from nothing");
    let text = line(&out);
    assert!(text.contains("not built"), "{text}");
    assert!(text.contains("built by `muisti index` in /c"), "{text}");
    // THE CONTROL: a place that names no command says only that it is not built.
    let bare = ask(
        &[Place::at("gone".to_string(), gone)],
        &Asked::words("saturation"),
        10,
        SystemTime::now(),
    );
    assert!(!line(&bare).contains("built by"), "{}", line(&bare));
}

#[test]
fn a_repository_index_is_brought_current_as_a_corpus_is() {
    let t = tempfile::tempdir().unwrap();
    let dir = t.path().join("r");
    write(&dir.join("one.md"), "# One\n\nalpha\n");
    let file = t.path().join("r.git/mockspace/search.sqlite");
    let mut index = muisti::repo::RepoIndex::open(&file).unwrap();
    index
        .refresh(
            &[muisti::repo::Root::walked(&dir, "", muisti::repo::DocClass::Research)],
            None,
        )
        .unwrap();
    drop(index);
    write(&dir.join("two.md"), "# Two\n\nsaturation of the air\n");
    let places = vec![Place::at("r".to_string(), file)];
    let out = ask(&places, &Asked::words("saturation"), 10, SystemTime::now());
    let paths: Vec<&str> = out.hits.iter().map(|h| h.path.as_str()).collect();
    assert_eq!(
        paths,
        vec!["two.md"],
        "the document written after the build answers"
    );
    assert!(
        matches!(
            out.indexes[0].currency,
            Some(Currency::Refreshed {
                added: 1,
                ..
            })
        ),
        "{:?}",
        out.indexes[0].currency
    );
    // THE CONTROL: asked again with nothing moved, it was current.
    let again = ask(&places, &Asked::words("saturation"), 10, SystemTime::now());
    assert!(line(&again).contains(", current"), "{}", line(&again));
}

#[test]
fn what_a_refresh_skipped_is_a_note_on_the_line() {
    let t = tempfile::tempdir().unwrap();
    let dir = t.path().join("c");
    write(&dir.join("a.md"), "# A\n\nsaturation\n");
    let file = built(&dir, &mut Words);
    std::fs::write(dir.join("c.bin"), [0xFF, 0xFE]).unwrap();
    let places = vec![Place::at("c".to_string(), file)];
    let out = ask(&places, &Asked::words("saturation"), 10, SystemTime::now());
    assert!(
        out.indexes[0]
            .notes
            .iter()
            .any(|n| n.contains("c.bin was skipped")),
        "{:?}",
        out.indexes[0].notes
    );
    // THE CONTROL: a refresh that skipped nothing leaves no such note.
    std::fs::remove_file(dir.join("c.bin")).unwrap();
    let again = ask(&places, &Asked::words("saturation"), 10, SystemTime::now());
    assert!(
        !again.indexes[0]
            .notes
            .iter()
            .any(|n| n.contains("was skipped")),
        "{:?}",
        again.indexes[0].notes
    );
}

#[test]
fn every_count_on_the_line_is_said_in_its_number() {
    let behind = |files, commits| {
        Currency::Behind {
            files,
            commits,
            why: "why".to_string(),
        }
        .said()
    };
    assert!(
        behind(1, 0).starts_with("behind by 1 file,"),
        "{}",
        behind(1, 0)
    );
    assert!(
        behind(2, 0).starts_with("behind by 2 files,"),
        "{}",
        behind(2, 0)
    );
    assert!(
        behind(1, 1).starts_with("behind by 1 file and 1 commit,"),
        "{}",
        behind(1, 1)
    );
    assert!(
        behind(2, 2).starts_with("behind by 2 files and 2 commits,"),
        "{}",
        behind(2, 2)
    );
    let read = |commits| {
        Currency::Refreshed {
            added: 1,
            changed: 0,
            removed: 0,
            commits,
        }
        .said()
    };
    assert!(read(1).ends_with(", 1 commit read"), "{}", read(1));
    assert!(read(2).ends_with(", 2 commits read"), "{}", read(2));
    // THE CONTROL: nothing read, nothing said of commits.
    assert!(!read(0).contains("commit"), "{}", read(0));
}

#[test]
fn three_places_asked_together_each_carry_their_own_line() {
    let t = tempfile::tempdir().unwrap();
    let fresh = t.path().join("fresh");
    write(&fresh.join("a.md"), "# A\n\nalpha\n");
    let fresh_file = built(&fresh, &mut Words);
    write(&fresh.join("b.md"), "# B\n\nsaturation\n");
    let other = t.path().join("other");
    write(&other.join("a.md"), "# A\n\nsaturation\n");
    let other_file = built(&other, &mut Other);
    write(&other.join("b.md"), "# B\n\nbeta\n");
    let places = vec![
        Place::at("fresh".to_string(), fresh_file),
        Place::at("gone".to_string(), t.path().join("gone.sqlite"))
            .built_by("`muisti index` in /gone".to_string()),
        Place::at("other".to_string(), other_file),
    ];
    let out = ask(&places, &Asked::words("saturation"), 10, SystemTime::now());
    let names: Vec<&str> = out.indexes.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names, vec!["fresh", "gone", "other"]);
    assert!(
        matches!(
            out.indexes[0].currency,
            Some(Currency::Refreshed {
                added: 1,
                ..
            })
        ),
        "fresh: {:?}",
        out.indexes[0].currency
    );
    assert_eq!(out.indexes[1].currency, None, "gone");
    assert!(
        out.indexes[1].notes.iter().any(|n| n.contains("/gone")),
        "gone: {:?}",
        out.indexes[1].notes
    );
    assert!(
        matches!(
            out.indexes[2].currency,
            Some(Currency::Behind {
                files: 1,
                ..
            })
        ),
        "other: {:?}",
        out.indexes[2].currency
    );
    // THE CONTROL: each outcome sits only on its own line.
    assert!(
        !out.indexes[0].notes.iter().any(|n| n.contains("/gone")),
        "{:?}",
        out.indexes[0].notes
    );
}

pub(super) fn git(dir: &Path, args: &[&str]) {
    let ok = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .unwrap()
        .status
        .success();
    assert!(ok, "git {args:?}");
}

#[test]
fn a_repository_index_reads_a_commit_made_after_its_build() {
    let t = tempfile::tempdir().unwrap();
    let dir = t.path().join("r");
    write(&dir.join("one.md"), "# One\n\nalpha\n");
    git(&dir, &["init", "-q"]);
    git(&dir, &["add", "."]);
    git(&dir, &["commit", "-q", "-m", "first"]);
    let file = t.path().join("r.index/search.sqlite");
    let roots = [muisti::repo::Root::walked(&dir, "", muisti::repo::DocClass::Research)];
    let mut index = muisti::repo::RepoIndex::open(&file).unwrap();
    index.refresh(&roots, Some(&dir)).unwrap();
    drop(index);
    write(&dir.join("two.md"), "# Two\n\nsaturation\n");
    git(&dir, &["add", "."]);
    git(&dir, &["commit", "-q", "-m", "second"]);
    let places = vec![Place::at("r".to_string(), file)];
    let out = ask(&places, &Asked::words("saturation"), 10, SystemTime::now());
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
    assert!(line(&out).contains("1 commit read"), "{}", line(&out));
    // THE CONTROL: asked again with nothing committed, no commit is read.
    let again = ask(&places, &Asked::words("saturation"), 10, SystemTime::now());
    assert!(!line(&again).contains("read"), "{}", line(&again));
}

#[test]
fn an_index_in_the_format_a_current_build_of_the_crate_writes_answers() {
    let t = tempfile::tempdir().unwrap();
    let dir = t.path().join("c");
    write(&dir.join("a.md"), "# A\n\nsaturation of the air\n");
    let file = dir.with_extension("index").join("index.sqlite");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let dimension = std::num::NonZeroUsize::new(Words.dimension()).unwrap();
    let mut header = Header::new(Words.model(), dimension);
    // The chunker the index crate's trunk cuts with, written as a number so the test states
    // the trunk's format and does not move with the pin: a pin behind the trunk fails here once
    // this number is the trunk's.
    header.chunker = 6;
    let mut store = Store::open(&file, header).unwrap();
    muisti::index(&mut store, &Corpus::new(&dir), &mut Words, |_| {}).unwrap();
    drop(store);
    let out = ask(
        &[Place::at("c".to_string(), file)],
        &Asked::words("saturation"),
        10,
        SystemTime::now(),
    );
    let paths: Vec<&str> = out.hits.iter().map(|h| h.path.as_str()).collect();
    assert_eq!(paths, vec!["a.md"], "{}", line(&out));
}

// Mutation that fails it: a member's documents given one class when its index is brought current by its
// record, or an edit made after the first question not read.
#[test]
fn a_member_index_of_several_listed_roots_keeps_each_class_and_reads_an_edit() {
    use muisti::repo::{DocClass, Listed, RepoIndex, Root};
    let t = tempfile::tempdir().unwrap();
    let dir = t.path().join("r");
    let files = [("round.md", DocClass::Design), ("note.md", DocClass::Research)];
    for (name, _) in files {
        write(&dir.join(name), &format!("# {name}\n\nsaturation\n"));
    }
    let file = t.path().join("r.git/mockspace/search.sqlite");
    // As a repository's own command builds it: a root a class, all at the repository's root and shown as is.
    let roots = files.map(|(name, class)| {
        let listed = Listed {
            rel:   name.to_string(),
            token: "11-1".to_string(),
        };
        Root::listed(&dir, "", class, [listed])
    });
    RepoIndex::open(&file)
        .unwrap()
        .refresh(&roots, None)
        .unwrap();
    let places = vec![Place::at("r".to_string(), file)];
    let classes = |word: &str| {
        let out = ask(&places, &Asked::words(word), 10, SystemTime::now());
        let mut hits: Vec<_> = out
            .hits
            .into_iter()
            .map(|h| (h.path, h.class.unwrap_or_default()))
            .collect();
        hits.sort();
        hits
    };
    let of = |path: &str, class: &str| (path.to_string(), class.to_string());
    let both = [of("note.md", "research"), of("round.md", "design")];
    assert_eq!(classes("saturation"), both);
    write(
        &dir.join("round.md"),
        "# round.md\n\nsaturation of the lantern\n",
    );
    assert_eq!(classes("lantern"), [of("round.md", "design")]);
    assert_eq!(classes("saturation"), both);
}

// Mutation that fails it: either command written into the code, or a place that is shut said to be built by
// one.
#[test]
fn the_command_an_index_is_built_by_is_the_manifest_s_and_a_place_that_is_shut_names_none() {
    let t = tempfile::tempdir().unwrap();
    let root = t.path().join("ws");
    write(&root.join("muisti.toml"), "");
    write(
        &root.join("away/muisti.toml"),
        "corpus.index = \"/elsewhere/index.sqlite\"\n",
    );
    git(&root, &["init", "-q"]);
    git(&root, &["add", "."]);
    let member = t.path().join("m");
    std::fs::create_dir_all(&member).unwrap();
    git(&member, &["init", "-q"]);
    let table: homma_api::SearchConfig = toml::from_str(
        "members = true\ncorpus_build = \"index the notes\"\nmember_build = \"index the member\"\n",
    )
    .unwrap();
    let members = [("m".to_string(), member.clone()), ("gone".to_string(), t.path().join("gone"))];
    let places = discover::places(&root, "ws", &table, members, &[]).unwrap();
    let out = ask(&places, &Asked::words("saturation"), 10, SystemTime::now());
    let built_by = |name: &str| -> Vec<String> {
        let index = out.indexes.iter().find(|i| i.name == name).unwrap();
        let notes = index.notes.iter();
        notes
            .filter(|n| n.starts_with("built by "))
            .cloned()
            .collect()
    };
    assert_eq!(built_by("ws"), [format!(
        "built by `index the notes` in {}",
        root.display()
    )]);
    assert_eq!(built_by("m"), [format!(
        "built by `index the member` in {}",
        member.display()
    )]);
    for shut in ["ws/away", "gone"] {
        assert_eq!(built_by(shut), Vec::<String>::new(), "{shut}");
    }
}
