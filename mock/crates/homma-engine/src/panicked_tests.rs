//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A panic in a verb prints a location and a fixed sentence, never its payload.

use std::sync::{Arc, Mutex};

const SENTINEL: &str = "SENTINEL_panicked_payload";

#[test]
fn a_panic_prints_its_location_and_a_fixed_sentence_and_never_its_payload() {
    // The panic hook is the process's: it is replaced only in a process of
    // this test's own.
    if !homma_fixture::own_process(
        module_path!(),
        "a_panic_prints_its_location_and_a_fixed_sentence_and_never_its_payload",
    ) {
        return;
    }
    let said = Arc::new(Mutex::new(Vec::<u8>::new()));
    let sink = Arc::clone(&said);
    std::panic::set_hook(Box::new(move |info| {
        let mut out = sink.lock().unwrap();
        crate::panicked::report(info, &mut *out);
    }));
    let held = String::from(SENTINEL);
    let caught = std::panic::catch_unwind(|| panic!("a held value: {held}"));
    let _ = std::panic::take_hook();
    assert!(caught.is_err());
    let said = String::from_utf8(said.lock().unwrap().clone()).unwrap();
    assert!(!said.contains(SENTINEL), "the payload was printed: {said}");
    assert!(
        said.contains("panicked_tests.rs:"),
        "the location is printed: {said}"
    );
    assert!(
        said.contains(crate::panicked::SAID),
        "the sentence is printed: {said}"
    );
}
