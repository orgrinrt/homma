//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The plan a release prints before it moves anything: the commits since the
//! last tag, the version the level or the named version makes, the changelog
//! block, and what publishes where, in dependency order. A virtual workspace
//! plans its primary's version and names each rider as staying or moving, and
//! a member on a line of its own is planned against its own tags.

use std::num::NonZeroU64;
use std::path::Path;

use homma_api::{Level, Markers, ReleaseConfig, RepoKind, Target, Version};

use super::built::{self, Built};
use super::check::{self, Packages};
use super::git::{self, GitError, Subject};
use super::lines::{self, Line};
use super::pre_release::{self, Hook};
use super::registry::Registry;
use super::version_lines::{self, Moved};
use super::workspace::{self, Layout};
use super::{changelog, kind, locks, publish, version};

/// What a run is asked to release: the repo's line at a target, every own
/// line that moves riding it, or the own lines alone, the repo's staying.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Aim {
    Repo(Target),
    OwnLines,
}

impl From<Target> for Aim {
    fn from(t: Target) -> Self {
        Aim::Repo(t)
    }
}

impl From<Level> for Aim {
    fn from(l: Level) -> Self {
        Aim::Repo(l.into())
    }
}

impl From<Version> for Aim {
    fn from(v: Version) -> Self {
        Aim::Repo(v.into())
    }
}

impl From<Option<Target>> for Aim {
    fn from(t: Option<Target>) -> Self {
        t.map_or(Aim::OwnLines, Aim::Repo)
    }
}

pub use super::plan_error::{OffLevel, PlanError};

/// A member of a virtual workspace that is not its primary, with the version
/// its manifest carried at the last tag and carries now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ride {
    pub name:    String,
    pub from:    Option<Version>,
    pub to:      Version,
    /// Whether anything under its directory changed since the last tag.
    pub changed: bool,
}

impl Ride {
    /// Whether its manifest moved since the last tag, so it publishes.
    pub fn moves(&self) -> bool {
        self.from.as_ref() != Some(&self.to)
    }
}

/// What one release will do, printed before anything moves and carried
/// through the steps that then do it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub repo_kind:     RepoKind,
    pub layout:        Layout,
    /// The newest release tag, or none for a first release.
    pub last_tag:      Option<String>,
    pub current:       Version,
    pub next:          Version,
    pub tag:           String,
    /// Whether the repo's own line releases; where it does not, `next` is
    /// `current` and only the own lines release.
    pub repo_moves:    bool,
    pub commits:       Vec<Subject>,
    pub changelog:     String,
    /// The riders of a virtual workspace; none for a single version.
    pub riders:        Vec<Ride>,
    /// The members on lines of their own that move, in name order.
    pub lines:         Vec<Line>,
    /// The lines outside the manifests the bump moves with the version.
    pub version_lines: Vec<Moved>,
    /// Every file holding a line at the version moved from or to, which the
    /// bump commits where it differs from the trunk's.
    pub version_files: Vec<String>,
    /// The lock files the bump moves, relative to the root, the root's first.
    pub locks:         Vec<String>,
    /// The commands run once the bump is written and before it is committed.
    pub hooks:         Vec<Hook>,
    /// What publishes, in the order it publishes, at the version it publishes.
    pub publishes:     Vec<(Registry, String, Version)>,
    /// The files the repository declares its release builds, built and checked
    /// after the bump and before the merge. None where the repo's own line
    /// stays, though the declarations are read and refused there too.
    pub built:         Vec<Built>,
    /// The most bytes of a forge release's body, which a block over it is cut to.
    pub body_max:      NonZeroU64,
}

impl Plan {
    /// What the bump and the merge are named by: the repo's next version where
    /// its line moves, else each moving own line as `<crate> <version>`.
    pub fn name(&self) -> String {
        if self.repo_moves {
            return self.next.to_string();
        }
        self.lines
            .iter()
            .map(|l| format!("{} {}", l.name, l.to))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Every tag the release makes, the repo's first.
    pub fn tags(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .repo_moves
            .then(|| self.tag.clone())
            .into_iter()
            .collect();
        out.extend(self.lines.iter().map(|l| l.tag.clone()));
        out
    }

    /// This plan with its release bodies bounded at `body_max` bytes, refused where that cannot
    /// hold the heading of a block and the line that closes a cut body.
    pub(super) fn bounded(self, body_max: NonZeroU64) -> Result<Plan, PlanError> {
        let plan = Plan {
            body_max,
            ..self
        };
        plan.bodies().map_err(PlanError::Body)?;
        Ok(plan)
    }

    /// The body each tag of the plan makes of the plan's own block under its bound, the repo's
    /// first, each with the changelog file it says holds the whole block.
    ///
    /// # Errors
    /// The bound cannot hold a block's heading and the line that closes a cut body.
    pub fn bodies(&self) -> Result<Vec<(String, changelog::Body)>, changelog::BoundTooSmall> {
        let mut out = Vec::new();
        if self.repo_moves {
            let file = changelog::file_in(".");
            let body = changelog::body(&self.changelog, &file, &self.tag, self.body_max)?;
            out.push((self.tag.clone(), body));
        }
        for l in &self.lines {
            let file = changelog::file_in(l.dir());
            out.push((
                l.tag.clone(),
                changelog::body(&l.changelog, &file, &l.tag, self.body_max)?,
            ));
        }
        Ok(out)
    }
}

/// The newest release tag by version, with its version.
pub fn last_tag(root: &Path) -> Result<Option<(String, Version)>, GitError> {
    last_tag_below(root, None)
}

/// The newest release tag by version below `ceiling`, or the newest of all with none.
fn last_tag_below(
    root: &Path,
    ceiling: Option<&Version>,
) -> Result<Option<(String, Version)>, GitError> {
    let mut versioned: Vec<(String, Version)> = git::tags(root)?
        .into_iter()
        .filter_map(|t| check::tag_version(&t).map(|v| (t, v)))
        .filter(|(_, v)| ceiling.is_none_or(|c| v < c))
        .collect();
    versioned.sort_by(|a, b| a.1.cmp(&b.1));
    Ok(versioned.pop())
}

/// The version the release is about: the root's, or a set's primary's.
pub fn working_version(
    root: &Path,
    repo_kind: RepoKind,
    layout: &Layout,
) -> Result<Version, version::VersionError> {
    match layout {
        Layout::Single => version::read(root, repo_kind),
        Layout::Set {
            primary,
            ..
        } => {
            workspace::version_in_tree(root, primary).ok_or_else(|| {
                version::VersionError::Manifest(primary.manifest.clone(), "no version".into())
            })
        },
    }
}

/// The plan for releasing `head` as `aim` asks, dated `date`, with a release body bounded at the
/// workspace table's default.
pub fn plan(
    root: &Path,
    repo: &str,
    markers: &Markers,
    head: &str,
    aim: impl Into<Aim>,
    date: &str,
) -> Result<Plan, PlanError> {
    plan_within(root, repo, markers, head, aim, date, default_body_max())
}

/// The same plan with a release body bounded at `body_max` bytes, refused where that cannot hold
/// the heading of a block and the line that closes a cut body.
pub fn plan_within(
    root: &Path,
    repo: &str,
    markers: &Markers,
    head: &str,
    aim: impl Into<Aim>,
    date: &str,
    body_max: NonZeroU64,
) -> Result<Plan, PlanError> {
    plan_below(root, repo, markers, head, aim, date, None)?.bounded(body_max)
}

fn default_body_max() -> NonZeroU64 {
    ReleaseConfig::default().body_max_bytes
}

/// The plan for releasing `head` as `aim` asks, dated `date`, with the last tag and the commits
/// taken below `ceiling` where one is given, and the newest tag and every commit with none.
pub(super) fn plan_below(
    root: &Path,
    repo: &str,
    markers: &Markers,
    head: &str,
    aim: impl Into<Aim>,
    date: &str,
    ceiling: Option<&Version>,
) -> Result<Plan, PlanError> {
    let aim = aim.into();
    let repo_kind = kind::detect(root, markers).map_err(PlanError::NoManifest)?;
    let own = if repo_kind.has_crate() { lines::own(root)? } else { Vec::new() };
    let layout = workspace::layout(root, repo_kind, repo).map_err(PlanError::Layout)?;
    let (layout, own_primary) = lines::strip(layout, &own);
    if let Some(name) = own_primary {
        return Err(PlanError::OwnPrimary(name));
    }
    let current = working_version(root, repo_kind, &layout)?;
    let last = last_tag_below(root, ceiling)?;
    // the repo's own line is what lies outside the own lines; with none, every
    // commit, read as it always was
    let from = last.as_ref().map(|(t, _)| t.as_str());
    let commits = if own.is_empty() {
        match from {
            Some(f) => git::subjects(root, f, head)?,
            None => git::subjects_to(root, head)?,
        }
    } else {
        lines::repo_commits(root, &own, from, head)?
    };
    let lines = lines::moving(root, &own, head, date)?;
    let target = match aim {
        Aim::Repo(_) if commits.is_empty() && !own.is_empty() => return Err(PlanError::Nothing),
        Aim::Repo(t) => Some(t),
        Aim::OwnLines if !commits.is_empty() => {
            return Err(PlanError::RepoUnreleased(commits.len()));
        },
        Aim::OwnLines if lines.is_empty() => return Err(PlanError::Nothing),
        Aim::OwnLines => None,
    };
    let tags = git::tags(root)?;
    let built = built::declared(root)?;
    let Some(target) = target else {
        let publishes = publishes_of(root, repo_kind, &layout, &[], &lines, None)?;
        return Ok(Plan {
            repo_kind,
            layout,
            last_tag: last.map(|(t, _)| t),
            tag: check::tag_name(&tags, &current),
            next: current.clone(),
            current,
            repo_moves: false,
            commits,
            changelog: String::new(),
            riders: Vec::new(),
            version_lines: Vec::new(),
            version_files: Vec::new(),
            locks: Vec::new(),
            hooks: Vec::new(),
            lines,
            publishes,
            built: Vec::new(),
            body_max: default_body_max(),
        });
    };
    let next = next_version(&current, last.as_ref().map(|(_, v)| v), &target)?;
    let tag = check::tag_name(&tags, &next);
    let riders = rides(root, &layout, last.as_ref().map(|(t, _)| t.as_str()), head)?;
    // a rider moves one step, as the primary does
    for r in riders.iter().filter(|r| r.moves()) {
        if let Some(from) = &r.from {
            if !from.is_one_step(&r.to) {
                return Err(PlanError::NotOneStep {
                    what: format!("`{}`", r.name),
                    last: Box::new(from.clone()),
                    next: Box::new(r.to.clone()),
                });
            }
        }
    }
    let mut block = changelog::block(&next, date, &commits);
    let moved: Vec<(String, Version)> = riders
        .iter()
        .filter(|r| r.moves())
        .map(|r| (r.name.clone(), r.to.clone()))
        .collect();
    changelog::name_the_moves(&mut block, &moved);
    let publishes = publishes_of(root, repo_kind, &layout, &moved, &lines, Some(&next))?;
    let (planned_lines, locks, hooks) = if current == next {
        (version_lines::Planned::default(), Vec::new(), Vec::new())
    } else {
        let moving = version_lines::moving(root, repo_kind, &layout)?;
        (
            version_lines::planned(root, &moving, &current, &next)?,
            locks::moving(root, repo_kind, &layout, &current)?,
            pre_release::planned(root, repo, repo_kind, &layout)?,
        )
    };
    Ok(Plan {
        repo_kind,
        layout,
        last_tag: last.map(|(t, _)| t),
        current,
        next,
        tag,
        repo_moves: true,
        commits,
        changelog: block,
        riders,
        version_lines: planned_lines.moved,
        version_files: planned_lines.files,
        locks,
        hooks,
        lines,
        publishes,
        built,
        body_max: default_body_max(),
    })
}

/// What publishes and at which version: the repo's crates at `next` where its
/// line moves, a set's primary and its moved riders, and every moving own
/// line at its own version; in dependency order.
fn publishes_of(
    root: &Path,
    repo_kind: RepoKind,
    layout: &Layout,
    moved: &[(String, Version)],
    lines: &[Line],
    next: Option<&Version>,
) -> Result<Vec<(Registry, String, Version)>, PlanError> {
    let mut packages = check::packages(root, repo_kind);
    let on_line = |c: &String| lines.iter().any(|l| l.name == *c);
    let own = lines::own(root)?;
    let is_own = |c: &String| own.iter().any(|m| m.name == *c);
    match (next, layout) {
        (None, _) => {
            packages.crates.retain(on_line);
            packages.jsr = None;
            packages.npm = None;
        },
        (
            Some(_),
            Layout::Set {
                primary,
                ..
            },
        ) => {
            packages
                .crates
                .retain(|c| *c == primary.name || moved.iter().any(|(m, _)| m == c) || on_line(c));
        },
        (Some(_), Layout::Single) => packages.crates.retain(|c| !is_own(c) || on_line(c)),
    }
    Ok(publish_order(root, &packages)
        .map_err(PlanError::Cycle)?
        .into_iter()
        .map(|(reg, name)| {
            let v = moved
                .iter()
                .find(|(m, _)| *m == name)
                .map(|(_, v)| v.clone())
                .or_else(|| lines.iter().find(|l| l.name == name).map(|l| l.to.clone()))
                .or_else(|| next.cloned())
                .unwrap_or_else(|| Version::new(0, 0, 0));
            (reg, name, v)
        })
        .collect())
}

/// The target makes the version out of the last tag's; a manifest already
/// there is the release and nothing bumps, and a manifest anywhere else above
/// the tag disagrees with the target and is refused rather than silently
/// taken over it. A version named outright must be one step above the tag.
fn next_version(
    current: &Version,
    last: Option<&Version>,
    target: &Target,
) -> Result<Version, PlanError> {
    // a first release named outright is the manifest's version or one step
    // above it
    let Some(v) = last else {
        return match target {
            Target::Level(l) => Ok(current.bumped(*l)),
            Target::Version(n) if n == current || current.is_one_step(n) => Ok(n.clone()),
            Target::Version(n) => {
                Err(PlanError::NotOneStep {
                    what: "the manifest".into(),
                    last: Box::new(current.clone()),
                    next: Box::new(n.clone()),
                })
            },
        };
    };
    let next = target.next_from(v);
    if !v.is_one_step(&next) {
        return Err(PlanError::NotOneStep {
            what: "the last tag".into(),
            last: Box::new(v.clone()),
            next: Box::new(next),
        });
    }
    if current != v && *current != next {
        return Err(PlanError::OffLevel(Box::new(OffLevel {
            manifest: current.clone(),
            last: v.clone(),
            target: target.clone(),
            next,
        })));
    }
    Ok(next)
}

/// Each rider's version at the last tag and at `head`, and whether its
/// directory changed between the two.
fn rides(
    root: &Path,
    layout: &Layout,
    last_tag: Option<&str>,
    head: &str,
) -> Result<Vec<Ride>, GitError> {
    let Layout::Set {
        riders,
        ..
    } = layout
    else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for m in riders {
        let Some(to) = workspace::version_in_tree(root, m) else {
            continue;
        };
        let (from, changed) = match last_tag {
            Some(t) => {
                let dir = m.manifest.rsplit_once('/').map_or(".", |(d, _)| d);
                (
                    workspace::version_at(root, t, &m.manifest)?,
                    git::changed_between(root, t, head, dir)?,
                )
            },
            None => (None, false),
        };
        out.push(Ride {
            name: m.name.clone(),
            from,
            to,
            changed,
        });
    }
    Ok(out)
}

/// Crates in dependency order, then jsr, then npm, since the npm build is
/// made off the same source jsr took.
pub fn publish_order(root: &Path, packages: &Packages) -> Result<Vec<(Registry, String)>, String> {
    let mut out: Vec<(Registry, String)> = publish::crate_order(root, &packages.crates)?
        .into_iter()
        .map(|(name, _)| (Registry::CratesIo, name))
        .collect();
    if let Some(j) = &packages.jsr {
        out.push((Registry::Jsr, j.clone()));
    }
    if let Some(n) = &packages.npm {
        out.push((Registry::Npm, n.clone()));
    }
    Ok(out)
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;
