//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The tag convention a repo keeps, and the versions a registry holds.

use super::*;

#[test]
fn the_tag_name_follows_the_repos_convention() {
    let v = Version::new(1, 2, 3);
    assert_eq!(tag_name(&[], &v), "v1.2.3");
    assert_eq!(tag_name(&["v0.1.0".into()], &v), "v1.2.3");
    assert_eq!(tag_name(&["0.1.0".into()], &v), "1.2.3");
    assert_eq!(tag_name(&["0.1.0".into(), "v0.2.0".into()], &v), "v1.2.3");
    assert_eq!(tag_version("v0.1.0"), Some(Version::new(0, 1, 0)));
    assert_eq!(tag_version("0.1.0"), Some(Version::new(0, 1, 0)));
    assert_eq!(tag_version("light"), None);
}

#[test]
fn a_repo_with_no_tags_gets_the_style_the_caller_names_and_one_with_tags_keeps_its_own() {
    let v = Version::new(0, 1, 0);
    assert_eq!(tag_name_or(&[], &v, ""), "0.1.0");
    assert_eq!(tag_name_or(&[], &v, "v"), "v0.1.0");
    assert_eq!(tag_name_or(&["v0.0.1".into()], &v, ""), "v0.1.0");
    assert_eq!(tag_name_or(&["0.0.1".into()], &v, "v"), "0.1.0");
    // tags that are no version say nothing of the style
    assert_eq!(tag_name_or(&["archive/old".into()], &v, ""), "0.1.0");
    assert_eq!(tag_name_or(&["archive/old".into()], &v, "v"), "v0.1.0");
}

// Mutation: reading only the live versions, a package whose every version
// is yanked reads as one the registry holds nothing of.
#[test]
fn a_registry_holds_a_package_by_a_live_or_a_yanked_version() {
    let mut p = Published::default();
    let key = (Registry::CratesIo, "x".to_string());
    assert!(!p.holds(Registry::CratesIo, "x"), "nothing asked");
    p.versions.insert(key.clone(), vec![]);
    assert!(!p.holds(Registry::CratesIo, "x"), "asked and empty");
    p.yanked.insert(key.clone(), vec![Version::new(0, 1, 0)]);
    assert!(p.holds(Registry::CratesIo, "x"), "yanked alone");
    p.yanked.clear();
    p.versions.insert(key, vec![Version::new(0, 1, 0)]);
    assert!(p.holds(Registry::CratesIo, "x"), "live alone");
    assert!(!p.holds(Registry::Npm, "x"), "another registry");
}
