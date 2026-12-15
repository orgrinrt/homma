//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! A plan as it is printed before anything moves: the commits since the last tag, the versions the
//! release moves, the changelog blocks, and what publishes and builds.

use std::fmt;
use std::num::NonZeroU64;

use super::changelog;
use super::plan::{Plan, PlanError};
use super::workspace::Layout;

impl fmt::Display for Plan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.repo_moves {
            writeln!(
                f,
                "the repo's own line has nothing since `{}` and stays at {}",
                self.last_tag.as_deref().unwrap_or_default(),
                self.current
            )?;
        } else {
            self.fmt_repo(f)?;
        }
        for l in &self.lines {
            match &l.from {
                Some(from) if l.last_tag.is_some() => {
                    writeln!(
                        f,
                        "`{}` moves from {from} to {}, tagged `{}`",
                        l.name, l.to, l.tag
                    )?
                },
                _ => {
                    writeln!(
                        f,
                        "`{}` is new on its own line at {}, tagged `{}`",
                        l.name, l.to, l.tag
                    )?
                },
            }
        }
        if self.repo_moves {
            writeln!(f)?;
            f.write_str(&self.changelog)?;
        }
        for l in &self.lines {
            writeln!(f)?;
            writeln!(f, "into {}/CHANGELOG.md:", l.dir())?;
            f.write_str(&l.changelog)?;
        }
        writeln!(f)?;
        if self.publishes.is_empty() {
            writeln!(f, "nothing publishes")?;
        } else {
            writeln!(f, "publishes, in order:")?;
            for (reg, name, v) in &self.publishes {
                writeln!(f, "  {name} {v} to {reg}")?;
            }
        }
        if !self.built.is_empty() {
            writeln!(f, "builds and checks, after the bump and before the merge:")?;
            for b in &self.built {
                writeln!(f, "  {b}")?;
            }
        }
        for (tag, body) in self.bodies().unwrap_or_default() {
            if body.cut {
                writeln!(
                    f,
                    "the forge release body of `{tag}` is cut at {} of {} bytes; the changelog \
                     file keeps the whole block",
                    body.text.len(),
                    self.body_max
                )?;
            }
        }
        Ok(())
    }
}

impl Plan {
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

    fn fmt_repo(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.last_tag {
            Some(t) => writeln!(f, "{} commit(s) since `{t}`:", self.commits.len())?,
            None => {
                writeln!(
                    f,
                    "{} commit(s), and no release tag yet:",
                    self.commits.len()
                )?
            },
        }
        for c in &self.commits {
            writeln!(f, "  {} {}", c.sha, c.subject)?;
        }
        match &self.layout {
            Layout::Set {
                primary,
                ..
            } => {
                writeln!(
                    f,
                    "`{}` {} becomes {}, tagged `{}`",
                    primary.name, self.current, self.next, self.tag
                )?
            },
            Layout::Single => {
                writeln!(
                    f,
                    "version {} becomes {}, tagged `{}`",
                    self.current, self.next, self.tag
                )?
            },
        }
        for r in &self.riders {
            match (&r.from, r.moves()) {
                (Some(from), true) => writeln!(f, "`{}` moves from {from} to {}", r.name, r.to)?,
                (None, _) => writeln!(f, "`{}` is new at {}", r.name, r.to)?,
                (Some(_), false) if r.changed => {
                    writeln!(
                        f,
                        "warning: `{}` changed since `{}` and stays at {}; its change publishes \
                         only once its version moves",
                        r.name,
                        self.last_tag.as_deref().unwrap_or_default(),
                        r.to
                    )?
                },
                (Some(_), false) => writeln!(f, "`{}` stays at {}", r.name, r.to)?,
            }
        }
        if !self.version_lines.is_empty() {
            writeln!(f, "lines moving with the version:")?;
            for m in &self.version_lines {
                writeln!(f, "  {m}")?;
            }
        }
        Ok(())
    }
}
