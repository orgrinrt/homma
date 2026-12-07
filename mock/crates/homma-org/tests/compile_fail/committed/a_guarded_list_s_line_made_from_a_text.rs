//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use homma_org::surface_keys::{Guarded, ListLine};

fn main() {
    let _read = ListLine::read(
        "{\"permissions\": {\"allow\": [\"Bash\"]}}",
        Guarded::shipped(),
    );
    let _from: ListLine = "Bash".into();
    let _default: ListLine = Default::default();
    let _parsed = serde_json::from_str::<ListLine>("\"Bash\"");
}
