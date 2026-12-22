//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The built launcher, run over a manifest that holds keys of the engine
//! beside the pin, reaches the engine.
//!
//! `homma.toml` is the engine's manifest whole, so its keys are the engine's to
//! judge, and the launcher refuses none of them for naming no setting of its
//! own. What it still refuses is about its own settings: a key of the person's
//! file that is no setting, and a setting of the person's scope written into
//! the manifest. Both hold for a layer of the manifest as for the manifest.
//!
//! The engine here is a script standing in for one, placed by the launcher
//! from a row of `homma.local.toml`.

#[path = "support/placed.rs"]
mod placed;

use std::path::PathBuf;
use std::process::Output;

use placed::{Placed, said};

/// What the stand-in engine prints when it runs.
const REACHED: &str = "the stand-in engine ran";

/// The repository, and what a test here writes into it.
struct Fixture(Placed);

/// A repository whose `homma.toml` is the pin and then `engine_keys`, the
/// engine's own part of the manifest.
fn fixture(engine_keys: &str) -> Fixture {
    Fixture(Placed::new(
        &format!("#!/bin/sh\necho '{REACHED}'\n"),
        engine_keys,
    ))
}

impl Fixture {
    /// The built launcher run in the repository with `args`.
    fn run(&self, args: &[&str]) -> Output {
        self.0.launcher(args).output().unwrap()
    }

    /// The person's settings file, the one the launcher reads beside the
    /// manifest.
    fn persons_file(&self) -> PathBuf {
        self.0.path("cfg/homma.toml")
    }

    fn write_manifest(&self, text: &str) {
        std::fs::write(self.0.path("repo/homma.toml"), text).unwrap();
    }

    fn manifest(&self) -> String {
        std::fs::read_to_string(self.0.path("repo/homma.toml")).unwrap()
    }

    /// The `defaults` layer of the manifest, which is always read.
    fn write_layer(&self, text: &str) {
        std::fs::write(self.0.path("repo/homma.defaults.toml"), text).unwrap();
    }
}

/// The run reached the stand-in engine and ended well.
fn assert_reached(out: &Output) {
    assert!(
        out.status.success(),
        "the launcher did not reach the engine: {}",
        said(out)
    );
    assert!(
        String::from_utf8_lossy(&out.stdout).contains(REACHED),
        "the engine did not run: {}",
        said(out)
    );
}

/// The run was refused before the engine ran, with a line holding every one of
/// `words`.
fn assert_refused(out: &Output, words: &[&str]) {
    assert!(
        !out.status.success(),
        "the launcher did not refuse: {}",
        said(out)
    );
    assert!(
        !String::from_utf8_lossy(&out.stdout).contains(REACHED),
        "the engine ran though the launcher refused: {}",
        said(out)
    );
    let err = String::from_utf8_lossy(&out.stderr);
    for word in words {
        assert!(
            err.contains(word),
            "the refusal does not say {word:?}: {}",
            said(out)
        );
    }
}

#[test]
fn a_top_level_key_of_the_engine_beside_the_pin_reaches_the_engine() {
    let f = fixture("content_repo = \"https://example.invalid/content.git\"\n");
    assert_reached(&f.run(&["status"]));
}

#[test]
fn a_table_of_the_engine_beside_the_pin_reaches_the_engine() {
    let f = fixture("\n[workspace]\nname = \"ws\"\n");
    assert_reached(&f.run(&["status"]));
}

#[test]
fn a_key_of_the_persons_file_that_is_no_setting_is_refused() {
    let f = fixture(
        "content_repo = \"https://example.invalid/content.git\"\n\n[workspace]\nname = \"ws\"\n",
    );
    std::fs::write(f.persons_file(), "not_a_setting = \"x\"\n").unwrap();
    let out = f.run(&["status"]);
    assert_refused(&out, &["\"not_a_setting\"", "no setting called"]);
    // The person's file shares its name with the manifest, so the line names
    // it by what it leaves out: a pin is read from the repository's file alone.
    assert!(
        !String::from_utf8_lossy(&out.stderr).contains("reads for no pin"),
        "the refusal is the repository file's, not the person's: {}",
        said(&out)
    );
    // The control: the same manifest with the person's file emptied runs, so
    // the refusal above is the person's file's and not the manifest's.
    std::fs::write(f.persons_file(), "").unwrap();
    assert_reached(&f.run(&["status"]));
}

#[test]
fn a_setting_of_the_persons_scope_in_the_manifest_is_refused() {
    let f = fixture(
        "content_repo = \"https://example.invalid/content.git\"\n\n[workspace]\nname = \"ws\"\n",
    );
    let engines = f.manifest();
    // A top-level key goes before the first table, so it is not read as the
    // table's.
    f.write_manifest(&format!("workspaces_root = \"/elsewhere\"\n{engines}"));
    assert_refused(&f.run(&["status"]), &[
        "\"workspaces_root\"",
        "user setting",
        "homma.toml",
    ]);
    // The control: the same manifest without the setting runs.
    f.write_manifest(&engines);
    assert_reached(&f.run(&["status"]));
}

#[test]
fn a_key_of_the_engine_in_a_layer_of_the_manifest_reaches_the_engine() {
    let f = fixture("");
    f.write_layer("content_repo = \"https://example.invalid/content.git\"\n");
    assert_reached(&f.run(&["status"]));
}

#[test]
fn a_setting_of_the_persons_scope_in_a_layer_is_refused() {
    let f = fixture("");
    let engines = "content_repo = \"https://example.invalid/content.git\"\n";
    f.write_layer(&format!("{engines}workspaces_root = \"/elsewhere\"\n"));
    assert_refused(&f.run(&["status"]), &[
        "\"workspaces_root\"",
        "user setting",
    ]);
    // The control: the same layer without the setting runs.
    f.write_layer(engines);
    assert_reached(&f.run(&["status"]));
}
