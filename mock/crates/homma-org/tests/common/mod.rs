//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The rule corpus the rule tests share: three rules on disjoint subjects.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use homma_api::session::{Place, RoleName, Session};

/// A corpus of three rules on disjoint subjects, under `rules/` of the
/// directory returned.
///
/// The directory is unique per call, not per process. The tests in one binary
/// are threads sharing a process id, so keying on that gave every test the same
/// directory and each one's setup deleted the others' out from under them.
pub fn fixture() -> PathBuf {
    static NTH: AtomicUsize = AtomicUsize::new(0);
    let nth = NTH.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("homma-rules-{}-{nth}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let src = dir.join("rules");
    fs::create_dir_all(&src).unwrap();

    write(
        &src,
        "writing-style",
        &["writing", "prose", "readme"],
        "before writing prose a human reads",
    );
    write(
        &src,
        "branch-flow",
        &["git", "branch", "pull-request"],
        "before opening a pull request",
    );
    write(
        &src,
        "test-gate",
        &["tests", "suite"],
        "before trusting a green suite",
    );
    dir
}

/// One rule file: meta, card, marker, elaboration.
pub fn write(dir: &Path, name: &str, topics: &[&str], fires: &str) {
    let topics = topics.join(", ");
    fs::write(
        dir.join(format!("{name}.md.tmpl")),
        format!(
            "---\ntopics: [{topics}]\nfires: \"{fires}\"\nkind: reflex\n---\n\n\
             # {name}\n\nThe absolute, stated once.\n\nFires {{{{ fires }}}}.\n\n\
             <!-- elaboration -->\n\nThe whole reasoning for {name}.\n"
        ),
    )
    .unwrap();
}

/// The names of the files in `dst`, sorted.
pub fn cards(dst: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dst)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// A session of the role `role`, or of none, at `place`.
pub fn session(role: Option<&str>, place: Place) -> Session {
    Session {
        role: role.map(|r| RoleName::new(r).unwrap()),
        place,
    }
}
