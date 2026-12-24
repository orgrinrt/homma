//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma release versions`.

use kolli::{Optional, Switch, Text, Value, command, flag, operand};

use super::Repo;

flag! { alone pub All: Switch = "all", "Every repository under the workspace root" }

flag! {
    alone pub Manifest: Value<Text> = "manifest",
    "The manifest the version lives in, where the repo's own cannot say"
}

flag! {
    /// The same of a verb that reads the timeline.
    pub VerbManifest: Value<Text> = "manifest",
    "The manifest the version lives in, where the repo's own cannot say"
}

flag! { pub Apply: Switch = "apply", "Move them, journalling the undo line first" }

operand! { pub RetagRepo: Optional<Text> = "repo", "one repository; every repository when omitted" }

command! {
    pub Plan = "plan",
    "What is untagged, which steps are not one clean increment, and what the registry holds per \
     crate" {
        flags: [VerbManifest],
        operands: [Repo],
        sub: [],
    }
}

command! {
    pub Tag = "tag",
    "Tag each released version no tag stands for, at the commit that set it, locally; the push goes \
     through the forge route" {
        flags: [VerbManifest],
        operands: [Repo],
        sub: [],
    }
}

command! {
    pub Retag = "retag", "Tags no trunk reaches, and the trunk commit each belongs on" {
        flags: [Apply],
        operands: [RetagRepo],
        sub: [],
    }
}

command! {
    pub Versions = "versions",
    "A repo's version timeline, one line per change, read off the commits of its trunks; with a verb, \
     what it owes and the repairs" {
        flags: [All, Manifest],
        operands: [Repo],
        sub: [Plan, Tag, Retag],
    }
}
