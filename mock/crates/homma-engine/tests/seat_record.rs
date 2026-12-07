//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A binding record that does not read is refused by its path and the line
//! and column of the first fault, and none of its text is printed.

mod support;

use support::seats::{put, record_path, seat, text};
use support::surface::{over, present};

/// A word the record's text holds and no refusal may print.
const SENTINEL: &str = "sentinel-held-in-the-record";

#[test]
fn a_record_that_does_not_read_is_refused_by_place_and_prints_none_of_its_text() {
    let d = present();
    let path = record_path(d.path());
    let rel = path.strip_prefix(d.path()).unwrap().to_str().unwrap();
    for broken in [
        format!("role = \"builder\"\nseat = \"{SENTINEL}\"\nnot a line of toml {SENTINEL}\n"),
        format!("role = \"builder\"\nseat = \"x\"\n{SENTINEL} = \"{SENTINEL}\"\n"),
    ] {
        put(d.path(), rel, &broken);
        for out in [seat(d.path(), None, &["may-dispatch", "building"]), over(d.path(), &["write"])]
        {
            let said = text(&out);
            assert!(!out.status.success(), "{said}");
            assert!(!said.contains(SENTINEL), "{said}");
            assert!(said.contains("seat.toml:3:"), "{said}");
        }
    }
}
