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
//! The engine here is a script standing in for one, named by a row of
//! `homma.local.toml` with a `file:` address and its digest, so the launcher
//! places it and runs it with nothing built and no network asked. The pin is a
//! full `homma_rev`, which is its own commit and asks no remote.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// What the stand-in engine prints when it runs.
const REACHED: &str = "the stand-in engine ran";

/// The commit the pin names and the row is of. No remote holds it, and none is
/// asked.
const REV: &str = "0123456789abcdef0123456789abcdef01234567";

/// A temporary repository with the stand-in engine and its row, and the
/// person's directories beside it.
struct Fixture {
    _dir:  tempfile::TempDir,
    repo:  PathBuf,
    home:  PathBuf,
    cache: PathBuf,
    cfg:   PathBuf,
}

/// The sha256 of the file at `path`, in lowercase hex.
fn sha256_of(path: &Path) -> String {
    let out = Command::new("sha256sum")
        .arg(path)
        .output()
        .expect("sha256sum runs");
    assert!(
        out.status.success(),
        "sha256sum failed on {}",
        path.display()
    );
    String::from_utf8(out.stdout)
        .unwrap()
        .split_whitespace()
        .next()
        .expect("sha256sum printed a digest")
        .to_string()
}

/// A repository whose `homma.toml` is the pin and then `engine_keys`, the
/// engine's own part of the manifest.
fn fixture(engine_keys: &str) -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let (repo, home, cache, cfg) = (
        root.join("repo"),
        root.join("home"),
        root.join("cache"),
        root.join("cfg"),
    );
    for d in [&repo, &home, &cache, &cfg] {
        std::fs::create_dir_all(d).unwrap();
    }
    // The script is never run from here: the launcher copies it into its cache
    // and runs the copy, so this process never holds open a file that runs.
    let engine = root.join("engine");
    std::fs::write(&engine, format!("#!/bin/sh\necho '{REACHED}'\n")).unwrap();
    let sha256 = sha256_of(&engine);
    std::fs::write(
        repo.join("homma.toml"),
        format!(
            "homma_rev = \"{REV}\"\nhomma_git = \"https://example.invalid/homma.git\"\n{engine_keys}"
        ),
    )
    .unwrap();
    std::fs::write(
        repo.join("homma.local.toml"),
        format!(
            "[homma_built.{target}]\nrev = \"{REV}\"\nurl = \"file://{engine}\"\nsha256 = \
             \"{sha256}\"\n",
            target = renki::TARGET,
            engine = engine.display(),
        ),
    )
    .unwrap();
    Fixture {
        _dir: dir,
        repo,
        home,
        cache,
        cfg,
    }
}

impl Fixture {
    /// The built launcher run in the repository with `args`, its environment
    /// all of this fixture's.
    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_homma"))
            .args(args)
            .current_dir(&self.repo)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap())
            .env("HOME", &self.home)
            .env("HOMMA_CACHE", &self.cache)
            .env("HOMMA_CONFIG", &self.cfg)
            .env("HOMMA_NO_SELF_UPDATE", "1")
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap()
    }

    /// The person's settings file, the one the launcher reads beside the
    /// manifest.
    fn persons_file(&self) -> PathBuf {
        self.cfg.join("homma.toml")
    }

    fn write_manifest(&self, text: &str) {
        std::fs::write(self.repo.join("homma.toml"), text).unwrap();
    }

    fn manifest(&self) -> String {
        std::fs::read_to_string(self.repo.join("homma.toml")).unwrap()
    }

    /// The `defaults` layer of the manifest, which is always read.
    fn write_layer(&self, text: &str) {
        std::fs::write(self.repo.join("homma.defaults.toml"), text).unwrap();
    }
}

fn said(out: &Output) -> String {
    format!(
        "exit {:?}\nstdout: {}\nstderr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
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
