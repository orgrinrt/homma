//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The declaration of a built file, read from a root manifest and refused for
//! each fault the deep dive lists.

use super::*;

const GOOD: &str = "dir = \"mock\"\npackage = \"eng\"\nbin = \"eng\"\npin_key = \"eng_built\"\n";

/// A tree whose root manifest is a virtual workspace holding `declarations`
/// as its `built` tables, with a cargo workspace `mock` of the package `eng`
/// (binary `eng`) and the package `lib` (binary `tool` through `[[bin]]`).
fn tree(declarations: &[&str]) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let mut root = String::from("[workspace]\nmembers = []\n");
    for text in declarations {
        root.push_str("\n[[workspace.metadata.homma.built]]\n");
        root.push_str(text);
    }
    let put = |path: &str, text: &str| {
        let full = d.path().join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, text).unwrap();
    };
    put("Cargo.toml", &root);
    put("mock/Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n");
    put(
        "mock/crates/eng/Cargo.toml",
        "[package]\nname = \"eng\"\nversion = \"0.1.0\"\npublish = false\n",
    );
    put("mock/crates/eng/src/main.rs", "fn main() {}\n");
    put(
        "mock/crates/lib/Cargo.toml",
        "[package]\nname = \"lib\"\nversion = \"0.1.0\"\n\n[[bin]]\nname = \"tool\"\npath = \"src/t.rs\"\n",
    );
    put("mock/crates/lib/src/t.rs", "fn main() {}\n");
    d
}

fn refused(declarations: &[&str]) -> String {
    let d = tree(declarations);
    declared(d.path()).unwrap_err().to_string()
}

#[test]
fn a_declaration_is_read_with_each_field_it_names() {
    // fails where `revision_var`, `rustflags` or `answers` is not carried into the value
    let text = format!(
        "{GOOD}revision_var = \"REV\"\nrustflags = [\"-C\", \"opt-level=3\"]\nanswers = [\"--version\"]\n"
    );
    let d = tree(&[&text]);
    let read = declared(d.path()).unwrap();
    assert_eq!(read, vec![Built {
        dir:          "mock".into(),
        package:      "eng".into(),
        bin:          "eng".into(),
        pin_key:      "eng_built".into(),
        revision_var: Some("REV".into()),
        rustflags:    vec!["-C".into(), "opt-level=3".into()],
        answers:      Some(vec!["--version".into()]),
    }]);
}

#[test]
fn the_optional_fields_left_out_are_none_and_a_root_with_no_manifest_builds_nothing() {
    // fails where a left-out field reads as an empty string or an empty list of arguments
    let d = tree(&[GOOD]);
    let read = declared(d.path()).unwrap();
    assert_eq!(read[0].revision_var, None);
    assert!(read[0].rustflags.is_empty());
    assert_eq!(read[0].answers, None);
    // a root with no manifest at all builds nothing
    let none = tempfile::tempdir().unwrap();
    assert!(declared(none.path()).unwrap().is_empty());
}

#[test]
fn a_root_package_declares_under_package_metadata() {
    // fails where only the virtual root's table is read
    let d = tree(&[]);
    std::fs::write(
        d.path().join("Cargo.toml"),
        format!(
            "[package]\nname = \"root\"\nversion = \"0.1.0\"\n\n[[package.metadata.homma.built]]\n{GOOD}"
        ),
    )
    .unwrap();
    let read = declared(d.path()).unwrap();
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].pin_key, "eng_built");
}

#[test]
fn a_repository_declaring_none_builds_nothing() {
    // fails where an absent table is an error or a file
    let d = tree(&[]);
    assert!(declared(d.path()).unwrap().is_empty());
}

#[test]
fn a_binary_is_found_by_a_bin_table_the_package_name_or_the_bin_directory() {
    // fails where `[[bin]]`, `src/main.rs` or `src/bin` is not looked at
    let tool = "dir = \"mock\"\npackage = \"lib\"\nbin = \"tool\"\npin_key = \"tool_built\"\n";
    let d = tree(&[GOOD, tool]);
    std::fs::create_dir_all(d.path().join("mock/crates/eng/src/bin/other")).unwrap();
    std::fs::write(
        d.path().join("mock/crates/eng/src/bin/other/main.rs"),
        "fn main() {}",
    )
    .unwrap();
    std::fs::write(
        d.path().join("mock/crates/eng/src/bin/more.rs"),
        "fn main() {}",
    )
    .unwrap();
    let more = "dir = \"mock\"\npackage = \"eng\"\nbin = \"more\"\npin_key = \"more_built\"\n";
    let other = "dir = \"mock\"\npackage = \"eng\"\nbin = \"other\"\npin_key = \"other_built\"\n";
    std::fs::write(
        d.path().join("Cargo.toml"),
        format!(
            "[workspace]\nmembers = []\n{}",
            [GOOD, tool, more, other]
                .iter()
                .map(|t| format!("\n[[workspace.metadata.homma.built]]\n{t}"))
                .collect::<String>()
        ),
    )
    .unwrap();
    assert_eq!(declared(d.path()).unwrap().len(), 4);
}

#[test]
fn each_required_field_missing_or_empty_is_refused_naming_it() {
    // fails where a required field has no refusal or the refusal does not name the field
    for field in ["dir", "package", "bin", "pin_key"] {
        let without: String = GOOD
            .lines()
            .filter(|l| !l.starts_with(field))
            .map(|l| format!("{l}\n"))
            .collect();
        let said = refused(&[&without]);
        assert!(
            said.contains(&format!("`{field}` is missing or empty")),
            "{said}"
        );
        let empty = GOOD.replace(
            GOOD.lines().find(|l| l.starts_with(field)).unwrap(),
            &format!("{field} = \"\""),
        );
        let said = refused(&[&empty]);
        assert!(
            said.contains(&format!("`{field}` is missing or empty")),
            "{said}"
        );
    }
}

#[test]
fn an_empty_revision_var_or_answers_is_refused() {
    // fails where an empty variable name or an empty argument list is taken as given
    let said = refused(&[&format!("{GOOD}revision_var = \"\"\n")]);
    assert!(said.contains("`revision_var` is empty"), "{said}");
    let said = refused(&[&format!("{GOOD}answers = []\n")]);
    assert!(said.contains("`answers` is empty"), "{said}");
}

#[test]
fn an_unknown_field_is_refused_naming_it() {
    // fails where a misspelt field is skipped
    let said = refused(&[&format!("{GOOD}revison_var = \"REV\"\n")]);
    assert!(said.contains("`revison_var` is not a field"), "{said}");
}

#[test]
fn a_directory_that_is_not_a_cargo_workspace_or_not_inside_the_repository_is_refused() {
    // fails where `dir` is joined without a look at it
    let said = refused(&[&GOOD.replace("\"mock\"", "\"nowhere\"")]);
    assert!(said.contains("holds no cargo workspace"), "{said}");
    for bad in ["../mock", "/mock"] {
        let said = refused(&[&GOOD.replace("\"mock\"", &format!("\"{bad}\""))]);
        assert!(
            said.contains("is not a directory inside the repository"),
            "{said}"
        );
    }
}

#[test]
fn a_package_not_in_the_workspace_or_a_binary_it_does_not_declare_is_refused() {
    // fails where the package or the binary is taken on its name alone
    let said = refused(&[&GOOD.replace("package = \"eng\"", "package = \"ghost\"")]);
    assert!(
        said.contains("`ghost` is not a package of `mock`"),
        "{said}"
    );
    let said = refused(&[&GOOD.replace("bin = \"eng\"", "bin = \"nope\"")]);
    assert!(said.contains("declares no binary `nope`"), "{said}");
}

#[test]
fn two_declarations_of_one_binary_or_of_one_pin_key_are_refused() {
    // fails where a repeated `bin` or `pin_key` is let through
    let tool = "dir = \"mock\"\npackage = \"lib\"\nbin = \"tool\"\npin_key = \"tool_built\"\n";
    let same_bin = tool.replace("lib", "eng").replace("\"tool\"", "\"eng\"");
    let said = refused(&[GOOD, &same_bin]);
    assert!(said.contains("same `bin`"), "{said}");
    let same_key = tool.replace("tool_built", "eng_built");
    let said = refused(&[GOOD, &same_key]);
    assert!(said.contains("same `pin_key`"), "{said}");
}

#[test]
fn a_field_that_is_no_text_is_refused_by_its_kind() {
    // fails where a number, a boolean or an array in a field that takes text is read as some
    // text, so the declaration goes on to a refusal that is not the field's, or none
    for field in ["dir", "package", "bin", "pin_key"] {
        let line = GOOD.lines().find(|l| l.starts_with(field)).unwrap();
        for wrong in ["3", "true", "[\"a\"]"] {
            let said = refused(&[&GOOD.replace(line, &format!("{field} = {wrong}"))]);
            assert!(
                said.contains(&format!("`{field}` is missing or empty")),
                "{field} = {wrong}: {said}"
            );
        }
    }
    // a field that may be left out is none when left out, and refused as no string when it is
    // some other kind of value, not as an empty one
    for wrong in ["3", "true", "[\"a\"]"] {
        let said = refused(&[&format!("{GOOD}revision_var = {wrong}\n")]);
        assert!(
            said.contains("`revision_var` is not a string"),
            "{wrong}: {said}"
        );
    }
}

#[test]
fn rustflags_and_answers_that_are_no_arrays_of_text_are_refused() {
    // fails where a text, a table or an array with a number in it is read as arguments, or
    // where it is refused with the words of another fault
    for field in ["rustflags", "answers"] {
        for wrong in ["\"x\"", "3", "[1]", "[\"a\", 1]", "[[\"a\"]]", "{ a = \"b\" }"] {
            let said = refused(&[&format!("{GOOD}{field} = {wrong}\n")]);
            assert!(
                said.contains(&format!("`{field}` is not an array of strings")),
                "{field} = {wrong}: {said}"
            );
        }
    }
}

#[test]
fn a_built_that_is_no_array_of_tables_is_refused() {
    // fails where `built` as a text, a table or a table of values, or an array holding no
    // table, reads as no declaration or as a declaration with no fields
    let d = tree(&[]);
    for (wrong, why) in [
        ("built = \"mock\"\n", "`built` is not an array of tables"),
        ("built = 3\n", "`built` is not an array of tables"),
        (
            "built = { dir = \"mock\" }\n",
            "`built` is not an array of tables",
        ),
        ("built = [1]\n", "it is not a table"),
        ("built = [\"mock\"]\n", "it is not a table"),
    ] {
        let manifest = format!("[workspace]\nmembers = []\n\n[workspace.metadata.homma]\n{wrong}");
        std::fs::write(d.path().join("Cargo.toml"), manifest).unwrap();
        let said = declared(d.path()).unwrap_err().to_string();
        assert!(said.contains(why), "{wrong}: {said}");
    }
}

#[test]
fn this_repositorys_own_declaration_is_read_as_the_one_file_its_release_builds() {
    // fails where the release's reader refuses the declaration of the root manifest above this
    // crate, or reads another set of files, another key or another way to run the built file than
    // the engine's own
    let read = declared(Path::new("../../..")).unwrap();
    assert_eq!(read, vec![Built {
        dir:          "mock".into(),
        package:      "homma-engine".into(),
        bin:          "homma-engine".into(),
        pin_key:      "homma_built".into(),
        revision_var: Some("RENKI_REVISION".into()),
        rustflags:    Vec::new(),
        answers:      Some(vec!["--version".into()]),
    }]);
}

#[test]
fn a_refusal_names_the_declaration_by_its_place() {
    // fails where the place of the declaration is left out of the words
    let tool = "dir = \"mock\"\npackage = \"lib\"\nbin = \"tool\"\npin_key = \"eng_built\"\n";
    let said = refused(&[GOOD, tool]);
    assert!(
        said.starts_with("the built file declaration 2 (`tool`): "),
        "{said}"
    );
}
