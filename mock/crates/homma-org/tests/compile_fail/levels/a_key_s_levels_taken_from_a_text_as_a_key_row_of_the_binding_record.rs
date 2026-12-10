//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use homma_org::seats::RecordedRows;
use homma_org::surface_keys::KeyRowForm;

const TEXT: &str = "id = \"SENTINEL\"\nfile = \"SENTINEL\"\nline = 1\n\n[fields]\nkey = [\"SENTINEL\"]\nform = \"setting\"\n";

fn main() {
    let form = toml::from_str::<KeyRowForm>(TEXT);
    let _ = form.map(|f| RecordedRows::read(&[f], &[]));
}
