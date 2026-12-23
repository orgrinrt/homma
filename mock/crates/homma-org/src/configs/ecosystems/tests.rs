//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Tests for the rows: what each claim answers of a repository on disk, and
//! what is refused before any repository is asked.

use super::*;

/// The rows a workspace writes, as the design gives them, with the two sets of
/// other languages beside.
pub(in crate::configs) const ROWS: &str = r#"
[any]

[rust]
has = ["Cargo.toml", "mock/Cargo.toml"]

[rust_nightly]
within = "rust"

[rust_nightly.holds]
in = ["rust-toolchain.toml", "mock/rust-toolchain.toml"]
at = "toolchain.channel"
starts = ["nightly"]

[rust_network]
within = "rust"

[rust_network.holds]
in = ["Cargo.lock", "mock/Cargo.lock"]
at = "package.name"
is = ["webpki-roots", "webpki-root-certs"]

[deno]
has = ["deno.json", "deno.jsonc", "deno.lock"]

[node]
has = ["package.json"]
"#;

fn repo(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (path, body) in files {
        let at = dir.path().join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, body).unwrap();
    }
    dir
}

/// The ecosystems of [`ROWS`] a repository of these files is in, `any` aside.
fn of(files: &[(&str, &str)]) -> Vec<String> {
    let rows = Ecosystems::parse(ROWS).unwrap();
    let dir = repo(files);
    let mut found = rows.of(dir.path());
    assert!(
        found.remove("any"),
        "a row with no claim is every repository"
    );
    found.into_iter().map(str::to_string).collect()
}

const PIN: &str = "[toolchain]\nchannel = \"nightly-2026-05-28\"\n";

fn locked(name: &str) -> String {
    format!("version = 4\n\n[[package]]\nname = \"{name}\"\nversion = \"1.0.0\"\n")
}

#[test]
fn each_giveaway_file_puts_a_repo_in_its_own_ecosystem_and_no_other() {
    for (file, ecosystem) in [
        ("Cargo.toml", "rust"),
        ("mock/Cargo.toml", "rust"),
        ("deno.json", "deno"),
        ("deno.jsonc", "deno"),
        ("deno.lock", "deno"),
        ("package.json", "node"),
    ] {
        assert_eq!(of(&[(file, "{}\n")]), [ecosystem], "{file}");
    }
    assert!(of(&[]).is_empty());
}

#[test]
fn a_directory_of_the_files_name_is_not_the_file() {
    assert!(of(&[("Cargo.toml/inner", "")]).is_empty());
}

#[test]
fn a_narrower_ecosystem_needs_the_wider_one_and_its_own_claim() {
    // Mutation: `within` read for the variant alone and not as a claim.
    let manifest = ("Cargo.toml", "[package]\n");
    let root = ("rust-toolchain.toml", PIN);
    let inner = ("mock/rust-toolchain.toml", PIN);
    assert_eq!(of(&[manifest]), ["rust"]);
    assert!(of(&[root]).is_empty(), "a pin without a manifest");
    assert_eq!(of(&[manifest, root]), ["rust", "rust_nightly"]);
    assert_eq!(of(&[manifest, inner]), ["rust", "rust_nightly"]);
    let under_mock = ("mock/Cargo.toml", "[workspace]\n");
    assert_eq!(of(&[under_mock, root]), ["rust", "rust_nightly"]);
}

#[test]
fn a_lock_is_asked_for_every_package_it_holds() {
    // Mutation: an array read at its first item, or a name found in what
    // depends on it or inside a longer one.
    let manifest = ("Cargo.toml", "[package]\n");
    for name in ["webpki-roots", "webpki-root-certs"] {
        for at in ["Cargo.lock", "mock/Cargo.lock"] {
            let after_another = format!("{}{}", locked("adler2"), &locked(name)[12 ..]);
            for lock in [&locked(name), &after_another] {
                assert_eq!(
                    of(&[manifest, (at, lock)]),
                    ["rust", "rust_network"],
                    "{name} in {at}"
                );
                assert!(of(&[(at, lock)]).is_empty(), "no manifest");
            }
        }
    }
    let depends =
        "[[package]]\nname = \"x\"\nversion = \"1.0.0\"\ndependencies = [\n \"webpki-roots\",\n]\n";
    for lock in [&locked("webpki-roots-extra"), &locked("rustls"), depends] {
        assert_eq!(of(&[manifest, ("Cargo.lock", lock)]), ["rust"], "{lock}");
    }
}

#[test]
fn a_channel_is_read_as_the_value_it_is() {
    let nightly = |body: &str| {
        of(&[("Cargo.toml", ""), ("rust-toolchain.toml", body)]).contains(&"rust_nightly".into())
    };
    for yes in [
        "[toolchain]\nchannel = \"nightly\"\n",
        "[toolchain]\nchannel=\"nightly-2026-05-28\"\n",
        "[toolchain]\n  channel  =  'nightly'\ncomponents = [\"clippy\"]\n",
        "toolchain = { channel = \"nightly\" }\n",
    ] {
        assert!(nightly(yes), "{yes:?}");
    }
    for no in [
        "",
        "[toolchain]\nchannel = \"stable\"\n# was nightly until 2026\n",
        "[toolchain]\n# channel = \"nightly\"\nchannel = \"1.89.0\"\n",
        "[toolchain]\nchannels = \"nightly\"\n",
        // the key under no table, and a value that is no text
        "channel = \"nightly\"\n",
        "[toolchain]\nchannel = 1\n",
        "[toolchain.channel]\nnightly = \"nightly\"\n",
    ] {
        assert!(!nightly(no), "{no:?}");
    }
}

#[test]
fn a_file_that_does_not_parse_holds_nothing_and_the_next_one_is_still_asked() {
    // Mutation: the first file's failure ending the question.
    let manifest = ("Cargo.toml", "[package]\n");
    let broken = ("rust-toolchain.toml", "[toolchain\nchannel = \"nightly\"\n");
    assert_eq!(of(&[manifest, broken]), ["rust"]);
    assert_eq!(
        of(&[manifest, broken, ("mock/rust-toolchain.toml", PIN)]),
        ["rust", "rust_nightly"]
    );
}

#[test]
fn every_claim_of_a_row_has_to_hold() {
    // Mutation: the claims joined with "or".
    let rows = Ecosystems::parse(
        "[both]\nhas = [\"a.toml\"]\n[both.holds]\nin = [\"b.toml\"]\nat = \"k\"\nis = [\"v\"]\n",
    )
    .unwrap();
    let is_in = |files: &[(&str, &str)]| rows.of(repo(files).path()).contains("both");
    assert!(is_in(&[("a.toml", ""), ("b.toml", "k = \"v\"\n")]));
    assert!(!is_in(&[("a.toml", "")]));
    assert!(!is_in(&[("b.toml", "k = \"v\"\n")]));
    // The whole value under `is`, where `starts` would take its beginning.
    assert!(!is_in(&[("a.toml", ""), ("b.toml", "k = \"vv\"\n")]));
}

#[test]
fn a_part_of_a_part_is_a_part_and_is_in_only_where_the_whole_line_holds() {
    let rows = Ecosystems::parse(
        "[a]\nhas = [\"a\"]\n[b]\nwithin = \"a\"\nhas = [\"b\"]\n[c]\nwithin = \"b\"\nhas = \
         [\"c\"]\n",
    )
    .unwrap();
    assert!(rows.is_part_of("c", "a"));
    assert!(rows.is_part_of("c", "b"));
    assert!(!rows.is_part_of("a", "c"));
    assert!(!rows.is_part_of("a", "a"), "nothing is a part of itself");
    assert_eq!(rows.wider("c").collect::<Vec<_>>(), ["b", "a"]);
    let names = |files: &[(&str, &str)]| {
        let dir = repo(files);
        rows.of(dir.path())
            .into_iter()
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    assert_eq!(names(&[("a", ""), ("b", ""), ("c", "")]), ["a", "b", "c"]);
    // `b` claims it, and what `b` is within does not.
    assert_eq!(names(&[("b", ""), ("c", "")]), Vec::<String>::new());
    assert_eq!(names(&[("a", ""), ("c", "")]), ["a"]);
}

#[test]
fn a_row_that_could_not_mean_what_it_says_is_refused_by_its_name() {
    let holds = |keys: &str| format!("[x.holds]\n{keys}\n");
    for (rows, refused) in [
        (
            "[x]\nwithin = \"y\"\n".into(),
            RowsError::WithinNothing("x".into(), "y".into()),
        ),
        (
            // the row the bad `within` stands in, and not the one the walk began at
            "[a]\nwithin = \"x\"\n[x]\nwithin = \"y\"\n".into(),
            RowsError::WithinNothing("x".into(), "y".into()),
        ),
        (
            "[x]\nwithin = \"x\"\n".into(),
            RowsError::WithinItself("x".into()),
        ),
        (
            // `a` leads into the circle and is no part of it
            "[a]\nwithin = \"x\"\n[x]\nwithin = \"y\"\n[y]\nwithin = \"x\"\n".into(),
            RowsError::WithinItself("x".into()),
        ),
        (
            "[x_required]\n".into(),
            RowsError::Unspellable("x_required".into()),
        ),
        (
            "[x_suggested]\n".into(),
            RowsError::Unspellable("x_suggested".into()),
        ),
        ("[\"x+y\"]\n".into(), RowsError::Unspellable("x+y".into())),
        ("[\"\"]\n".into(), RowsError::Unspellable(String::new())),
        (
            "[x]\nhas = []\n".into(),
            RowsError::Empty("x".into(), "has"),
        ),
        (
            holds("in = []\nat = \"k\"\nis = [\"v\"]"),
            RowsError::Empty("x".into(), "holds.in"),
        ),
        (
            holds("in = [\"f\"]\nat = \"\"\nis = [\"v\"]"),
            RowsError::Empty("x".into(), "holds.at"),
        ),
        (
            holds("in = [\"f\"]\nat = \"k..l\"\nis = [\"v\"]"),
            RowsError::Empty("x".into(), "holds.at"),
        ),
        (
            holds("in = [\"f\"]\nat = \"k\""),
            RowsError::Empty("x".into(), "holds.is"),
        ),
    ] {
        let said = refused.to_string();
        assert_eq!(Ecosystems::parse(&rows), Err(refused), "{rows}");
        assert!(rows.contains("[\"\"]") || said.contains("`x"), "{said}");
    }
}

#[test]
fn a_misspelt_key_is_refused_by_its_row_rather_than_read_as_every_repo() {
    // The row would otherwise make no claim at all and be every repository. The
    // row's name is said, since the key stands under it and may stand under
    // several.
    for (rows, key) in [
        ("[a]\n[x]\nhave = [\"Cargo.toml\"]\n", "have"),
        ("[a]\n[x]\nwithn = \"a\"\n", "withn"),
        (
            "[x.holds]\nin = [\"f\"]\nat = \"k\"\nis = [\"v\"]\nbegins = [\"w\"]\n",
            "begins",
        ),
        ("[x]\nholds = { in = [\"f\"], is = [\"v\"] }\n", "at"),
        ("[x]\nholds = { at = \"k\", is = [\"v\"] }\n", "in"),
    ] {
        let Err(e @ RowsError::Misread(..)) = Ecosystems::parse(rows) else {
            panic!("{rows} was read");
        };
        let line = e.to_string();
        assert!(line.contains("`x`"), "{line}");
        assert!(line.contains(&format!("`{key}`")), "{line}");
    }
    // A date is no text, and read as one it would be a value no file is asked
    // for, so the row would be no repository.
    for rows in [
        "[x]\nhas = [2026-05-28]\n",
        "[x.holds]\nin = [\"f\"]\nat = \"k\"\nis = [2026-05-28]\n",
    ] {
        assert!(Ecosystems::parse(rows).is_err(), "{rows} was read");
    }
    // A row that is no table is misread as well, and a file that is no toml has
    // no row to name.
    assert!(matches!(
        Ecosystems::parse("x = 1\n"),
        Err(RowsError::Misread(row, _)) if row == "x"
    ));
    assert!(matches!(
        Ecosystems::parse("[x\n"),
        Err(RowsError::Unread(_))
    ));
    // The control: no file and an empty one declare nothing, which is no fault.
    assert_eq!(Ecosystems::parse(""), Ok(Ecosystems::default()));
}

#[test]
fn a_blank_in_a_list_is_refused_as_an_empty_list_is() {
    // Every value starts with a blank, so a repo pinned to stable would be in
    // the nightly set by it, and no repo has a file of no name.
    for (row, key) in [
        ("has = [\"\"]", "has"),
        ("has = [\"Cargo.toml\", \" \"]", "has"),
        (
            "holds = { in = [\"\"], at = \"k\", is = [\"v\"] }",
            "holds.in",
        ),
        (
            "holds = { in = [\"f\"], at = \" .k\", is = [\"v\"] }",
            "holds.at",
        ),
        (
            "holds = { in = [\"f\"], at = \"k\", is = [\"\"] }",
            "holds.is",
        ),
        (
            "holds = { in = [\"f\"], at = \"k\", starts = [\"v\", \"\"] }",
            "holds.starts",
        ),
        ("holds = { in = [\"f\"], at = \"k\" }", "holds.is"),
    ] {
        assert_eq!(
            Ecosystems::parse(&format!("[x]\n{row}\n")),
            Err(RowsError::Empty("x".into(), key)),
            "{row}"
        );
    }
}
