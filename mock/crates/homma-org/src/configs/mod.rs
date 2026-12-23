//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The tool configs every repo is meant to share, and whether it has them.
//!
//! `rustfmt.toml`, `deny.toml` and whatever joins them are the same file in
//! every repo that has one. What differs between repos is only whether one got
//! copied, and a repo without a `rustfmt.toml` formats to rustfmt's defaults
//! rather than ours, which surfaces months later as noise inside somebody's
//! unrelated diff.
//!
//! So the canonical copies live in one place and this compares against them.
//! Which repos want a given one is a property of that config, so it travels
//! with it, as the directory it sits in. [`tags`] reads the directory's name and
//! [`ecosystems`] the rows that say which repos a name in it means.
//!
//! Absence is acted on and difference is not. A missing config is a fact:
//! nothing was decided, and placing the template is what somebody would have
//! done by hand. A config that differs is a question this module cannot answer,
//! because a deliberate exception and a drifted copy look identical on disk. It
//! is reported and left exactly as it is.
//!
//! There is no way for a repo to write down that it does not want a config it
//! is otherwise in the set for, and that is deliberate. A derived refusal is
//! worked out again on every run, so it is right whenever the repo changes and
//! needs nobody to revisit it: a repo that cannot take a nightly-only config
//! says so by not pinning a nightly. A written one is remembered instead, and
//! goes on claiming what it claimed after that stops being true, with nothing
//! able to tell, because the thing it asserts is exactly the thing nobody
//! rechecks. Where a repo needs a refusal that is not derivable, the fix is a
//! new giveaway or a new tag, both of which are data.

pub mod ecosystems;
mod finding;
pub mod tags;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub use ecosystems::{ECOSYSTEMS_FILE, Ecosystems};
pub use finding::{ConfigFinding, FindingKind};
use homma_api::{ContainedPath, Root};
pub use tags::{Severity, Tag};

/// Where the canonical copies live, relative to the workspace root.
pub const CONFIGS_DIR: &str = ".shared/configs";

/// One canonical config.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Template {
    /// The name it deploys as, which is also the name it is stored under. No
    /// mapping, so there is nothing to drift.
    pub file_name: String,
    /// Which repos want it, and how hard a rule it is for each.
    ///
    /// Empty is a template nobody has said where to put. It is loaded anyway,
    /// so it can be reported rather than passed over silently.
    pub tags:      Vec<Tag>,
    /// The bytes, exactly as they deploy. Nothing is stripped on the way, so
    /// comparing a repo's copy against this stays a comparison of bytes.
    pub body:      Vec<u8>,
}

impl Template {
    /// The paths in `repo_dir` that count as having this config.
    ///
    /// The root, then `mock/`. A repo whose Cargo workspace lives under `mock/`
    /// may keep its config only there, and it is not missing anything.
    pub fn satisfying_paths(&self, repo_dir: &Path) -> [PathBuf; 2] {
        [repo_dir.join(&self.file_name), repo_dir.join("mock").join(&self.file_name)]
    }

    /// Where the copy is, if there is one.
    pub fn found_at(&self, repo_dir: &Path) -> Option<PathBuf> {
        self.satisfying_paths(repo_dir)
            .into_iter()
            .find(|p| p.is_file())
    }

    /// The tag by which a repo in the ecosystems `inside` takes this template,
    /// or `None` where it is in none of its sets.
    ///
    /// The strongest among the sets the repo is actually in. A config that is
    /// required of Rust repos and suggested for deno ones is required of a repo
    /// that is both, because the stronger claim is the one somebody made. Of
    /// two as strong, the narrower says more of the repo.
    fn taken_by(&self, inside: &BTreeSet<&str>, rows: &Ecosystems) -> Option<&Tag> {
        self.tags
            .iter()
            .filter(|t| inside.contains(t.ecosystem.as_str()))
            .reduce(|held, next| {
                let narrower = next.severity == held.severity
                    && rows.is_part_of(&next.ecosystem, &held.ecosystem);
                if next.severity > held.severity || narrower { next } else { held }
            })
    }

    /// Whether this is a variant of `wide`: a file of the same name whose every
    /// set is a narrower part of one of `wide`'s, so a repo in it takes this
    /// copy and never both.
    ///
    /// Not where `wide` holds one of its sets as well or a narrower part of
    /// one. Each copy would then be for some repo the narrower.
    fn varies(&self, wide: &Self, rows: &Ecosystems) -> bool {
        let part = |narrow: &Tag, wide: &Tag| rows.is_part_of(&narrow.ecosystem, &wide.ecosystem);
        self.file_name == wide.file_name
            && !self.tags.is_empty()
            && self.tags.iter().all(|t| {
                wide.tags.iter().any(|w| part(t, w))
                    && !wide
                        .tags
                        .iter()
                        .any(|w| w.ecosystem == t.ecosystem || part(w, t))
            })
    }

    /// Whether the repo is in a set one of this template's is a narrower part
    /// of, asked where it is not in the tagged set itself.
    ///
    /// That repo is not one the template passes over. It is one the template
    /// cannot serve, and the difference matters: passing over a deno repo is
    /// right, while passing over a stable Rust repo leaves the only Rust repo
    /// in a workspace with no formatting config and no sign of it.
    fn is_a_near_miss(&self, inside: &BTreeSet<&str>, rows: &Ecosystems) -> bool {
        self.tags
            .iter()
            .flat_map(|t| rows.wider(&t.ecosystem))
            .any(|wider| inside.contains(wider))
    }
}

/// Reading `.shared/configs/` failed.
#[derive(Debug)]
pub enum TemplateError {
    /// The directory is not there.
    Missing(PathBuf),
    /// It is there and could not be read.
    Io(PathBuf, std::io::Error),
    /// The rows of the ecosystems were refused.
    BadRow(PathBuf, ecosystems::RowsError),
    /// A tag directory names something that has no row, or names one twice.
    BadTag(String, tags::TagsError),
    /// One file name appears under two tag directories, and neither copy is a
    /// variant of the other.
    ///
    /// Refused rather than resolved. Two answers for one config is a
    /// contradiction, and picking either would be this deciding something
    /// nobody wrote down.
    Conflict(String, String, String),
}

impl std::fmt::Display for TemplateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing(p) => {
                write!(
                    f,
                    "no shared configs at {}; nothing to compare a repo against",
                    p.display()
                )
            },
            Self::Io(p, e) => write!(f, "reading {}: {e}", p.display()),
            Self::BadRow(p, e) => write!(f, "{}: {e}", p.display()),
            Self::BadTag(dir, e) => write!(f, "the tag directory `{dir}`: {e}"),
            Self::Conflict(name, a, b) => {
                write!(
                    f,
                    "`{name}` is under both `{a}` and `{b}`; which one applies is unstated"
                )
            },
        }
    }
}

impl std::error::Error for TemplateError {}

/// What a workspace shares: every canonical config, and the ecosystems that say
/// which repos each is for.
///
/// Read together, because a tag means nothing without the row it names.
#[derive(Debug, Clone, Default)]
pub struct Shared {
    rows:      Ecosystems,
    templates: Vec<Template>,
}

impl Shared {
    /// Every canonical config under `dir`, which is a workspace root.
    ///
    /// One level of subdirectories, each naming the tags its contents carry. A
    /// file loose at the top level is untagged, which is a config nobody has
    /// said where to put: it is loaded so it can be reported.
    ///
    /// `README.md` is documentation for the directory rather than a config and
    /// is skipped by name, at either level, and so is [`ECOSYSTEMS_FILE`] at
    /// the top one. A workspace without that file declares no ecosystem.
    pub fn read(dir: &Path) -> Result<Self, TemplateError> {
        let at = dir.join(CONFIGS_DIR);
        if !at.is_dir() {
            return Err(TemplateError::Missing(at));
        }
        let rows = read_rows(&at.join(ECOSYSTEMS_FILE))?;
        let mut out: Vec<(Template, String)> = Vec::new();
        for entry in read_dir(&at)? {
            let path = entry.path();
            let Some(name) = path.file_name().and_then(|n| n.to_str()).map(str::to_owned) else {
                continue;
            };
            if name == "README.md" || name == ECOSYSTEMS_FILE {
                continue;
            }
            if path.is_dir() {
                let tags = Tag::parse_dir(&name, &rows)
                    .map_err(|e| TemplateError::BadTag(name.clone(), e))?;
                for inner in read_dir(&path)? {
                    let inner_path = inner.path();
                    if !inner_path.is_file() {
                        continue;
                    }
                    let Some(file_name) = inner_path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .map(str::to_owned)
                    else {
                        continue;
                    };
                    if file_name == "README.md" {
                        continue;
                    }
                    push(&mut out, &rows, &inner_path, file_name, tags.clone(), &name)?;
                }
            } else if path.is_file() {
                push(&mut out, &rows, &path, name, Vec::new(), ".")?;
            }
        }
        out.sort_by(|a, b| a.0.file_name.cmp(&b.0.file_name));
        Ok(Self {
            rows,
            templates: out.into_iter().map(|(t, _)| t).collect(),
        })
    }

    /// Whether there is no config to compare a repo against.
    pub fn is_empty(&self) -> bool {
        self.templates.is_empty()
    }

    /// The one copy of `file_name` a repo in the ecosystems `inside` takes,
    /// with the tag it takes it by, or none where the repo is in no set of any
    /// copy. A variant stands in for the copy it varies.
    fn taken(&self, inside: &BTreeSet<&str>, file_name: &str) -> Option<(&Template, &Tag)> {
        self.templates
            .iter()
            .filter(|t| t.file_name == file_name)
            .filter_map(|t| Some((t, t.taken_by(inside, &self.rows)?)))
            .reduce(
                |held, next| {
                    if next.0.varies(held.0, &self.rows) { next } else { held }
                },
            )
    }
}

fn read_rows(at: &Path) -> Result<Ecosystems, TemplateError> {
    match std::fs::read_to_string(at) {
        Ok(text) => {
            Ecosystems::parse(&text).map_err(|e| TemplateError::BadRow(at.to_path_buf(), e))
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Ecosystems::default()),
        Err(e) => Err(TemplateError::Io(at.to_path_buf(), e)),
    }
}

fn read_dir(at: &Path) -> Result<Vec<std::fs::DirEntry>, TemplateError> {
    let entries = std::fs::read_dir(at).map_err(|e| TemplateError::Io(at.to_path_buf(), e))?;
    entries
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| TemplateError::Io(at.to_path_buf(), e))
}

fn push(
    out: &mut Vec<(Template, String)>,
    rows: &Ecosystems,
    path: &Path,
    file_name: String,
    tags: Vec<Tag>,
    from: &str,
) -> Result<(), TemplateError> {
    let body = std::fs::read(path).map_err(|e| TemplateError::Io(path.to_path_buf(), e))?;
    let new = Template {
        file_name,
        tags,
        body,
    };
    if let Some((_, other)) = out.iter().find(|(t, _)| {
        t.file_name == new.file_name && !new.varies(t, rows) && !t.varies(&new, rows)
    }) {
        return Err(TemplateError::Conflict(
            new.file_name,
            other.clone(),
            from.to_string(),
        ));
    }
    out.push((new, from.to_string()));
    Ok(())
}

/// Compare one repo against the canonical configs, writing nothing.
///
/// This is what the commit path runs. It is separate from [`ensure`] because
/// placing a config turns a check on, and a check that was not running has not
/// been passing: the consequences land wherever that tool looks, which is
/// routinely somewhere nobody had in mind. A gate that ran on every commit and
/// wrote into the tree it inspects would hand somebody that at the worst
/// possible moment.
pub fn inspect(repo_dir: &Path, shared: &Shared) -> Vec<ConfigFinding> {
    inspect_as(repo_dir, &shared.rows.of(repo_dir), shared)
}

/// The comparison of a repo already known to be in the ecosystems `inside`,
/// which are read off the disk once for all of its configs.
fn inspect_as(repo_dir: &Path, inside: &BTreeSet<&str>, shared: &Shared) -> Vec<ConfigFinding> {
    let templates = &shared.templates;
    let mut findings = Vec::new();
    for (i, t) in templates.iter().enumerate() {
        // a file and its variants are one question, asked at the first of them
        if templates[.. i].iter().any(|o| o.file_name == t.file_name) {
            continue;
        }
        let found = t.found_at(repo_dir);
        let mut say = |tag: Option<&Tag>, kind| {
            findings.push(ConfigFinding {
                file: t.file_name.clone(),
                ecosystem: tag.map(|t| t.ecosystem.clone()),
                kind,
            });
        };
        if t.tags.is_empty() {
            // Reported once per repo rather than once per workspace, because a
            // template with no home is a question about every repo equally and
            // the operator is looking at a per-repo table.
            if found.is_none() {
                say(None, FindingKind::CannotInfer);
            }
            continue;
        }
        let Some((t, tag)) = shared.taken(inside, &t.file_name) else {
            let near = templates
                .iter()
                .filter(|o| o.file_name == t.file_name)
                .any(|o| o.is_a_near_miss(inside, &shared.rows));
            if found.is_none() && near {
                say(
                    None,
                    FindingKind::NoVariantFits(
                        "it is tagged for a narrower set of repos than this one is in".into(),
                    ),
                );
            }
            continue;
        };
        say(Some(tag), match found.map(std::fs::read) {
            Some(Ok(have)) if have == t.body => FindingKind::Matches,
            Some(Ok(_)) => FindingKind::Differs,
            Some(Err(e)) => FindingKind::Unread(e.to_string()),
            None => FindingKind::Missing(tag.severity),
        });
    }
    findings
}

/// Compare one repo against the canonical configs, placing what is missing.
///
/// `repo_dir` is contained under `root` already, which is what makes a
/// placement a contained write rather than a bare `std::fs` one.
///
/// Built on [`inspect`] rather than beside it, so the two cannot come to
/// different answers about what a repo is missing.
pub fn ensure(root: &Root, repo_dir: &ContainedPath, shared: &Shared) -> Vec<ConfigFinding> {
    let inside = shared.rows.of(repo_dir.as_path());
    let mut findings = inspect_as(repo_dir.as_path(), &inside, shared);
    for f in &mut findings {
        if !matches!(f.kind, FindingKind::Missing(_)) {
            continue;
        }
        let Some((t, _)) = shared.taken(&inside, &f.file) else {
            continue;
        };
        let placed = root
            .contain_under(repo_dir, &f.file)
            .map_err(|e| e.to_string())
            .and_then(|p| root.write(&p, &t.body).map_err(|e| e.to_string()));
        f.kind = match placed {
            Ok(()) => FindingKind::Placed,
            Err(e) => FindingKind::Failed(e),
        };
    }
    findings
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod loading;
