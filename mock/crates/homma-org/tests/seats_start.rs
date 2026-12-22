//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A start's rows: the kinds `start_step`, `repository` and `removal`, what a class gives of them, the
//! check's refusals and the order of a seat's steps.

use std::fs;
use std::path::Path;

#[path = "seats/start_check.rs"]
mod start_check;
#[path = "seats/start_form.rs"]
mod start_form;
#[path = "seats/start_gifts.rs"]
mod start_gifts;
#[path = "seats/start_kinds.rs"]
mod start_kinds;
#[path = "seats/start_order.rs"]
mod start_order;
#[path = "seats/start_removals.rs"]
mod start_removals;

/// Write `text` at `rel` under `root`, making its directories.
fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}
