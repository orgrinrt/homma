//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use homma_org::surface_keys::VendorList;

fn main() {
    let _read = VendorList::read("permissions.allow\n");
    let _from: VendorList = "permissions.allow\n".into();
    let _default: VendorList = Default::default();
    let _parsed = toml::from_str::<VendorList>("keys = [\"permissions.allow\"]\n");
}
