//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital

//! The engine, its core crate and the launcher take one renki, so one is built for all three and a
//! fix reaches each.
//!
//! Read off the two lockfiles, the engine's workspace's and the launcher's, since what is built is
//! what they resolved and not what a manifest asks for, and off the three manifests, which hold
//! the same requirement for the same crate.

use toml::Table;

const ENGINE_LOCK: &str = include_str!("../../../Cargo.lock");
const LAUNCHER_LOCK: &str = include_str!("../../../../Cargo.lock");
const SHARED: [&str; 5] =
    ["renki", "renki-config", "renki-dirs", "renki-manifest", "renki-manifest-serde"];

/// Each `version source` a lock resolves `name` to.
fn resolved(lock: &str, name: &str) -> Vec<String> {
    let lock: Table = lock.parse().expect("a lockfile is toml");
    lock.get("package")
        .and_then(|p| p.as_array())
        .into_iter()
        .flatten()
        .filter(|p| p.get("name").and_then(|n| n.as_str()) == Some(name))
        .map(|p| {
            let field = |k: &str| p.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
            format!("{} {}", field("version"), field("source"))
        })
        .collect()
}

#[test]
fn the_engine_and_the_launcher_resolve_one_renki() {
    for name in SHARED {
        let launcher = resolved(LAUNCHER_LOCK, name);
        assert_eq!(
            launcher.len(),
            1,
            "the launcher resolves `{name}` once: {launcher:?}"
        );
        assert_eq!(
            resolved(ENGINE_LOCK, name),
            launcher,
            "the engine resolves `{name}` apart from the launcher"
        );
    }
}

#[test]
fn the_check_tells_two_renkis_apart() {
    // Failing control: the same name at another version or source reads as another renki.
    let one = "[[package]]\nname = \"renki\"\nversion = \"0.0.3\"\nsource = \"registry+x\"\n";
    let other = "[[package]]\nname = \"renki\"\nversion = \"0.0.5\"\nsource = \"git+y\"\n";
    assert_ne!(resolved(one, "renki"), resolved(other, "renki"));
    assert_eq!(resolved(one, "renki"), ["0.0.3 registry+x"]);
}

// The launcher owns the rule that renki is required exactly, and the engine takes the same renki,
// so its manifest is held to the same predicate, read from the launcher's tests by path.
#[path = "../../../../launcher/tests/support/renki_requirements.rs"]
mod renki_requirements;

const ENGINE_MANIFEST: &str = include_str!("../Cargo.toml");
const CORE_MANIFEST: &str = include_str!("../../homma-core/Cargo.toml");
const LAUNCHER_MANIFEST: &str = include_str!("../../../../launcher/Cargo.toml");

#[test]
fn the_engine_and_its_core_crate_take_their_renki_crates_exactly() {
    for (who, manifest) in [("the engine", ENGINE_MANIFEST), ("its core crate", CORE_MANIFEST)] {
        assert!(
            renki_requirements::names_renki(manifest),
            "{who} stopped depending on renki, so the check below would pass over an empty set"
        );
        let loose = renki_requirements::loose_renki(manifest);
        assert!(
            loose.is_empty(),
            "a renki requirement of {who} that is not `=x.y.z` takes newer releases than the \
             launcher's: {loose:#?}"
        );
    }
}

/// The requirement each manifest names for `crate_name`, one for each table that names it.
fn requirements(manifest: &str, crate_name: &str) -> Vec<String> {
    renki_requirements::required(manifest)
        .into_iter()
        .filter(|(name, _)| name == crate_name)
        .map(|(_, req)| req)
        .collect()
}

#[test]
fn the_core_crate_takes_the_renki_crates_it_reads_the_pin_with_at_the_launchers_versions() {
    // The launcher names renki and the contracts crate; the core crate names those two and the
    // manifest crate, which the launcher takes through renki and the lock holds equal.
    for name in ["renki", "renki-config"] {
        let launcher = requirements(LAUNCHER_MANIFEST, name);
        assert_eq!(
            launcher.len(),
            1,
            "the launcher names `{name}` once: {launcher:?}"
        );
        assert_eq!(
            requirements(CORE_MANIFEST, name),
            launcher,
            "the core crate takes `{name}` at another requirement than the launcher"
        );
    }
    assert_eq!(
        requirements(ENGINE_MANIFEST, "renki"),
        requirements(LAUNCHER_MANIFEST, "renki"),
        "the engine takes renki at another requirement than the launcher"
    );
    assert_eq!(
        requirements(CORE_MANIFEST, "renki-manifest").len(),
        1,
        "the core crate names the manifest crate once"
    );
    // the core crate takes no renki crate the check above does not hold
    let mut named: Vec<String> = renki_requirements::required(CORE_MANIFEST)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    named.sort();
    assert_eq!(named, ["renki", "renki-config", "renki-manifest"]);
}

#[test]
fn the_requirement_check_tells_two_requirements_of_one_crate_apart() {
    // Failing control: the same crate at another version reads as another requirement.
    let one = "[dependencies]\nrenki = \"=0.0.5-rc.7\"\n";
    let other = "[target.'cfg(unix)'.dependencies]\nrenki = \"=0.0.5-rc.6\"\n";
    assert_ne!(requirements(one, "renki"), requirements(other, "renki"));
    assert_eq!(requirements(other, "renki"), ["=0.0.5-rc.6"]);
    assert!(requirements(one, "renki-config").is_empty());
}

#[test]
fn the_engine_check_flags_a_caret_requirement_under_the_unix_target() {
    // Failing control: the shape the engine's manifest has, in its loose form.
    let caret =
        "[target.'cfg(unix)'.dependencies]\nrenki = \"0.0.5-rc.4\"\nrenki-dirs = \"0.0.2\"\n";
    assert_eq!(renki_requirements::loose_renki(caret), vec![
        ("renki".to_string(), "0.0.5-rc.4".to_string()),
        ("renki-dirs".to_string(), "0.0.2".to_string()),
    ]);
}
