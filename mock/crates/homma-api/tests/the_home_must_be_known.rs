//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! An unknown home stops homma rather than silently shortening the deny list.
//!
//! `HOME` is process-global, so changing it races every test that reads it in
//! the same process, and this crate has one that does. So the test changes it
//! in a process of its own, through the `OwnProcess` that
//! `homma_fixture::own_process` gives it there.
//!
//! What it pins: `Denied::from_env` returned an **empty list** when `HOME` was
//! absent or relative, which removed two of the three deny items outright, under
//! a doc comment asserting that was "not a licence". Both cases were reproduced
//! writing a workspace into a `.claude` at exit 0. The effect of a forbidden
//! write succeeding is a licence, whatever the comment above it says.

use homma_api::{Denied, NoHome};

/// Both cases in one test, each in turn on the one variable.
#[test]
fn a_home_that_cannot_be_determined_is_refused() {
    let Some(own) = homma_fixture::own_process() else {
        return;
    };
    // SAFETY, here and below: this test's own process, and the test has
    // started no thread.
    unsafe { own.remove_var("HOME") };
    assert_eq!(
        Denied::from_env().unwrap_err(),
        NoHome::Unset,
        "an absent HOME must stop homma, not shorten the list"
    );

    unsafe { own.set_var("HOME", "relative-home") };
    match Denied::from_env() {
        Err(NoHome::Relative(v)) => assert_eq!(v, "relative-home"),
        other => panic!("a relative HOME must be refused and named, got {other:?}"),
    }

    // And the message says what to do, because the operator seeing it has an
    // environment problem rather than a homma problem.
    let msg = NoHome::Unset.to_string();
    assert!(msg.contains("absolute"), "{msg}");
    assert!(
        msg.contains("permit exactly the writes they forbid"),
        "the message has to say what running without it would allow: {msg}"
    );

    unsafe { own.set_var("HOME", "/tmp") };
    assert!(
        Denied::from_env().is_ok(),
        "an absolute HOME is the ordinary case"
    );
}
