//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital

//! The table of built files, refused where the manifest is loaded as the launcher refuses it: by
//! the launcher library's readers over the manifest and every layer beside it, and by nothing of
//! this crate's own.
//!
//! Every test loads through a file, since a row is only read with its layers and a string has
//! none. The launcher library builds on unix only.
#![cfg(unix)]

use std::path::Path;

use crate::config::{Config, ConfigError};

const BASE: &str = "[workspace]\nname = \"w\"\n";
const TARGET: &str = "x86_64-unknown-linux-gnu";
const REV: &str = "0123456789abcdef0123456789abcdef01234567";
const SHA: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const HTTPS: &str = "https://example.invalid/homma";
const FILE: &str = "file:///opt/homma/engine";

fn row(target: &str, rev: &str, url: &str, sha: &str) -> String {
    format!("[homma_built.{target}]\nrev = \"{rev}\"\nurl = \"{url}\"\nsha256 = \"{sha}\"\n")
}

fn whole(url: &str) -> String {
    row(TARGET, REV, url, SHA)
}

/// A fresh directory holding `homma.toml` as `base` and each of `layers` beside it.
fn dir_of(base: &str, layers: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("homma.toml"), base).unwrap();
    for (name, text) in layers {
        std::fs::write(dir.path().join(name), text).unwrap();
    }
    dir
}

fn loaded(dir: &Path) -> Result<Config, ConfigError> {
    Config::from_path(&dir.join("homma.toml"))
}

/// The line the load is refused with, panicking where it is not refused or where something other
/// than the table refuses it.
fn refused(base: &str, layers: &[(&str, &str)]) -> String {
    let dir = dir_of(base, layers);
    match loaded(dir.path()) {
        Err(ConfigError::Built(line)) => line,
        Err(other) => panic!("refused, but not by the table: {other:?}"),
        Ok(_) => panic!("a row the launcher refuses was accepted:\n{base}{layers:?}"),
    }
}

fn accepted(base: &str, layers: &[(&str, &str)]) -> Config {
    let dir = dir_of(base, layers);
    loaded(dir.path()).unwrap_or_else(|e| panic!("a row the launcher accepts was refused: {e}"))
}

#[test]
fn rows_are_accepted_beside_each_pin_form_and_passed_over() {
    for pin in [
        "homma_version = \"0.4.0\"\n",
        "homma_version = \"^0.4\"\n",
        "homma_tag = \"0.4.0\"\n",
        "homma_rev = \"0123456789abcdef0123456789abcdef01234567\"\n",
        "homma_branch = \"dev\"\n",
        "",
    ] {
        let cfg = accepted(&format!("{pin}{BASE}{}", whole(HTTPS)), &[]);
        assert!(
            cfg.homma_built.is_some(),
            "{pin}: the table is held as written"
        );
        // Failing control: a row the launcher refuses is refused beside the same pin.
        let bad = format!("{pin}{BASE}{}", row(TARGET, "abc1234", HTTPS, SHA));
        assert!(
            refused(&bad, &[]).contains(&format!("homma_built.{TARGET}.rev")),
            "{pin}"
        );
    }
}

#[test]
fn a_table_that_is_no_table_is_refused_naming_its_key() {
    let line = refused(&format!("homma_built = \"x\"\n{BASE}"), &[]);
    assert!(line.contains("homma_built holds"), "{line}");
    assert!(line.contains("homma.toml"), "{line}");
}

#[test]
fn a_key_that_is_no_target_triple_is_refused_naming_it() {
    for key in ["nonsense", "X86_64-Linux-Gnu", "x86_64"] {
        let text = whole(HTTPS).replace(TARGET, key);
        let line = refused(&format!("{BASE}{text}"), &[]);
        assert!(
            line.contains(&format!("homma_built.{key}")),
            "{key}: {line}"
        );
        assert!(line.contains("target"), "{key}: {line}");
    }
}

#[test]
fn a_row_missing_a_field_is_refused_naming_the_field() {
    for field in ["rev", "url", "sha256"] {
        let text: String = whole(HTTPS)
            .lines()
            .filter(|l| !l.starts_with(&format!("{field} ")))
            .map(|l| format!("{l}\n"))
            .collect();
        let line = refused(&format!("{BASE}{text}"), &[]);
        assert!(
            line.ends_with(&format!("homma_built.{TARGET} has no {field}")),
            "{field}: {line}"
        );
    }
}

#[test]
fn a_row_with_no_url_is_refused() {
    // The row a release writes for a file it does not attach.
    let text = format!("[homma_built.{TARGET}]\nrev = \"{REV}\"\nsha256 = \"{SHA}\"\n");
    let line = refused(&format!("homma_tag = \"0.4.0\"\n{BASE}{text}"), &[]);
    assert!(line.ends_with("has no url"), "{line}");
    // Failing control: the same row with its address is accepted.
    accepted(
        &format!("homma_tag = \"0.4.0\"\n{BASE}{}", whole(HTTPS)),
        &[],
    );
}

#[test]
fn a_row_with_a_field_that_is_none_of_the_three_is_refused() {
    let text = format!("{}size = 3\n", whole(HTTPS));
    let line = refused(&format!("{BASE}{text}"), &[]);
    assert!(
        line.ends_with("has size, which is none of rev, url and sha256"),
        "{line}"
    );
}

#[test]
fn a_rev_that_is_no_full_commit_is_refused() {
    for rev in [
        "abc1234",
        "0123456789ABCDEF0123456789abcdef01234567",
        "0123456789abcdef0123456789abcdef012345678",
    ] {
        let line = refused(&format!("{BASE}{}", row(TARGET, rev, HTTPS, SHA)), &[]);
        assert!(
            line.contains(&format!("homma_built.{TARGET}.rev")),
            "{rev}: {line}"
        );
    }
}

#[test]
fn a_sha256_that_is_no_digest_is_refused() {
    for sha in ["abc", &SHA.to_uppercase(), &format!("{SHA}0")] {
        let line = refused(&format!("{BASE}{}", row(TARGET, REV, HTTPS, sha)), &[]);
        assert!(
            line.contains(&format!("homma_built.{TARGET}.sha256")),
            "{sha}: {line}"
        );
    }
}

#[test]
fn a_url_that_is_neither_https_nor_an_absolute_file_is_refused() {
    for url in [
        "http://example.invalid/homma",
        "ftp://example.invalid/homma",
        "file:relative/engine",
        "example.invalid/homma",
        "HTTPS://example.invalid/homma",
    ] {
        let line = refused(&format!("{BASE}{}", row(TARGET, REV, url, SHA)), &[]);
        assert!(
            line.contains(&format!("homma_built.{TARGET}.url")),
            "{url}: {line}"
        );
    }
}

#[test]
fn a_misspelt_table_is_refused_by_the_load_of_the_file_as_well() {
    let text = whole(HTTPS).replace("homma_built", "homma_bulit");
    let dir = dir_of(&format!("{BASE}{text}"), &[]);
    let Err(ConfigError::Parse(e)) = loaded(dir.path()) else {
        panic!("a misspelt `homma_bulit` was taken");
    };
    assert!(e.to_string().contains("homma_bulit"), "{e}");
}

#[test]
fn a_file_row_is_refused_in_the_manifest_and_accepted_in_the_local_file() {
    let line = refused(&format!("{BASE}{}", whole(FILE)), &[]);
    assert!(
        line.ends_with(&format!(
            "homma_built.{TARGET} names a file: address in base, which meta.overlays.untracked \
             does not name"
        )),
        "{line}"
    );
    // in the local file, over the manifest's own row of the same target, and alone
    accepted(&format!("{BASE}{}", whole(HTTPS)), &[(
        "homma.local.toml",
        &whole(FILE),
    )]);
    accepted(BASE, &[("homma.local.toml", &whole(FILE))]);
    // Failing control: the same row in a layer the words do not name is the manifest's case.
    let line = refused(BASE, &[("homma.team.toml", &whole(FILE))]);
    assert!(line.contains("names a file: address in team"), "{line}");
}

#[test]
fn a_file_row_is_refused_in_the_defaults_layer() {
    let line = refused(BASE, &[("homma.defaults.toml", &whole(FILE))]);
    assert!(line.contains("names a file: address in defaults"), "{line}");
}

#[test]
fn a_malformed_row_of_any_layer_is_refused_whichever_layer_holds_it() {
    let bad = row(TARGET, "abc1234", HTTPS, SHA);
    // a good row of the manifest does not hide a bad one of a layer read after it
    for layer in ["homma.local.toml", "homma.secret.toml", "homma.team.toml"] {
        let line = refused(&format!("{BASE}{}", whole(HTTPS)), &[(layer, &bad)]);
        assert!(
            line.contains(&format!("homma_built.{TARGET}.rev")),
            "{layer}: {line}"
        );
    }
    let line = refused(BASE, &[("homma.defaults.toml", &bad)]);
    assert!(
        line.contains(&format!("homma_built.{TARGET}.rev")),
        "{line}"
    );
}

/// The file a refusal's line names: what comes before its first `: `.
fn file_named(line: &str) -> &str {
    line.split_once(": ")
        .expect("a file, a colon and the words")
        .0
}

#[test]
fn a_refusal_names_the_file_of_the_layer_that_holds_the_row() {
    // Mutation: the manifest's own path named whatever layer holds the row fails the layer cases;
    // a layer's file named for the manifest's own row fails the control.
    let bad = row(TARGET, "abc1234", HTTPS, SHA);
    let good = format!("{BASE}{}", whole(HTTPS));
    for layer in ["homma.local.toml", "homma.team.toml", "homma.defaults.toml"] {
        let line = refused(&good, &[(layer, &bad)]);
        assert!(file_named(&line).ends_with(layer), "{layer}: {line}");
    }
    // a `file:` row of a layer the words do not name is refused naming that layer's file as well
    let line = refused(&good, &[("homma.team.toml", &whole(FILE))]);
    assert!(file_named(&line).ends_with("homma.team.toml"), "{line}");
    // the control: a refused row of the manifest names the manifest, with a good layer beside it
    let line = refused(&format!("{BASE}{}", row(TARGET, "abc1234", HTTPS, SHA)), &[
        ("homma.team.toml", &whole(HTTPS)),
    ]);
    assert!(file_named(&line).ends_with("homma.toml"), "{line}");
    assert!(!file_named(&line).ends_with("team.toml"), "{line}");
}

#[test]
fn a_manifest_the_launcher_library_cannot_read_says_nothing_of_its_rows() {
    let bad = format!("{BASE}{}", row(TARGET, "abc1234", HTTPS, SHA));
    // Failing control: with a local file that reads, the row is refused.
    refused(&bad, &[("homma.local.toml", "homma_tag = \"0.4.0\"\n")]);
    // A local file that does not parse stops the launcher's read, and stops nothing of this load.
    accepted(&bad, &[("homma.local.toml", "this is = not [ toml\n")]);
}

/// What the launcher library's readers answer of the manifest in `dir`, asked of them directly:
/// the first refusal of a row, none where every row stands, and the refusal of the read itself.
fn launcher_says(dir: &Path) -> Result<Option<String>, String> {
    use renki_config::{StackedBuilt, Walk};

    renki::with_manifest(&dir.join("homma.toml"), |stack| {
        let mut rows = StackedBuilt::new(stack, "homma_built");
        while let Some(step) = rows.step().map_or(None, Some) {
            if let Some(bad) = step.err().map_or(None, Some) {
                return Ok(Some(bad.to_string()));
            }
        }
        Ok(None)
    })
}

/// What a case expects of the engine, and so of the launcher library's readers.
enum Verdict {
    Accepted,
    /// Refused with a line holding this.
    Refused(&'static str),
}

/// A case: what it shows, the manifest, the layers beside it by file name, and the verdict.
type Case = (&'static str, String, Vec<(&'static str, String)>, Verdict);

#[test]
fn the_engine_refuses_and_accepts_what_the_launchers_readers_do() {
    let file = whole(FILE);
    let bad = row(TARGET, "abc1234", HTTPS, SHA);
    let team = "meta.overlays.untracked = [\"team\"]\n";
    let local = "meta.overlays.untracked = [\"local\"]\n";
    let order = "meta.overlays.order = [\"team\", \"local\"]\n";
    #[rustfmt::skip]
    let cases: Vec<Case> = vec![
        ("a layer the engine's list does not name, tracked",
            BASE.to_owned(), vec![("homma.team.toml", file.clone())],
            Verdict::Refused("in team")),
        ("the base's words name it",
            format!("{team}{BASE}"), vec![("homma.team.toml", file.clone())],
            Verdict::Accepted),
        ("the base's words over the untracked list of defaults",
            format!("{local}{BASE}"),
            vec![("homma.team.toml", file.clone()), ("homma.defaults.toml", team.to_owned())],
            Verdict::Refused("in team")),
        ("the untracked list of defaults, below the base",
            BASE.to_owned(),
            vec![("homma.team.toml", file.clone()), ("homma.defaults.toml", team.to_owned())],
            Verdict::Accepted),
        ("an order naming the layer",
            format!("{order}{BASE}"), vec![("homma.team.toml", file.clone())],
            Verdict::Refused("in team")),
        ("an order and the words together",
            format!("{order}{team}{BASE}"), vec![("homma.team.toml", file.clone())],
            Verdict::Accepted),
        ("an order that gives a layer no place, which no reader goes on past",
            format!("meta.overlays.order = [\"local\"]\n{BASE}"),
            vec![("homma.team.toml", bad.clone())],
            Verdict::Accepted),
        ("a layer the engine's own list names, that the words do not",
            format!("layers = [\"homma.team.toml\"]\n{BASE}"),
            vec![("homma.team.toml", file.clone())],
            Verdict::Refused("in team")),
        ("a layer the engine's own list does not name, malformed",
            BASE.to_owned(), vec![("homma.secret.toml", bad.clone())],
            Verdict::Refused("homma_built.x86_64-unknown-linux-gnu.rev")),
    ];
    for (label, base, layers, verdict) in cases {
        let layers: Vec<(&str, &str)> = layers.iter().map(|(n, t)| (*n, t.as_str())).collect();
        let dir = dir_of(&base, &layers);
        let launcher = launcher_says(dir.path());
        let engine = loaded(dir.path());
        match (verdict, &engine) {
            (Verdict::Accepted, Ok(_)) => {},
            (Verdict::Refused(words), Err(ConfigError::Built(line))) => {
                assert!(line.contains(words), "{label}: {line}");
            },
            (_, other) => panic!("{label}: the engine answered {other:?}"),
        }
        // and the launcher library's readers, asked directly, say the same
        match (&launcher, &engine) {
            (Ok(Some(said)), Err(ConfigError::Built(line))) => {
                assert!(
                    line.ends_with(said.as_str()),
                    "{label}: {line} against {said}"
                );
            },
            (Ok(None) | Err(_), Ok(_)) => {},
            (said, other) => panic!("{label}: the launcher said {said:?}, the engine {other:?}"),
        }
    }
}
