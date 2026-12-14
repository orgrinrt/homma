//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The agent files a session is given: a class's file where the session may dispatch the class or
//! its main thread runs the class's facet, and none otherwise.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use homma_org::agents::{AgentsError, Facets, Personas};
use homma_org::seats::{Content, Rows};

/// A directory unique per call, since the tests in one binary share a process id.
fn dir() -> PathBuf {
    static NTH: AtomicUsize = AtomicUsize::new(0);
    let nth = NTH.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("homma-facets-{}-{nth}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("agents")).unwrap();
    dir
}

fn persona(name: &str) -> String {
    format!("---\nname: {name}\ndescription: Does {name}.\n---\n\nI am {{{{ name }}}}.\n")
}

/// The corpus of the personas `names`, and the rows of one class a persona, each class named
/// `class_<persona>`.
fn corpus_and_rows(names: &[&str]) -> (PathBuf, Personas, Rows) {
    let d = dir();
    let mut rows = String::new();
    for n in names {
        fs::write(d.join("agents").join(format!("{n}.md.tmpl")), persona(n)).unwrap();
        rows.push_str(&format!(
            "[[seat_class]]\nid = \"class_{n}\"\ndescription = \"A class.\"\nagent = \"{n}\"\n\n"
        ));
    }
    rows.push_str("[[seat_class]]\nid = \"plain\"\ndescription = \"A class.\"\n");
    fs::create_dir_all(d.join("registry")).unwrap();
    fs::write(d.join("registry/classes.toml"), rows).unwrap();
    let rows = homma_org::seats::load(&Content::new(&d, Vec::new())).unwrap();
    let corpus = Personas::load(&d.join("agents")).unwrap();
    (d, corpus, rows)
}

fn names(files: &[(String, String)]) -> Vec<&str> {
    files.iter().map(|(n, _)| n.as_str()).collect()
}

// Mutation: a generation that renders the file of every class, as it did for no seat, gives the
// file of a class the session may not dispatch.
#[test]
fn only_the_files_of_the_classes_dispatched_and_of_the_main_thread_are_given() {
    let (_, corpus, rows) = corpus_and_rows(&["alpha", "beta", "gamma"]);
    let facets = Facets::of(["class_alpha".to_string()], Some("beta".to_string()));
    let (files, unnamed) = corpus.files_of(&rows, &facets).unwrap();
    assert_eq!(names(&files), ["alpha", "beta"]);
    assert!(unnamed.is_empty(), "{unnamed:?}");
}

// Mutation: a main thread's template taken as given whether or not a class names it leaves a file
// of an authored template that no class names out of the stray files.
#[test]
fn a_main_thread_template_no_class_names_is_given_no_file() {
    let (d, _, rows) = corpus_and_rows(&["alpha"]);
    fs::write(d.join("agents/loose.md.tmpl"), persona("loose")).unwrap();
    let corpus = Personas::load(&d.join("agents")).unwrap();
    let facets = Facets::of([], Some("loose".to_string()));
    let (files, unnamed) = corpus.files_of(&rows, &facets).unwrap();
    assert!(files.is_empty(), "{:?}", names(&files));
    assert_eq!(unnamed, ["loose"]);
    let out = d.join("out");
    fs::create_dir_all(&out).unwrap();
    fs::write(out.join("loose.md"), "x\n").unwrap();
    assert_eq!(corpus.unclaimed_of(&rows, &out, &facets).unwrap(), [
        "loose"
    ]);
}

// Mutation: a set that is given to a session with no binding by default gives every file.
#[test]
fn a_session_with_no_binding_is_given_no_file() {
    let (_, corpus, rows) = corpus_and_rows(&["alpha", "beta"]);
    let (files, unnamed) = corpus.files_of(&rows, &Facets::default()).unwrap();
    assert!(files.is_empty(), "{:?}", names(&files));
    assert!(unnamed.is_empty());
}

// Mutation: a refusal that applies only to the classes given lets two classes naming one template
// pass when neither is given.
#[test]
fn two_classes_naming_one_template_are_refused_whoever_is_given_it() {
    let (d, corpus, _) = corpus_and_rows(&["alpha"]);
    fs::write(
        d.join("registry/classes.toml"),
        "[[seat_class]]\nid = \"one\"\ndescription = \"d\"\nagent = \"alpha\"\n\n[[seat_class]]\nid = \
         \"two\"\ndescription = \"d\"\nagent = \"alpha\"\n",
    )
    .unwrap();
    let rows = homma_org::seats::load(&Content::new(&d, Vec::new())).unwrap();
    match corpus.files_of(&rows, &Facets::default()) {
        Err(AgentsError::Shared {
            ..
        }) => {},
        other => panic!("{other:?}"),
    }
}

// Mutation: a stray that is read against every class's template names no file of the directory for
// a seat that does not give it, so a file the seat does not give is not reported.
#[test]
fn a_file_in_the_directory_the_session_is_not_given_is_stray() {
    let (d, corpus, rows) = corpus_and_rows(&["alpha", "beta"]);
    let out = d.join("out");
    fs::create_dir_all(&out).unwrap();
    for n in ["alpha", "beta"] {
        fs::write(out.join(format!("{n}.md")), "x\n").unwrap();
    }
    let facets = Facets::of(["class_alpha".to_string()], None);
    assert_eq!(corpus.unclaimed_of(&rows, &out, &facets).unwrap(), ["beta"]);
    assert_eq!(
        corpus
            .unclaimed_of(&rows, &out, &Facets::default())
            .unwrap(),
        ["alpha", "beta"]
    );
    assert!(corpus.unclaimed(&rows, &out).unwrap().is_empty());
}

// Mutation: a set of every class that leaves a class out gives a file fewer than the corpus of
// every class does.
#[test]
fn every_class_given_is_the_set_the_files_of_the_whole_rows_are() {
    let (_, corpus, rows) = corpus_and_rows(&["alpha", "beta"]);
    let all = corpus.files_of(&rows, &Facets::every(&rows)).unwrap();
    assert_eq!(all, corpus.files(&rows).unwrap());
    assert_eq!(names(&all.0), ["alpha", "beta"]);
}
