//! A search run in a linked worktree of the content repository: which indexes it asks, and the one
//! line it says of where the repository's others are.

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

use homma_api::SearchConfig;
use muisti::repo::Words;
use muisti::{Header, Source, Store};

use super::Asked;
use super::discover::places;
use super::tests_alone::ask;

const INDEX: &str = ".muisti/index.sqlite";

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?} in {}: {}",
        dir.display(),
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A word index at `path` holding one document of `word`.
fn index(path: &Path, word: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut store = Store::open(path, Header::new("words", NonZeroUsize::MIN)).unwrap();
    store
        .upsert(
            &Source::new("one.md", format!("# One\n\n{word}\n").as_bytes()),
            &mut Words,
        )
        .unwrap();
}

/// A repository with a tracked corpus config and a commit, and a linked worktree of it.
struct Planted {
    _dir:   tempfile::TempDir,
    main:   PathBuf,
    linked: PathBuf,
}

fn plant() -> Planted {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().canonicalize().unwrap();
    let main = base.join("main");
    std::fs::create_dir_all(&main).unwrap();
    git(&main, &["init", "-q"]);
    std::fs::write(main.join("muisti.toml"), "muisti_branch = \"dev\"\n").unwrap();
    git(&main, &["add", "muisti.toml"]);
    git(&main, &["commit", "-q", "-m", "a corpus"]);
    let linked = base.join("linked");
    git(&main, &[
        "worktree",
        "add",
        "-q",
        "--detach",
        linked.to_str().unwrap(),
    ]);
    Planted {
        _dir: dir,
        main,
        linked,
    }
}

/// The notes on the one corpus line of a question about `word` asked from `root`, and whether it
/// answered.
fn line(root: &Path, word: &str) -> (bool, Vec<String>, usize) {
    let asked = places(root, "content", &SearchConfig::default(), [], &[]).unwrap();
    let out = ask(&asked, &Asked::words(word), 10, SystemTime::now());
    assert_eq!(out.indexes.len(), 1, "{:?}", out.indexes);
    let one = &out.indexes[0];
    (one.answered, one.notes.clone(), out.hits.len())
}

fn said_of_main(notes: &[String], main: &Path) -> Vec<String> {
    let file = main.join(INDEX).display().to_string();
    notes
        .iter()
        .filter(|n| n.contains(&file) && n.contains("linked worktree"))
        .cloned()
        .collect()
}

#[test]
fn a_corpus_not_built_in_a_linked_worktree_names_the_main_checkouts_index() {
    let w = plant();
    index(&w.main.join(INDEX), "cavitation");
    let (answered, notes, hits) = line(&w.linked, "cavitation");
    assert!(!answered && hits == 0, "{notes:?}");
    assert_eq!(said_of_main(&notes, &w.main).len(), 1, "{notes:?}");
    assert!(
        said_of_main(&notes, &w.main)[0].contains(&w.main.display().to_string()),
        "{notes:?}"
    );
    // asking built nothing in the worktree
    assert!(!w.linked.join(".muisti").exists());
}

#[test]
fn a_linked_worktree_is_asked_its_own_indexes_and_never_the_main_checkouts() {
    let w = plant();
    index(&w.main.join(INDEX), "cavitation");
    let before = std::fs::read(w.main.join(INDEX)).unwrap();
    // the word only the main checkout's index holds finds nothing from the worktree
    let (answered, _, hits) = line(&w.linked, "cavitation");
    assert!(!answered && hits == 0);
    index(&w.linked.join(INDEX), "saturation");
    let (answered, _, hits) = line(&w.linked, "cavitation");
    assert!(
        answered && hits == 0,
        "the worktree's own index holds no cavitation"
    );
    let (answered, _, hits) = line(&w.linked, "saturation");
    assert!(answered && hits == 1);
    assert_eq!(std::fs::read(w.main.join(INDEX)).unwrap(), before);
}

#[test]
fn a_worktree_with_its_own_index_the_main_checkout_itself_and_a_main_checkout_without_the_file_get_no_note()
 {
    // the worktree's own index is built, so it is asked as any checkout is
    let w = plant();
    index(&w.main.join(INDEX), "cavitation");
    index(&w.linked.join(INDEX), "saturation");
    let (_, notes, _) = line(&w.linked, "saturation");
    assert!(said_of_main(&notes, &w.main).is_empty(), "{notes:?}");
    // the main checkout is no linked worktree, built or not
    let (answered, notes, _) = line(&w.main, "cavitation");
    assert!(
        answered && said_of_main(&notes, &w.main).is_empty(),
        "{notes:?}"
    );
    std::fs::remove_file(w.main.join(INDEX)).unwrap();
    let (answered, notes, _) = line(&w.main, "cavitation");
    assert!(
        !answered && said_of_main(&notes, &w.main).is_empty(),
        "{notes:?}"
    );
    // the main checkout holds no file at that place, so there is nothing to name
    std::fs::remove_file(w.linked.join(INDEX)).unwrap();
    let (answered, notes, _) = line(&w.linked, "cavitation");
    assert!(
        !answered && said_of_main(&notes, &w.main).is_empty(),
        "{notes:?}"
    );
    assert!(
        !notes.iter().any(|n| n.contains("linked worktree")),
        "{notes:?}"
    );
}

#[test]
fn a_worktree_of_a_bare_repository_gets_no_note() {
    let w = plant();
    let base = w.main.parent().unwrap().to_path_buf();
    git(&base, &[
        "clone",
        "-q",
        "--bare",
        w.main.to_str().unwrap(),
        "bare.git",
    ]);
    let bare = base.join("bare.git");
    let tree = base.join("tree");
    git(&bare, &[
        "worktree",
        "add",
        "-q",
        "--detach",
        tree.to_str().unwrap(),
    ]);
    // a file at the place beside the bare repository, where a guess at a main checkout would look
    index(&base.join(INDEX), "cavitation");
    index(&w.main.join(INDEX), "cavitation");
    let (answered, notes, _) = line(&tree, "cavitation");
    assert!(!answered, "{notes:?}");
    assert!(
        !notes.iter().any(|n| n.contains("linked worktree")),
        "{notes:?}"
    );
}
