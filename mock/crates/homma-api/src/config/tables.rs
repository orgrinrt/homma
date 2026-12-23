//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The tables one verb reads each: `[search]`, `[summary]`, `[ask]`, `[more]`, `[read]` and the ones
//! beside them.

use std::collections::BTreeMap;
use std::num::{NonZeroU32, NonZeroU64, NonZeroUsize};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::commit_texts::CommitTexts;
use super::first::FirstCommand;
use super::presets::Preset;
use crate::argv::Argv;
use crate::path::RelPath;

/// Where `homma search` finds the indexes it asks, the `[search]` table.
///
/// The content repository's corpora are the `corpus_config` files it tracks, each with its index at
/// the path its own file sets or `corpus_index` beside it. A member's index is `member_index` under
/// its own git directory, and is asked only where `members` says so. A preset is a named composition
/// of the index crate's filters, `presets` as the manifest declares them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SearchConfig {
    /// Whether the members' own indexes are asked beside the content repository's corpora.
    pub members:        bool,
    /// The file that makes a directory of the content repository a corpus.
    pub corpus_config:  RelPath,
    /// A corpus's index, relative to its config file's directory, where that file names none.
    pub corpus_index:   RelPath,
    /// A member's index, relative to the member's git directory.
    pub member_index:   RelPath,
    /// The command that builds a corpus's index, run in the corpus's directory; an index not
    /// built is named with it.
    pub corpus_build:   String,
    /// The command that builds a member's index, run in the member's clone; an index not built is
    /// named with it.
    pub member_build:   String,
    /// The manifest's presets, by name, each taken before a shipped one of the same name.
    pub presets:        BTreeMap<String, Preset>,
    /// The most hits a listing gives where no limit is asked.
    pub listing_limit:  NonZeroUsize,
    /// The presets whose top hits stand beside a question's, by name and in order.
    pub beside:         Vec<String>,
    /// How many hits each of them gives.
    pub beside_limit:   NonZeroUsize,
    /// How many bytes of a file a citation is looked for in.
    pub cite_max_bytes: NonZeroU64,
    /// The most seconds a run waits, all its indexes together, for other writers of them. None is
    /// waited for at 0.
    pub wait_secs:      u64,
}

/// The most hits a listing gives where `[search]` sets no `listing_limit`.
pub const LISTING_LIMIT: NonZeroUsize = NonZeroUsize::new(1000).unwrap();

/// How many hits stand beside a question's of each preset where `[search]` sets no `beside_limit`, and
/// beside a page's where `[fetch]` sets none.
pub const BESIDE_LIMIT: NonZeroUsize = NonZeroUsize::new(3).unwrap();

/// How many bytes of a file a citation is looked for in where `[search]` sets no `cite_max_bytes`.
pub const CITE_MAX_BYTES: NonZeroU64 = NonZeroU64::new(8 * 1024 * 1024).unwrap();

/// The most seconds a run waits for other writers of its indexes where `[search]` sets no `wait_secs`.
pub const WAIT_SECS: u64 = 10;

impl Default for SearchConfig {
    fn default() -> Self {
        let rel = |s: &str| RelPath::new(s).expect("a default path is relative and contained");
        Self {
            members:        false,
            corpus_config:  rel("muisti.toml"),
            corpus_index:   rel(".muisti/index.sqlite"),
            member_index:   rel("mockspace/search.sqlite"),
            corpus_build:   "muisti index".to_string(),
            member_build:   "cargo mock search --refresh".to_string(),
            presets:        BTreeMap::new(),
            listing_limit:  LISTING_LIMIT,
            beside:         Vec::new(),
            beside_limit:   BESIDE_LIMIT,
            cite_max_bytes: CITE_MAX_BYTES,
            wait_secs:      WAIT_SECS,
        }
    }
}

/// The summarising pass, the `[summary]` table: whether it runs, and what makes its call.
///
/// Off unless `enabled` is set, since every summary is a call of a model the workspace pays for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SummaryConfig {
    /// Whether the verbs that offer a summary make one.
    pub enabled:     bool,
    /// The command run in print mode for each call.
    pub command:     String,
    /// The model the command is asked to use.
    pub model:       String,
    /// The command asked before `command`, which takes the call where this one cannot serve.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first:       Option<FirstCommand>,
    /// The model `first` is asked for, `model` where unset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_model: Option<String>,
}

/// The variable `homma oneshot` finds its key in. The pass takes it off the run of `command` by this
/// name and reads nothing of it.
pub const ONESHOT_KEY_VAR: &str = "HOMMA_ONESHOT_KEY";

/// How long one call of the summarising pass may run.
pub const SUMMARY_LIMIT: Duration = Duration::from_secs(300);

/// The exit status by which a first command says it cannot serve: a service that is not available.
pub const CANNOT_SERVE: u8 = 69;

impl SummaryConfig {
    /// The command asked before `command` and the model it is asked for, where one is named.
    #[must_use]
    pub fn asked_first(&self) -> Option<(&FirstCommand, &str)> {
        let model = self.first_model.as_ref().unwrap_or(&self.model);
        self.first.as_ref().map(|first| (first, model.as_str()))
    }
}

impl Default for SummaryConfig {
    fn default() -> Self {
        Self {
            enabled:     false,
            command:     "claude".to_string(),
            model:       "haiku".to_string(),
            first:       None,
            first_model: None,
        }
    }
}

/// What `homma ask` keeps, the `[ask]` table: how long an entry lives after its
/// last read, and the size the cache is cut back under.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AskConfig {
    /// Hours after its last read an entry expires.
    pub cache_expire_hours: u64,
    /// Bytes the cache is cut back under, least recently read first.
    pub cache_max_bytes:    u64,
}

impl Default for AskConfig {
    fn default() -> Self {
        Self {
            cache_expire_hours: 14 * 24,
            cache_max_bytes:    64 * 1024 * 1024,
        }
    }
}

/// What bounds a call taken up by the next, the `[more]` table: where an answer is cut, and how long
/// and how much of what was cut is kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MoreConfig {
    /// Bytes of an answer printed where it is cut. An answer is cut only where its rest is at least
    /// as many, so one of up to twice this prints whole.
    pub cap_bytes:    NonZeroU64,
    /// Hours after it was kept a rest is taken away.
    pub expire_hours: u64,
    /// Bytes what is kept is cut back under, the longest unwritten first.
    pub max_bytes:    u64,
}

impl Default for MoreConfig {
    fn default() -> Self {
        Self {
            cap_bytes:    NonZeroU64::new(12_000).expect("twelve thousand is above zero"),
            expire_hours: 24,
            max_bytes:    16 * 1024 * 1024,
        }
    }
}

/// How `homma save` meets a branch that moves, the `[save]` table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SaveConfig {
    /// How often a push that lost to another writer is made, each time over what came in.
    pub tries: NonZeroU32,
}

impl Default for SaveConfig {
    fn default() -> Self {
        Self {
            tries: NonZeroU32::new(5).expect("five is above zero"),
        }
    }
}

/// What bounds `homma wait`, the `[wait]` table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WaitConfig {
    /// The most seconds a wait lasts where its line gives no limit.
    pub limit_seconds: u64,
    /// How long a wait sleeps between two looks, where nothing wakes it.
    pub poll_millis:   NonZeroU64,
}

impl Default for WaitConfig {
    fn default() -> Self {
        Self {
            limit_seconds: 110,
            poll_millis:   NonZeroU64::new(200).expect("two hundred is above zero"),
        }
    }
}

/// What the name of a file ends with, opening with a dot: `.md`, `.md.tmpl`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Ending(String);

impl Ending {
    /// Whether `name` ends with it.
    #[must_use]
    pub fn ends(&self, name: &str) -> bool {
        name.ends_with(&self.0)
    }
}

impl TryFrom<String> for Ending {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        if text.len() > 1 && text.starts_with('.') {
            Ok(Self(text))
        } else {
            Err(format!(
                "`{text}` is no ending of a file's name: one opens with a dot and has more after it"
            ))
        }
    }
}

impl From<Ending> for String {
    fn from(ending: Ending) -> Self {
        ending.0
    }
}

/// Where the pages of the web are kept and what fetches one, the `[fetch]` table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FetchConfig {
    /// The directories that hold the pages, each beside a record of its address.
    pub stores:       Vec<RelPath>,
    /// The program, and its arguments, that fetches and files a page none of them holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command:      Option<Argv>,
    /// The presets of the search asked who in the workspace cites the address, by name and in order.
    pub beside:       Vec<String>,
    /// How many hits each of them gives.
    pub beside_limit: NonZeroUsize,
}

impl Default for FetchConfig {
    fn default() -> Self {
        Self {
            stores:       Vec::new(),
            command:      None,
            beside:       Vec::new(),
            beside_limit: BESIDE_LIMIT,
        }
    }
}

/// What `homma read` gives first, the `[read]` table: up to what size a file is printed whole, which
/// files a model overviews, and whose overviews are kept with the content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ReadConfig {
    /// Bytes up to which a file is printed whole.
    pub whole_bytes: u64,
    /// The endings of the names of prose.
    pub prose:       Vec<Ending>,
    /// Whether what is made of a member's committed file is kept in the content repository, as what
    /// is made of its own is. Off unless set, since a member may have fewer readers.
    pub members:     bool,
}

impl Default for ReadConfig {
    fn default() -> Self {
        Self {
            whole_bytes: 24_000,
            prose:       [".md", ".md.tmpl", ".markdown", ".txt", ".rst", ".adoc"]
                .map(|ending| Ending(ending.to_string()))
                .to_vec(),
            members:     false,
        }
    }
}

/// What `homma replace` may not write, the `[replace]` table.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ReplaceConfig {
    /// The verb that writes a tool's own record, by the git pathspec of the files it is in, read
    /// from the top of the repository they are in; empty unless set.
    pub written_by: BTreeMap<String, String>,
}

/// A workspace's own words for `homma what`, the `[what]` table: groups of
/// words that mean the same in that workspace, joined to the compiled table.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WhatConfig {
    /// Each group a list of words; empty unless set.
    pub synonyms: Vec<Vec<String>>,
}

/// What a release may do on the workspace's behalf, the `[release]` table.
///
/// A new top-level table: a manifest takes it once no engine in use refuses it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ReleaseConfig {
    /// Whether a release attaches the files it builds to the forge release.
    /// Uploading is a write a workspace may not allow, so it is off unless declared.
    pub attach:         bool,
    /// The most bytes of a forge release's body, as UTF-8; a changelog block over it is cut at a
    /// line. A whole number above zero, so a bound of nothing does not read.
    pub body_max_bytes: NonZeroU64,
    /// What the check holds the messages of the commits a release carries to.
    pub commit_texts:   CommitTexts,
}

/// The default bound of a release body, in bytes: under the 125000 characters a GitHub release
/// body takes and under the 131072 bytes Linux takes for one environment string.
const BODY_MAX_BYTES: NonZeroU64 = NonZeroU64::new(120_000).unwrap();
impl Default for ReleaseConfig {
    fn default() -> Self {
        Self {
            attach:         false,
            body_max_bytes: BODY_MAX_BYTES,
            commit_texts:   CommitTexts::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Failing control: without `deny_unknown_fields` the misspelt key reads.
    #[test]
    fn the_ask_table_refuses_an_unknown_key_and_defaults_what_is_absent() {
        let a: AskConfig = toml::from_str("cache_expire_hours = 1\n").unwrap();
        assert_eq!(a.cache_expire_hours, 1);
        assert_eq!(a.cache_max_bytes, AskConfig::default().cache_max_bytes);
        assert!(toml::from_str::<AskConfig>("cache_expiry_hours = 1\n").is_err());
    }

    /// Failing control: without `deny_unknown_fields` the misspelt key reads.
    #[test]
    fn the_what_table_reads_groups_of_words_and_refuses_an_unknown_key() {
        let w: WhatConfig = toml::from_str("synonyms = [[\"a\", \"b\"], [\"c\"]]\n").unwrap();
        assert_eq!(w.synonyms, [vec!["a", "b"], vec!["c"]]);
        assert!(WhatConfig::default().synonyms.is_empty());
        assert!(toml::from_str::<WhatConfig>("synonym = [[\"a\"]]\n").is_err());
    }

    /// Failing control: a `u64` cap takes `0`, and a table that reads an unknown key takes `keep`.
    #[test]
    fn the_more_table_has_its_defaults_and_refuses_a_cap_of_nothing_and_an_unknown_key() {
        let m: MoreConfig = toml::from_str("expire_hours = 1\n").unwrap();
        assert_eq!(m.expire_hours, 1);
        assert_eq!(m.cap_bytes.get(), 12_000);
        assert_eq!(m.max_bytes, 16 * 1024 * 1024);
        assert!(toml::from_str::<MoreConfig>("cap_bytes = 0\n").is_err());
        assert!(toml::from_str::<MoreConfig>("keep = 1\n").is_err());
    }

    /// Failing control: a `u64` interval takes `0`, and a table that reads an unknown key takes
    /// `limit`.
    #[test]
    fn the_wait_table_has_its_defaults_and_refuses_an_interval_of_nothing_and_an_unknown_key() {
        let w: WaitConfig = toml::from_str("limit_seconds = 0\n").unwrap();
        assert_eq!((w.limit_seconds, w.poll_millis.get()), (0, 200));
        assert_eq!(WaitConfig::default().limit_seconds, 110);
        assert!(toml::from_str::<WaitConfig>("poll_millis = 0\n").is_err());
        assert!(toml::from_str::<WaitConfig>("limit = 1\n").is_err());
    }

    /// Failing control: a `u32` count takes `0`, and a table that reads an unknown key takes `try`.
    #[test]
    fn the_save_and_replace_tables_have_their_defaults_and_refuse_an_unknown_key() {
        assert_eq!(toml::from_str::<SaveConfig>("").unwrap().tries.get(), 5);
        assert!(toml::from_str::<SaveConfig>("tries = 0\n").is_err());
        assert!(toml::from_str::<SaveConfig>("try = 1\n").is_err());
        let none = toml::from_str::<ReplaceConfig>("").unwrap();
        assert!(none.written_by.is_empty());
        let r: ReplaceConfig =
            toml::from_str("[written_by]\n\"*.synced\" = \"keep sync\"\n").unwrap();
        assert_eq!(r.written_by["*.synced"], "keep sync");
        assert!(toml::from_str::<ReplaceConfig>("write_by = {}\n").is_err());
    }

    /// Failing control: an ending of any text reads `md`, which `format.cmd` ends with too, and a
    /// default of `true` keeps a member's overview with the content.
    #[test]
    fn the_read_table_has_its_defaults_and_refuses_an_ending_with_no_dot_and_an_unknown_key() {
        let r: ReadConfig = toml::from_str("prose = [\".md\"]\n").unwrap();
        assert_eq!((r.whole_bytes, r.members), (24_000, false));
        assert!(r.prose[0].ends("a.md") && !r.prose[0].ends("a.md.tmpl"));
        assert!(
            ReadConfig::default()
                .prose
                .iter()
                .any(|e| e.ends("a.md.tmpl"))
        );
        for refused in
            ["prose = [\"md\"]\n", "prose = [\"\"]\n", "prose = [\".\"]\n", "whole = 1\n"]
        {
            assert!(toml::from_str::<ReadConfig>(refused).is_err(), "{refused}");
        }
    }

    /// Failing control: a default of `true`, or a table that reads an unknown key, fails here.
    #[test]
    fn the_release_table_attaches_nothing_unless_declared_and_refuses_an_unknown_key() {
        assert!(!ReleaseConfig::default().attach);
        assert!(!toml::from_str::<ReleaseConfig>("").unwrap().attach);
        assert!(
            toml::from_str::<ReleaseConfig>("attach = true\n")
                .unwrap()
                .attach
        );
        assert!(toml::from_str::<ReleaseConfig>("attach = \"yes\"\n").is_err());
        assert!(toml::from_str::<ReleaseConfig>("attaches = true\n").is_err());
    }

    // Mutation that fails it: another default, 0 refused, or a time that is no whole number taken.
    #[test]
    fn a_search_waits_ten_seconds_unless_set_and_may_wait_for_nothing() {
        let read = |s: &str| toml::from_str::<SearchConfig>(s);
        assert_eq!(read("").unwrap().wait_secs, 10);
        assert_eq!(read("wait_secs = 0\n").unwrap().wait_secs, 0);
        for refused in ["wait_secs = -1\n", "wait_secs = \"10\"\n", "wait_secs = 1.5\n"] {
            assert!(read(refused).is_err(), "{refused}");
        }
    }

    // Mutation that fails it: another default, a limit of nothing taken, or a key not known passed over.
    #[test]
    fn the_fetch_table_names_nothing_and_gives_three_of_each_preset_unless_set() {
        let read = |s: &str| toml::from_str::<FetchConfig>(s);
        let bare = read("").unwrap();
        assert!(bare.stores.is_empty() && bare.command.is_none() && bare.beside.is_empty());
        assert_eq!(bare.beside_limit.get(), 3);
        let set = read("beside = [\"notes\"]\nbeside_limit = 5\n").unwrap();
        assert_eq!(
            (&set.beside[..], set.beside_limit.get()),
            (&["notes".to_string()][..], 5)
        );
        assert!(read("beside_limit = 0\n").is_err());
        assert!(read("besides = []\n").is_err());
    }

    /// Failing control: a `u64` field takes `0`, and a default over 125000 breaks the first line.
    #[test]
    fn the_release_table_bounds_a_body_at_120000_bytes_and_refuses_a_bound_of_nothing() {
        let read = |s: &str| toml::from_str::<ReleaseConfig>(s);
        let bound = |s: &str| read(s).unwrap().body_max_bytes.get();
        assert_eq!(ReleaseConfig::default().body_max_bytes.get(), 120_000);
        assert_eq!(bound(""), 120_000);
        assert_eq!(bound("body_max_bytes = 300\n"), 300);
        assert_eq!(bound("body_max_bytes = 1\n"), 1);
        for refused in ["0", "-1", "1.5", "\"big\""] {
            let table = format!("body_max_bytes = {refused}\n");
            assert!(read(&table).is_err(), "{refused}");
        }
        assert!(read("body_max_byte = 1\n").is_err());
        assert!(read("attach = true\nbody_max_bytes = 5\n").unwrap().attach);
    }
}
