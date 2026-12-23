//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The pages a workspace holds, by the records beside them: each record read as the file it is,
//! whichever program wrote it.

use std::path::Path;

use homma_api::path::RelPath;
use serde::{Deserialize, Serialize};

/// The extension of a record.
const RECORD: &str = "toml";

/// What of a record is read. Any other key of it is some other reader's.
#[derive(Deserialize)]
struct Record {
    url:          String,
    file:         String,
    fetched_at:   i64,
    title:        Option<String>,
    content_type: Option<String>,
}

/// One page held for an address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Page {
    /// Its file, under the workspace root.
    pub path:         String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title:        Option<String>,
    /// The day it was fetched, where its record says a time there is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fetched:      Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    /// Whether the file is checked out here.
    pub here:         bool,
    /// When it was fetched, in seconds since 1970-01-01.
    #[serde(skip)]
    pub at:           i64,
}

/// The pages held for an address, and what could not be read of the records.
#[derive(Debug, Default)]
pub struct Held {
    /// The last fetched first.
    pub pages:  Vec<Page>,
    pub unread: Vec<String>,
}

/// `url` as the address of a page: less its fragment, which names a place in one.
fn page_of(url: &str) -> &str {
    url.split_once('#').map_or(url, |(page, _)| page)
}

/// The pages for `url` that the stores `stores` under `root` hold.
pub fn of(root: &Path, stores: &[RelPath], url: &str) -> Held {
    let mut held = Held::default();
    for store in stores {
        let dir = root.join(store.as_path());
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(why) => {
                held.unread
                    .push(format!("{}: {why}", store.as_path().display()));
                continue;
            },
        };
        for entry in entries.filter_map(Result::ok) {
            let name = Path::new(&entry.file_name()).to_path_buf();
            if name.extension().is_none_or(|e| e != RECORD) {
                continue;
            }
            let shown = store.as_path().join(&name);
            match record(&entry.path()) {
                Ok(Some(record)) if page_of(&record.url) == page_of(url) => {
                    held.pages.push(Page {
                        path:         store.as_path().join(&record.file).display().to_string(),
                        here:         dir.join(&record.file).is_file(),
                        fetched:      jiff::Timestamp::from_second(record.fetched_at)
                            .ok()
                            .map(|at| at.to_zoned(jiff::tz::TimeZone::UTC).date().to_string()),
                        at:           record.fetched_at,
                        title:        record.title,
                        content_type: record.content_type,
                    });
                },
                Ok(_) => {},
                Err(why) => held.unread.push(format!("{}: {why}", shown.display())),
            }
        }
    }
    held.pages
        .sort_by(|a, b| b.at.cmp(&a.at).then_with(|| a.path.cmp(&b.path)));
    held.unread.sort();
    held
}

/// The record at `path`, none where the file is of something else: a record has a `url` and a `file`.
fn record(path: &Path) -> Result<Option<Record>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let table: toml::Table = text.parse().map_err(|e: toml::de::Error| one_line(&e))?;
    if !(table.contains_key("url") && table.contains_key("file")) {
        return Ok(None);
    }
    table.try_into().map(Some).map_err(|e| one_line(&e))
}

/// What a reader of TOML says, on one line.
fn one_line(why: &toml::de::Error) -> String {
    why.message()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
