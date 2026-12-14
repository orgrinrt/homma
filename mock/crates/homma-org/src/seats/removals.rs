//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The removals a seat's classes give, and the refusals the check makes of them before any start.
//!
//! A removal is refused for what is known without running anything, each path read as written and
//! compared by its levels: its shape, the directories `[start] removal_roots` names it must lie
//! under, the home, a root and the places the check protects, and what a keep of the same seat names.
//! Every fact the comparison reads is handed in through the content, so the check reads no variable
//! and no path of the machine; the home of the process checking is the one handed.

use std::path::{Path, PathBuf};

use super::check::Refusal;
use super::compose::{Items, compose_union};
use super::families::Removals;
use super::rows::{ClassRow, RemovalRow, Rows};

/// What the check of a removal reads beside the rows: the directories a removal may reach, the home
/// of the process checking, the places it protects, and the content repository's root.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Facts {
    /// The directories `[start] removal_roots` lists, none where the key is unset.
    pub(crate) roots:       Option<Vec<String>>,
    /// The home of the process checking, none where it has none.
    pub(crate) home:        Option<PathBuf>,
    /// The host's configuration directory.
    pub(crate) config_dir:  Option<PathBuf>,
    /// The files of the places the surface writes.
    pub(crate) place_files: Vec<PathBuf>,
    /// The content repository's root.
    pub(crate) root:        PathBuf,
}

/// Why a path as written cannot be read.
enum Unread {
    /// It begins neither `~/` nor `/`.
    Form,
    /// It holds a `*`, a `?` or a `[`.
    Wildcard,
    /// It has a `..` among its levels.
    DotDot,
    /// It begins `~/` and no home is known.
    NoHome,
}

impl Unread {
    /// What the path does, as the end of a line.
    const fn said(&self) -> &'static str {
        match self {
            Self::Form => "begins neither `~/` nor `/`, and a path is home-relative or absolute",
            Self::Wildcard => "holds a wildcard, and a path is read as written",
            Self::DotDot => "has a `..` among its levels, and a path is read as written",
            Self::NoHome => "is read under the home, and no home is known to the check",
        }
    }
}

/// The path `written` read under `home`: a path beginning `~/` is under the home, one beginning `/`
/// is as it is.
fn read(written: &str, home: Option<&Path>) -> Result<PathBuf, Unread> {
    let tilde = written.strip_prefix("~/");
    if tilde.is_none() && !written.starts_with('/') {
        return Err(Unread::Form);
    }
    if written.contains(['*', '?', '[']) {
        return Err(Unread::Wildcard);
    }
    if written.split('/').any(|level| level == "..") {
        return Err(Unread::DotDot);
    }
    match (tilde, home) {
        (Some(rest), Some(home)) => Ok(home.join(rest)),
        (Some(_), None) => Err(Unread::NoHome),
        (None, _) => Ok(PathBuf::from(written)),
    }
}

/// A path of a removal or a root read as the check reads it, under `home`: none where it is
/// unreadable as written, which the check refused before any run.
#[must_use]
pub fn read_written(written: &str, home: Option<&Path>) -> Option<PathBuf> {
    read(written, home).ok()
}

/// How a path stands to another, by their levels.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Meets {
    /// The same path.
    Is,
    /// The path lies inside the other.
    Inside,
    /// The other lies inside the path.
    Holds,
}

impl Meets {
    /// The words that say it of a path, ahead of what it meets.
    const fn said(self) -> &'static str {
        match self {
            Self::Is => "is",
            Self::Inside => "lies inside",
            Self::Holds => "holds",
        }
    }
}

/// How `path` stands to `other`, none where they share no place.
fn meets(path: &Path, other: &Path) -> Option<Meets> {
    if path == other {
        Some(Meets::Is)
    } else if path.starts_with(other) {
        Some(Meets::Inside)
    } else if other.starts_with(path) {
        Some(Meets::Holds)
    } else {
        None
    }
}

/// The refusals over the removal rows alone, each naming the row by its id and its file: a limit
/// that is not above zero, a path unreadable as written, a path that is the home or a root or holds
/// one, a path that is, lies inside or holds a place the check protects, and a path under no root.
pub(crate) fn rows_refusals(rows: &Rows) -> Vec<Refusal> {
    let facts = &rows.facts;
    let home = facts.home.as_deref();
    let mut refused = Vec::new();
    let mut roots: Option<Vec<PathBuf>> = facts.roots.as_ref().map(|_| Vec::new());
    if let (Some(written), Some(read_roots)) = (&facts.roots, roots.as_mut()) {
        for root in written.iter().filter(|_| !rows.removals.is_empty()) {
            match read(root, home) {
                Ok(path) => read_roots.push(path),
                Err(why) => {
                    refused.push(Refusal::new(format!(
                        "`[start] removal_roots` names `{root}`, which {}",
                        why.said()
                    )));
                },
            }
        }
    }
    let protected = protected(rows);
    for row in rows.removals.values() {
        let said =
            |what: String| Refusal::new(format!("the removal `{}` in {} {what}", row.id, row.file));
        if row.limit <= 0 {
            refused.push(said(
                "has a `limit` that is no whole number above zero".to_string(),
            ));
        }
        for written in &row.paths {
            let path = match read(written, home) {
                Ok(path) => path,
                Err(why) => {
                    refused.push(said(format!("has a path `{written}` that {}", why.said())));
                    continue;
                },
            };
            if let Some(line) = met(&path, home, roots.as_deref(), &protected) {
                refused.push(said(format!("has a path `{written}` that {line}")));
            }
        }
    }
    refused
}

/// What the path `path` is, lies inside or holds among the home, the roots and the protected
/// places, or that it lies under no root, as the end of a line; none where it passes.
fn met(
    path: &Path,
    home: Option<&Path>,
    roots: Option<&[PathBuf]>,
    protected: &[(String, PathBuf)],
) -> Option<String> {
    if let Some(m) = home.and_then(|h| meets(path, h)) {
        if m != Meets::Inside {
            return Some(format!("{} the home", m.said()));
        }
    }
    for root in roots.unwrap_or_default() {
        if let Some(m) = meets(path, root).filter(|m| *m != Meets::Inside) {
            return Some(format!("{} a root", m.said()));
        }
    }
    // The line names the place the path is, else the narrowest it lies inside, else one it holds.
    let all: Vec<(Meets, &String)> = protected
        .iter()
        .filter_map(|(what, place)| meets(path, place).map(|m| (m, what)))
        .collect();
    for wanted in [Meets::Is, Meets::Inside, Meets::Holds] {
        if let Some((m, what)) = all.iter().find(|(m, _)| *m == wanted) {
            return Some(format!("{} {what}", m.said()));
        }
    }
    match roots {
        None => {
            Some(
                "is under no root, and `[start] removal_roots` is unset, so no removal runs"
                    .to_string(),
            )
        },
        Some(roots) if roots.iter().any(|r| path.starts_with(r)) => None,
        Some(_) => Some("lies under no directory `[start] removal_roots` names".to_string()),
    }
}

/// The places the check protects, each with the words that name it: the content repository's root,
/// the directory of each repository row, the host's configuration directory and the files of the
/// places the surface writes.
fn protected(rows: &Rows) -> Vec<(String, PathBuf)> {
    let facts = &rows.facts;
    // The root comes last: a repository's directory lies inside it, and a line names the narrowest
    // place a path meets.
    let mut places = Vec::new();
    for repo in rows.repositories.values() {
        places.push((
            format!("the directory of the repository `{}`", repo.id),
            facts.root.join(&repo.directory),
        ));
    }
    if let Some(dir) = &facts.config_dir {
        places.push((
            "the host's configuration directory".to_string(),
            dir.clone(),
        ));
    }
    for file in &facts.place_files {
        places.push((
            "a file of a place the surface writes".to_string(),
            file.clone(),
        ));
    }
    places.push((
        "the content repository's root".to_string(),
        facts.root.clone(),
    ));
    places
}

/// What the classes `held` give of removals, composed by the law of a set with a denying side:
/// every class's `removes` on the allowing side, every class's `keeps` on the denying side, so a
/// removal that one class gives and another keeps is a kept one and no removal.
pub(crate) fn composed(held: &[&ClassRow]) -> Items<String> {
    let gifts: Vec<(&str, &[String], &[String])> = held
        .iter()
        .map(|c| (c.id.as_str(), c.removes.as_slice(), c.keeps.as_slice()))
        .collect();
    compose_union::<Removals>(&gifts)
}

/// What a seat holding `held` is refused for of its removals, `who` naming the seat or the role that
/// forms it: a removal it runs whose path is, lies inside or holds a path of a keep it holds,
/// naming both rows.
pub(crate) fn seat_refusals(rows: &Rows, who: &str, held: &[&ClassRow]) -> Vec<Refusal> {
    let items = composed(held);
    let home = rows.facts.home.as_deref();
    let paths = |row: &RemovalRow| -> Vec<(String, PathBuf)> {
        row.paths
            .iter()
            .filter_map(|w| read(w, home).ok().map(|p| (w.clone(), p)))
            .collect()
    };
    let mut refused = Vec::new();
    for run in items.allowed.keys().filter_map(|id| rows.removals.get(id)) {
        for kept in items.denied.keys().filter_map(|id| rows.removals.get(id)) {
            for (written, path) in paths(run) {
                for (_, other) in paths(kept) {
                    if let Some(m) = meets(&path, &other) {
                        refused.push(Refusal::new(format!(
                            "{who} runs the removal `{}`, whose path `{written}` {} a path the \
                             removal `{}` keeps",
                            run.id,
                            m.said(),
                            kept.id
                        )));
                    }
                }
            }
        }
    }
    refused
}
