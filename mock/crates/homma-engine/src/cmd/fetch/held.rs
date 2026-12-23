//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The pages a workspace holds, by the records beside them: each record read as the file it is,
//! whichever program wrote it, and out of git's index where it is not checked out. What cannot be read
//! and may be of the address is told apart, since a page is not to be fetched for want of a reading.

use std::collections::BTreeSet;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

use homma_api::path::RelPath;
use homma_core::release::git::{self, GitError, work_tree};
use homma_core::release::tree;
use serde::Serialize;

/// The extension of a record.
const RECORD: &str = "toml";

/// The endings the paths of two addresses of one page may differ in.
const ENDINGS: [&str; 3] = ["/", ".md", ".html"];

/// One page held for an address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Page {
    /// Its address, as its record gives it.
    pub url:          String,
    /// Its file under the workspace root, as it is named there.
    pub path:         String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title:        Option<String>,
    /// The day it was fetched, where its record says a time there is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fetched:      Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    /// Whether the file is checked out here. One that is not is in git's index.
    pub here:         bool,
    /// When it was fetched, in seconds since 1970-01-01.
    #[serde(skip)]
    pub at:           i64,
}

/// What the stores hold for an address.
#[derive(Debug, Default)]
pub struct Held {
    /// The pages of the address, the last fetched first.
    pub pages:   Vec<Page>,
    /// The pages of an address that is likely the same page's.
    pub near:    Vec<Page>,
    /// What could not be read and may be of the address, so whether it is held is not known.
    pub unknown: Vec<String>,
    /// What could not be read and is of no matter to the address.
    pub unread:  Vec<String>,
}

/// `url` as the address of a page: less its fragment, which names a place in one.
pub fn page_of(url: &str) -> &str {
    url.split_once('#').map_or(url, |(page, _)| page)
}

/// An address less what two of one page often differ in, equal for two that are near.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Near<'u> {
    /// The host and the path, less the ending of the path.
    place: &'u str,
    query: Option<&'u str>,
}

impl<'u> Near<'u> {
    fn of(url: &'u str) -> Self {
        let page = bare(url);
        let (place, query) = page
            .split_once('?')
            .map_or((page, None), |(place, query)| (place, Some(query)));
        // The host has no ending, though its last part may be spelled as one.
        let (host, path) = place.split_at(place.find('/').unwrap_or(place.len()));
        let stem = ENDINGS
            .iter()
            .find_map(|ending| path.strip_suffix(ending))
            .unwrap_or(path);
        Self {
            place: &place[.. host.len() + stem.len()],
            query,
        }
    }
}

/// `url` less its fragment, its scheme and `www.`.
fn bare(url: &str) -> &str {
    let page = page_of(url);
    let page = page
        .split_once("://")
        .filter(|(scheme, _)| !scheme.contains(['/', '?']))
        .map_or(page, |(_, rest)| rest);
    page.strip_prefix("www.").unwrap_or(page)
}

/// The words `url` is cited by, in their order, as many near ones are too: without the ending of its path
/// where that is its end, and with it where a query follows, since the words are one phrase.
#[cfg(feature = "search")]
pub fn phrase(url: &str) -> &str {
    let near = Near::of(url);
    if near.query.is_some() { bare(url) } else { near.place }
}

/// What the stores `stores` under `root` hold for `url`.
pub fn of(root: &Path, stores: &[RelPath], url: &str) -> Held {
    let mut held = Held::default();
    for store in stores {
        // Written as git writes it, so the paths of the two are compared as they are.
        let store = PathBuf::from(tree::normal(&store.as_path().to_string_lossy()));
        let store = store.as_path();
        let on_disk = match names(&root.join(store)) {
            Ok(names) => names,
            Err(why) => {
                held.unknown.push(format!("{}: {why}", shown(store)));
                continue;
            },
        };
        let tracked = tracked(root, store).unwrap_or_else(|why| {
            held.unknown.push(format!("{}: {why}", shown(store)));
            BTreeSet::new()
        });
        for name in &on_disk {
            let path = store.join(name);
            match std::fs::read_to_string(root.join(&path)) {
                Ok(text) => take(&mut held, root, store, &path, &text, url, &tracked),
                Err(why) => held.unknown.push(format!("{}: {why}", path.display())),
            }
        }
        // The records git holds and this checkout does not, by the ones that hold the address.
        let away: BTreeSet<&PathBuf> = tracked
            .iter()
            .filter(|p| {
                is_record(p)
                    && p.file_name()
                        .is_some_and(|n| !on_disk.contains(Path::new(n)))
            })
            .collect();
        if away.is_empty() {
            continue;
        }
        match holding(root, store, Near::of(url)) {
            Ok(paths) => {
                for path in paths.iter().filter(|p| away.contains(p)) {
                    match indexed(root, path) {
                        Ok(text) => take(&mut held, root, store, path, &text, url, &tracked),
                        Err(why) => held.unknown.push(format!("{}: {why}", path.display())),
                    }
                }
            },
            Err(why) => held.unknown.push(format!("{}: {why}", shown(store))),
        }
    }
    for pages in [&mut held.pages, &mut held.near] {
        pages.sort_by(|a, b| b.at.cmp(&a.at).then_with(|| a.path.cmp(&b.path)));
    }
    held.unknown.sort();
    held.unread.sort();
    held
}

/// The names of the records in the directory `dir`, none where it is not there. A link to nothing is there.
fn names(dir: &Path) -> Result<BTreeSet<PathBuf>, std::io::Error> {
    let entries = match std::fs::read_dir(dir) {
        Err(why) if why.kind() == ErrorKind::NotFound && dir.symlink_metadata().is_err() => {
            return Ok(BTreeSet::new());
        },
        entries => entries?,
    };
    let mut names = BTreeSet::new();
    for entry in entries {
        let name = PathBuf::from(entry?.file_name());
        if is_record(&name) {
            names.insert(name);
        }
    }
    Ok(names)
}

fn is_record(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == RECORD)
}

/// Put what the record `text` at `path` says of `url` into `held`.
fn take(
    held: &mut Held,
    root: &Path,
    store: &Path,
    path: &Path,
    text: &str,
    url: &str,
    tracked: &BTreeSet<PathBuf>,
) {
    let page = match page(root, store, text, tracked) {
        Ok(Some(page)) => page,
        Ok(None) => return,
        Err(why) => {
            let line = format!("{}: {why}", path.display());
            // Its keys do not read, and its text still says whether it is of the address.
            if text.contains(page_of(url)) || names_near(text, url) {
                held.unknown.push(line);
            } else {
                held.unread.push(line);
            }
            return;
        },
    };
    if page_of(&page.url) == page_of(url) {
        held.pages.push(page);
    } else if Near::of(&page.url) == Near::of(url) {
        held.near.push(page);
    }
}

/// Whether a word of `text`, as blanks and quotes part it, is an address near `url`.
fn names_near(text: &str, url: &str) -> bool {
    text.split(|c: char| c.is_whitespace() || matches!(c, '"' | '\''))
        .any(|word| Near::of(word) == Near::of(url))
}

/// The page the record `text` of the store `store` is of. None where it is no record, which has a `url`
/// and a `file`, or where its file is neither here nor git's, so that nothing is held.
fn page(
    root: &Path,
    store: &Path,
    text: &str,
    tracked: &BTreeSet<PathBuf>,
) -> Result<Option<Page>, String> {
    let table: toml::Table = text
        .parse()
        .map_err(|e: toml::de::Error| one_line(e.message()))?;
    let (Some(url), Some(file)) = (table.get("url"), table.get("file")) else {
        return Ok(None);
    };
    let (Some(url), Some(file)) = (url.as_str(), file.as_str()) else {
        return Err("its `url` or its `file` is no text".to_string());
    };
    if !matches!(Path::new(file).components().collect::<Vec<_>>()[..], [
        Component::Normal(_)
    ]) {
        return Err(format!(
            "its `file` is no file beside it: `{}`",
            one_line(file)
        ));
    }
    let path = store.join(file);
    let here = root.join(&path).is_file();
    if !here && !tracked.contains(&path) {
        return Ok(None);
    }
    let said = |key: &str| table.get(key).and_then(toml::Value::as_str).map(one_line);
    let at = table.get("fetched_at").and_then(toml::Value::as_integer);
    Ok(Some(Page {
        url: url.to_string(),
        path: path.display().to_string(),
        title: said("title"),
        fetched: at
            .and_then(|at| jiff::Timestamp::from_second(at).ok())
            .map(|at| at.to_zoned(jiff::tz::TimeZone::UTC).date().to_string()),
        content_type: said("content_type"),
        here,
        at: at.unwrap_or_default(),
    }))
}

/// `text` on one line with no character that moves a terminal, since a title is a web page's to write.
pub fn one_line(text: &str) -> String {
    text.split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The files git tracks in the directory `store` itself, none where `root` is in no repository.
///
/// # Errors
/// git failed for a cause of its own, so what it tracks is not known.
fn tracked(root: &Path, store: &Path) -> Result<BTreeSet<PathBuf>, String> {
    let failed = |why: GitError| one_line(&why.to_string());
    if work_tree::locate(root).map_err(failed)?.is_none() {
        return Ok(BTreeSet::new());
    }
    let listed = git::tracked(root, &[&spelled(store)]).map_err(failed)?;
    Ok(listed
        .into_iter()
        .map(PathBuf::from)
        .filter(|path| path.parent() == Some(store))
        .collect())
}

/// The records under `store` in git's index with a line that holds an address near `near`.
fn holding(root: &Path, store: &Path, near: Near<'_>) -> Result<BTreeSet<PathBuf>, String> {
    let store = spelled(store);
    let mut line = vec!["grep", "--cached", "-l", "-z", "-F", "-e", near.place];
    if let Some(query) = near.query.filter(|query| !query.is_empty()) {
        line.extend(["--and", "-e", query]);
    }
    line.extend(["--", &store]);
    run(root, &line, true).map(|found| paths(&found))
}

/// The text of `path` as git's index holds it.
fn indexed(root: &Path, path: &Path) -> Result<String, String> {
    run(root, &["show", &format!(":./{}", path.display())], false)
}

/// `store` as git reads a path, no character of it a pattern's.
fn spelled(store: &Path) -> String {
    format!(":(literal){}", shown(store))
}

/// `store` as it is named, the root itself among them.
fn shown(store: &Path) -> String {
    if store.as_os_str().is_empty() {
        ".".to_string()
    } else {
        store.display().to_string()
    }
}

fn paths(listed: &str) -> BTreeSet<PathBuf> {
    listed
        .split('\0')
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .collect()
}

/// What git prints for `args` in `root`; with `finds`, an end that says nothing was found is no failure.
fn run(root: &Path, args: &[&str], finds: bool) -> Result<String, String> {
    let out = git::named(root, args, &[], None).map_err(|e| format!("{e:#}"))?;
    if out.ok() || (finds && out.stderr.trim().is_empty()) {
        return Ok(out.stdout);
    }
    Err(one_line(&out.stderr))
}
