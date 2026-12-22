//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The pin the launcher reads does not break the engine that reads the same
//! file afterwards.
//!
//! One file serves two programs. The launcher reads `homma_branch` and its
//! siblings to decide which engine to build, and the table of built files
//! beside them; the engine then parses the whole file with
//! `deny_unknown_fields` and would reject the very key that selected it. It
//! did: adding the pin to a real workspace made every command fail with
//! `unknown field homma_branch`, after the launcher had already used it.
//!
//! Only this crate can hold both ends. The engine must not depend on its
//! launcher, and the launcher treats the config as text so it stays engine
//! agnostic, so neither can check the other alone.
//!
//! It also pins the root workspace's `exclude = ["mock"]`, at no cost: without
//! it cargo drags the engine's crates in as implicit members of a root that
//! declares no `workspace.package` at all, and this file stops compiling.
//!
//! **What this covers**: every key the descriptor names, read off the
//! descriptor rather than rebuilt from a prefix. A key `renki` adds arrives
//! here as a missing field rather than as a case nobody wrote.

use homma::TOOL;
use notko::{Maybe, Outcome};
use renki::Header;
use renki_config::{StackedBuilt, Walk};

/// A workspace config carrying one pin key and the minimum the engine needs.
fn config_with(key: &str, value: &str) -> String {
    format!("{key} = \"{value}\"\n\n[workspace]\nname = \"ws\"\n")
}

/// A workspace config carrying one row of the table of built files, under `key`.
fn config_with_row(key: &str) -> String {
    format!(
        "[workspace]\nname = \"ws\"\n\n[{key}.x86_64-unknown-linux-gnu]\nrev = \
         \"0123456789abcdef0123456789abcdef01234567\"\nurl = \"https://example.invalid/homma\"\n\
         sha256 = \"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\"\n"
    )
}

/// What the launcher takes out of a config, read as it reads one: from the file, through the
/// launcher library's own reader, with every layer beside it.
struct Read {
    /// Whether the pin or the url beside it was found.
    pin_or_url: bool,
    /// How many rows of the table of built files were walked, each one whole.
    rows:       usize,
}

fn launcher_reads(text: &str) -> Read {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("homma.toml");
    std::fs::write(&path, text).unwrap();
    renki::with_manifest(&path, |stack| {
        let header = Header::parse(&TOOL, &stack);
        let mut walk = StackedBuilt::new(stack, TOOL.pin_keys.built);
        let mut rows = 0;
        while let Maybe::Is(step) = walk.step() {
            assert!(
                matches!(step, Outcome::Ok(_)),
                "the launcher refused the row"
            );
            rows += 1;
        }
        Ok(Read {
            pin_or_url: header.pin.is_some() || header.url.is_some(),
            rows,
        })
    })
    .expect("the launcher reads the config")
}

/// Every key the launcher reads, with a config carrying it in the shape it expects.
///
/// Destructured rather than read field by field, so a key added to `PinKeys`
/// stops this compiling instead of quietly going untested.
fn every_key() -> Vec<(&'static str, String)> {
    let renki::PinKeys {
        version,
        rev,
        tag,
        branch,
        git,
        built,
    } = TOOL.pin_keys;
    vec![
        (rev, config_with(rev, "22272ce84950")),
        (tag, config_with(tag, "0.1.0")),
        (branch, config_with(branch, "dev")),
        (version, config_with(version, "0.1.0")),
        (git, config_with(git, "ssh://git@example.invalid/x.git")),
        (built, config_with_row(built)),
    ]
}

#[test]
fn the_engine_accepts_every_key_the_launcher_reads() {
    for (key, text) in every_key() {
        let parsed = homma_core::Config::parse(&text);
        assert!(
            parsed.is_ok(),
            "the engine rejects `{key}`, which the launcher reads from the same \
             file: {:?}",
            parsed.err()
        );
        // Taken as an entry of a newer engine is no acceptance: the engine reads the key's name.
        let unread = parsed.unwrap().unread;
        assert!(
            unread.is_empty(),
            "the engine takes `{key}` for an entry it does not read: {unread:?}"
        );
    }
}

#[test]
fn the_launcher_reads_every_key_this_test_claims_it_does() {
    // The control on the list above. Without it the first test would pass by
    // asserting the engine tolerates six keys nobody looks at, which is a
    // statement about nothing.
    for (key, text) in every_key() {
        let read = launcher_reads(&text);
        if key == TOOL.pin_keys.built {
            assert_eq!(read.rows, 1, "the launcher reads no row from `{key}`");
        } else {
            assert!(
                read.pin_or_url,
                "the launcher reads nothing from `{key}`, so this list is wrong"
            );
        }
    }
}

#[test]
fn the_built_key_of_the_descriptor_is_the_one_the_engine_is_told_of() {
    assert_eq!(TOOL.pin_keys.built, "homma_built");
}

#[test]
fn a_key_that_is_not_a_pin_is_still_rejected_by_the_engine() {
    // The other control. `deny_unknown_fields` is what makes a typo visible,
    // and the fix above must not have turned it off wholesale.
    let text = config_with("homma_brunch", "dev");
    assert!(
        homma_core::Config::parse(&text).is_err(),
        "a misspelled key parsed, so the engine no longer catches typos"
    );
    let text = config_with_row("homma_bulit");
    assert!(
        homma_core::Config::parse(&text).is_err(),
        "a misspelled table of built files parsed, so the engine no longer catches typos"
    );
}

#[test]
fn the_pin_the_workspace_actually_uses_parses_at_both_ends() {
    // `homma_branch` specifically, because that is what a workspace here
    // carries and what produced the failure.
    let text = config_with("homma_branch", "dev");

    assert!(
        launcher_reads(&text).pin_or_url,
        "the launcher found no pin"
    );

    let cfg = homma_core::Config::parse(&text).expect("the engine rejected it");
    assert_eq!(cfg.workspace.name, "ws");
}
