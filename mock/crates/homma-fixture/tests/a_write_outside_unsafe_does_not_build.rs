//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A write of the environment through an `OwnProcess` builds only inside `unsafe`, where its
//! caller says that no other thread of the process reads or writes the environment meanwhile.

#[test]
fn a_write_of_the_environment_builds_only_inside_unsafe() {
    let t = trybuild::TestCases::new();
    t.pass("tests/refused/set_var_inside_unsafe.rs");
    t.compile_fail("tests/refused/set_var_outside_unsafe.rs");
}

#[test]
fn a_removal_from_the_environment_builds_only_inside_unsafe() {
    let t = trybuild::TestCases::new();
    t.pass("tests/refused/remove_var_inside_unsafe.rs");
    t.compile_fail("tests/refused/remove_var_outside_unsafe.rs");
}
