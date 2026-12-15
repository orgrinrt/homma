//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use homma_api::Root;
use homma_org::surface_keys::UserRegistration;

fn from_a_layer_s_text(root: &Root) {
    let _read = UserRegistration::read(root, &["[[agent.hooks.SessionStart]]\nrun = \"a.sh\"\n"]);
}

fn main() {
    let _from: UserRegistration = "SessionStart a.sh".into();
    let _default: UserRegistration = Default::default();
    let _parsed = toml::from_str::<UserRegistration>("event = \"SessionStart\"\n");
    let _ = from_a_layer_s_text;
}
