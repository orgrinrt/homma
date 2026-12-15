//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `[start]` is a table the manifest reads, so the engine never reports it as an entry it does not know.

use homma_core::Config;

const MANIFEST: &str = r#"
[workspace]
name = "glade-root"

[start]
source_field = "source"
sources = ["startup"]
binds = ["startup"]
"#;

#[test]
fn a_start_table_is_no_unread_entry_of_the_manifest() {
    let cfg = Config::parse(MANIFEST).unwrap();
    assert!(cfg.unread.is_empty(), "{:?}", cfg.unread);
}

#[test]
fn a_table_the_engine_does_not_read_is_still_unread() {
    // The control: the same manifest with a table nobody reads names it, so the test above can fail.
    let cfg = Config::parse(&MANIFEST.replace("[start]", "[later_table]")).unwrap();
    assert_eq!(cfg.unread, ["later_table"]);
}
