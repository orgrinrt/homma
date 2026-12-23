//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the small model of `[summary]` makes of a change, kept by the patch it was made of.

use std::path::Path;
use std::time::{Duration, SystemTime};

use homma_api::{AskConfig, SummaryConfig};

use crate::cmd::ask::cache::{Asker, Cache, answer_key};
use crate::cmd::summary::{self, rules_version};
use crate::cmd::util::homma_dir;

/// What the pass is asked to make of a patch.
const BRIEF: &str = "\
what this change does, for a reader who decides from it which hunks to open: what each part of it \
changes and why where the text says so, the parts that change what the code does before the ones that \
only follow from them. The text is a patch. The place of every line is the hunk it is about, written \
`<path>:<line>`, the path of the file and the number after the `+` in the hunk's `@@` line, and never \
a line number of the patch itself";

/// An abstract, and whether it was kept from before.
pub struct Gist {
    pub text: String,
    pub kept: bool,
}

/// The abstract of the patch `text` known by `digest`, in the store of the work tree at `top`, or why
/// there is none.
///
/// What could not be kept is said on standard error and does not fail the call.
pub fn of(
    top: &Path,
    settings: &SummaryConfig,
    bounds: &AskConfig,
    digest: &str,
    text: &str,
) -> Result<Gist, String> {
    if !settings.enabled {
        return Err(
            "there is no abstract: `enabled = true` under `[summary]` in homma.toml turns the \
             summarising pass on"
                .to_string(),
        );
    }
    let key = answer_key(BRIEF, &rules_version(), Asker::from(settings), &[digest]);
    let cache = homma_dir(top, "diff").map(Cache::at);
    if let Ok(cache) = &cache {
        cache.sweep(
            SystemTime::now(),
            Duration::from_secs(bounds.cache_expire_hours.saturating_mul(3600)),
            bounds.cache_max_bytes,
        );
        if let Some(text) = cache.answer(&key) {
            return Ok(Gist {
                text,
                kept: true,
            });
        }
    }
    let made = summary::pass(settings, BRIEF, text);
    let text = made.summary.ok_or_else(|| {
        let why = made.note.unwrap_or_default();
        // the pass speaks for a caller that prints its text whole in a summary's place
        let why = why.strip_suffix("; the output is whole").unwrap_or(&why);
        format!("there is no abstract: {why}")
    })?;
    if let Err(why) = cache.and_then(|cache| cache.keep_answer(&key, &text)) {
        eprintln!("homma: the abstract is not kept: {why}");
    }
    Ok(Gist {
        text,
        kept: false,
    })
}
