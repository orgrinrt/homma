//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Each root is read as the launcher's own is: homma's variable for it, then the XDG one, then the
//! platform's directory under the home directory. Every case runs over the cache and the state root.

use std::ffi::OsStr;
use std::path::PathBuf;

use renki_dirs::{Cache, DirKind, State};

use super::root_from;

fn os(s: &str) -> Option<&OsStr> {
    Some(OsStr::new(s))
}

/// Run `case` over both kinds, with homma's own variable for each.
fn both(
    case: impl Fn(
        &dyn Fn(Option<&OsStr>, Option<&OsStr>, Option<&OsStr>) -> Result<PathBuf, String>,
        &str,
    ),
) {
    case(&root_from::<Cache>, "HOMMA_CACHE");
    case(&root_from::<State>, "HOMMA_STATE");
}

// Mutation: the own variable's value lost to the XDG one gives the XDG path.
#[test]
fn the_own_variable_names_the_whole_path_and_wins() {
    both(|from, _| {
        assert_eq!(
            from(os("/own"), os("/xdg"), os("/home/u")).unwrap(),
            PathBuf::from("/own")
        );
    });
}

#[test]
fn the_xdg_directory_takes_homma_under_it_when_the_own_variable_is_unset_or_empty() {
    both(|from, _| {
        for own in [None, os("")] {
            assert_eq!(
                from(own, os("/xdg"), os("/home/u")).unwrap(),
                PathBuf::from("/xdg/homma")
            );
        }
    });
}

// Mutation: the state root resolved as a cache root lands under `.cache`.
#[test]
fn the_platform_default_is_under_the_home_directory_named_homma_and_differs_by_kind() {
    both(|from, _| {
        let p = from(None, None, os("/home/u")).unwrap();
        assert!(p.starts_with("/home/u") && p.ends_with("homma"), "{p:?}");
    });
    let cache = root_from::<Cache>(None, None, os("/home/u")).unwrap();
    let state = root_from::<State>(None, None, os("/home/u")).unwrap();
    assert_ne!(cache, state);
    assert!(
        state.starts_with(format!("/home/u/{}", State::XDG_DEFAULT)),
        "{state:?}"
    );
}

#[test]
fn no_variable_and_no_home_is_refused_naming_what_was_missing() {
    both(|from, _| {
        let e = from(None, None, None).unwrap_err();
        assert!(e.contains("HOME"), "{e}");
    });
}

// Mutation: every kind's variable named as the cache's, so a state root read
// from `HOMMA_CACHE`, names the wrong variable for the state root.
#[test]
fn a_variable_that_is_not_text_is_refused_naming_it() {
    use std::os::unix::ffi::OsStrExt;
    let bad = OsStr::from_bytes(&[0xFF, 0xFE]);
    both(|from, var| {
        let e = from(Some(bad), None, os("/h")).unwrap_err();
        assert!(e.contains(var) && e.contains("not text"), "{e}");
    });
}
