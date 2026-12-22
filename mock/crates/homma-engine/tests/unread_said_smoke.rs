//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital

//! An unread manifest entry is said once on stderr by every verb that loads the manifest,
//! besides `homma status`, which says it in its report.

mod support;
use support::bin;

const MANIFEST: &str = "homma_branch = \"dev\"\n[workspace]\nname = \"w\"\npath = \".\"\n";

fn stderr_of(root: &std::path::Path, args: &[&str]) -> String {
    let out = bin().arg("--dir").arg(root).args(args).output().unwrap();
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn a_verb_that_does_not_read_the_entry_says_it_once_on_stderr() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("homma.toml"),
        format!("{MANIFEST}[later]\nx = 1\n"),
    )
    .unwrap();
    let said = stderr_of(d.path(), &["hook", "doctor"]);
    assert_eq!(
        said.matches("which this engine does not read").count(),
        1,
        "{said}"
    );
    assert!(said.contains("`later`"), "{said}");
    // the status says it in its report and not again on stderr
    assert!(!stderr_of(d.path(), &["status"]).contains("which this engine does not read"));
    // Failing control: a manifest with nothing unread says nothing of it.
    std::fs::write(d.path().join("homma.toml"), MANIFEST).unwrap();
    assert!(!stderr_of(d.path(), &["hook", "doctor"]).contains("does not read"));
}

#[cfg(unix)]
#[test]
fn the_words_name_the_pin_the_launcher_reads_with_the_local_file_over_the_manifest() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("homma.toml"),
        format!("{MANIFEST}[later]\nx = 1\n"),
    )
    .unwrap();
    let said = stderr_of(d.path(), &["hook", "doctor"]);
    assert!(said.contains("the branch `dev`"), "{said}");
    assert!(said.contains("`homma pin update`"), "{said}");
    // a pin of the local file, which the launcher reads over the manifest's, is the one named
    std::fs::write(d.path().join("homma.local.toml"), "homma_tag = \"0.5.0\"\n").unwrap();
    let said = stderr_of(d.path(), &["hook", "doctor"]);
    assert!(said.contains("`homma_tag = \"0.5.0\"`"), "{said}");
    assert!(said.contains("`homma engine pin`"), "{said}");
    assert!(!said.contains("the branch"), "{said}");
}
