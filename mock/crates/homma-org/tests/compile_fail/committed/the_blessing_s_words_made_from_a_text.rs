//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use homma_org::surface_keys::Blessing;

fn main() {
    let _read = Blessing::read(&["[surface]\nblessing = \"Blessed.\"\n"]);
    let _from: Blessing = "Blessed.".into();
    let _default: Blessing = Default::default();
    let _parsed = toml::from_str::<Blessing>("blessing = \"Blessed.\"\n");
}
