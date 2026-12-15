//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use homma_org::surface_keys::WriteRecord;

fn main() {
    let _read = WriteRecord::read("keys = [[\"model\"]]\n");
    let _from: WriteRecord = "keys = [[\"model\"]]\n".into();
    let _parsed = toml::from_str::<WriteRecord>("keys = [[\"model\"]]\n");
}
