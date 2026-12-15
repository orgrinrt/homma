//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The binding record of a seat whose classes give steps, repositories and prompt fields reads
//! back, for every verb that answers from it.

mod support;

use support::seats::{seat, text};
use support::start::said;
use support::steps::{marks, with_own};

#[test]
fn a_seat_whose_classes_give_steps_binds_and_the_record_reads_back() {
    let d = with_own(&[marks("a", "after = [\"b\"]"), marks("b", "when = [\"startup\"]")]);
    let bound = seat(d.path(), None, &["bind"]);
    assert_eq!(bound.status.code(), Some(0), "{}", said(&bound));
    let may = seat(d.path(), None, &["may-dispatch", "anything"]);
    let printed = text(&may);
    assert!(
        !printed.contains("does not read"),
        "the record reads back: {printed}"
    );
    assert!(
        printed.contains("builder_seat"),
        "the verb answered for the seat: {printed}"
    );
}
