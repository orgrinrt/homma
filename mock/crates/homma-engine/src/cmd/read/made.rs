//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a small model makes of a long prose file: its abstract and its summary, each asked for once
//! and kept by the file's bytes.

use homma_api::SummaryConfig;

use super::store::{Kept, Stores};
use crate::cmd::ask::cache::Asker;
use crate::cmd::summary::{self, Budget, OneShot, call, parts, version_of};

/// The bytes an abstract may have.
pub const ABSTRACT_BYTES: usize = 4000;

/// What every abstract is held to, whichever text it is made of.
const FORM: &str = "\
Write first one sentence saying what the file is. Then at most twelve lines, each starting with `- ` \
and the place it is about, written `line <n>` or `line <a>-<b>` and never any other way, then a colon \
and what is there, in one sentence: what a reader needs to know which part to open. Then a last line, \
one of these two and nothing after it:
Holds: whole
Holds: part
`whole` where the lines above say everything a reader of the file would need to know is in it, `part` \
where they leave something out. Quote names, keys, numbers and commands exactly as the text spells \
them. Never add what the text does not say. The whole answer is under three thousand characters.
";

/// The rules of the call that makes an abstract of a file.
const OF_THE_FILE: &str = "\
You write a short abstract of one file for a reader who decides from it whether to open the file and \
where. You have no tools and no other context: only these rules and the file, which arrives as the \
user message, every line starting with its line number and a tab. The number is the place.

";

/// The rules of the call that makes an abstract of the summary of a file too long for one call.
const OF_A_SUMMARY: &str = "\
You write a short abstract of one file for a reader who decides from it whether to open the file and \
where. You have no tools and no other context: only these rules and a summary of the file, which \
arrives as the user message, every line starting with `- ` and the place in the file it is about. \
Copy each place exactly as the summary's line gives it, and never count the summary's own lines.

";

/// The brief of the summary.
const BRIEF: &str = "\
the longer summary of a whole file, for a reader who has seen its abstract and has not opened it: \
everything the file says that somebody working from it would need. The place of every line is `line \
<n>` or `line <a>-<b>`, the number of the text's own line, never a path or a key the text names";

/// The version of everything that shapes what is made.
fn rules_version() -> String {
    version_of(&[FORM, OF_THE_FILE, OF_A_SUMMARY, BRIEF, &summary::rules_version()])
}

/// The key of what is made of `text` under `rules` by what `settings` names.
pub fn key_of(text: &str, rules: &str, settings: &SummaryConfig) -> String {
    let digest = blake3::hash(text.as_bytes()).to_hex();
    let mut parts = vec![digest.as_str(), rules];
    parts.extend(Asker::from(settings).names());
    version_of(&parts)
}

/// What was made of a file, and whether it was kept from before.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Made {
    pub text: String,
    pub kept: bool,
}

/// The abstract without its last line, and whether that line says it holds the whole file.
///
/// Of a text [`held_to_form`] took: any other is given whole, as one that holds a part.
pub fn parted(text: &str) -> (&str, bool) {
    match text.rsplit_once('\n') {
        Some((shown, "Holds: whole")) => (shown.trim_end(), true),
        Some((shown, "Holds: part")) => (shown.trim_end(), false),
        _ => (text, false),
    }
}

/// `answer` as an abstract, trimmed.
///
/// # Errors
/// It is empty, has no line of a place, does not end with the line saying what it holds, or is over
/// [`ABSTRACT_BYTES`].
pub fn held_to_form(answer: &str) -> Result<String, String> {
    let answer = summary::checked(answer)?;
    if !matches!(
        answer.rsplit_once('\n'),
        Some((_, "Holds: whole" | "Holds: part"))
    ) {
        return Err("the answer had no last line `Holds: whole` or `Holds: part`".to_string());
    }
    if answer.len() > ABSTRACT_BYTES {
        return Err(format!(
            "the answer had {} bytes, over the {ABSTRACT_BYTES} an abstract may have",
            answer.len()
        ));
    }
    Ok(answer)
}

/// The lines of `summary` that are about a place, which the headings of its parts and its closing words
/// are not.
///
/// # Errors
/// There are none, or they do not fit the call that makes an abstract of them.
pub fn places_of(summary: &str) -> Result<String, String> {
    let places: String = summary
        .lines()
        .map(str::trim_start)
        .filter(|line| line.starts_with("- "))
        .flat_map(|line| [line, "\n"])
        .collect();
    if places.is_empty() {
        return Err("its summary has no line of a place".to_string());
    }
    if places.len() > Budget::DEFAULT.part_bytes(OF_A_SUMMARY.len() + FORM.len()) {
        return Err("its summary does not fit one call either".to_string());
    }
    Ok(places)
}

/// What makes the two, and where they are kept.
pub struct Maker<M = call::Asked> {
    /// None where the pass is off.
    model:        Option<M>,
    settings:     SummaryConfig,
    stores:       Option<Stores>,
    /// What could not be kept, a line each.
    pub not_kept: Vec<String>,
}

impl Maker {
    pub fn of(settings: SummaryConfig, stores: Option<Stores>) -> Self {
        let model = settings.enabled.then(|| call::Asked::from(&settings));
        Self::with(model, settings, stores)
    }
}

impl<M: OneShot> Maker<M> {
    pub const fn with(model: Option<M>, settings: SummaryConfig, stores: Option<Stores>) -> Self {
        Self {
            model,
            settings,
            stores,
            not_kept: Vec::new(),
        }
    }

    /// The abstract of `text`, kept or made now.
    ///
    /// # Errors
    /// Why there is none, in a line.
    pub fn abstract_of(&mut self, text: &str) -> Result<Made, String> {
        self.kept_or("abstract", text, |maker| {
            let room = Budget::DEFAULT.part_bytes(OF_THE_FILE.len() + FORM.len());
            let mut parts = parts::cut(text, room);
            if parts.len() == 1 {
                let numbered = parts.remove(0).body;
                return maker.asked(&format!("{OF_THE_FILE}{FORM}"), &numbered);
            }
            let places = places_of(&maker.summary_of(text)?.text)?;
            maker.asked(&format!("{OF_A_SUMMARY}{FORM}"), &places)
        })
    }

    /// The longer summary of `text`, kept or made now.
    ///
    /// # Errors
    /// Why there is none, in a line.
    pub fn summary_of(&mut self, text: &str) -> Result<Made, String> {
        self.kept_or("summary", text, |maker| {
            summary::made(maker.model()?, &Budget::DEFAULT, BRIEF, text)
        })
    }

    fn model(&self) -> Result<&M, String> {
        self.model.as_ref().ok_or_else(|| {
            "the summarising pass is off; `enabled = true` under `[summary]` in homma.toml turns it on"
                .to_string()
        })
    }

    fn asked(&self, system: &str, content: &str) -> Result<String, String> {
        held_to_form(&self.model()?.ask(system, content)?)
    }

    /// What is kept as `kind` of `text`, or else what `make` gives, kept.
    fn kept_or(
        &mut self,
        kind: &'static str,
        text: &str,
        make: impl FnOnce(&mut Self) -> Result<String, String>,
    ) -> Result<Made, String> {
        let entry = Kept {
            kind,
            key: key_of(text, &rules_version(), &self.settings),
        };
        if let Some(found) = self
            .stores
            .as_mut()
            .and_then(|stores| stores.get(&entry, text))
        {
            self.not_kept
                .extend(found.not_kept.map(|why| not_kept(kind, &why)));
            return Ok(Made {
                text: found.text,
                kept: true,
            });
        }
        let made = make(self)?;
        if let Some(Err(why)) = self.stores.as_mut().map(|s| s.keep(&entry, text, &made)) {
            self.not_kept.push(not_kept(kind, &why));
        }
        Ok(Made {
            text: made,
            kept: false,
        })
    }
}

fn not_kept(kind: &str, why: &str) -> String {
    format!("the {kind} is not kept: {why}")
}
