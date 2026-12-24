//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The command a repository makes its generated files with, `pre-release-hook` of `release.toml`,
//! run once a bump is written and before it is committed. The key is cargo-release's, and so are
//! the variables the command is handed.

use std::fmt;
use std::path::Path;

use homma_api::{RepoKind, Version};

use super::plan::PlanError;
use super::run::{ReleaseError, Setup};
use super::version_lines::{self, Moving};
use super::workspace::Layout;
use super::{auth, git, lines, packages, toml_doc, version};

/// The key of `release.toml` naming the command.
pub const KEY: &str = "pre-release-hook";

/// What a placeholder of cargo-release opens with, none of which is filled here.
const PLACEHOLDER: &str = "{{";

/// The variables `gh` reads a token from, which a route to GitHub makes the tag and the release
/// with.
const GH_TOKENS: [&str; 4] =
    ["GH_TOKEN", "GITHUB_TOKEN", "GH_ENTERPRISE_TOKEN", "GITHUB_ENTERPRISE_TOKEN"];

/// A command run before a bump is committed, for the package whose directory declares it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hook {
    /// Relative to the repository's root, `.` for the root.
    pub dir:     String,
    pub package: String,
    pub command: Command,
}

impl fmt::Display for Hook {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}` in {}", self.command, self.dir)
    }
}

/// A program and its arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    program: String,
    args:    Vec<String>,
}

impl fmt::Display for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.program)?;
        self.args.iter().try_for_each(|a| write!(f, " {a}"))
    }
}

/// The command `KEY` holds in a parsed `release.toml`, an array of strings or one string naming a
/// program, or why it does not read as one.
pub fn read(value: &tomlfuse_parse::Entry<'_, '_>) -> Result<Command, String> {
    let words = toml_doc::string(value)
        .map(|program| vec![program])
        .or_else(|| toml_doc::strings(value))
        .ok_or_else(|| {
            format!("`{KEY}` is neither an array of strings nor a string naming a program")
        })?;
    if let Some(word) = words.iter().find(|w| w.contains(PLACEHOLDER)) {
        return Err(format!(
            "`{KEY}` holds `{word}`, and no placeholder is filled here"
        ));
    }
    let mut words = words.into_iter();
    match words.next().filter(|program| !program.is_empty()) {
        Some(program) => {
            Ok(Command {
                program,
                args: words.collect(),
            })
        },
        None => Err(format!("`{KEY}` names no program")),
    }
}

/// The commands of a bump in the order they run: the root's, whatever the root declares, and then
/// that of each package whose version the bump writes. `repo` is the repository's name, which the
/// root's is handed where the root declares no package.
pub fn planned(
    root: &Path,
    repo: &str,
    kind: RepoKind,
    layout: &Layout,
) -> Result<Vec<Hook>, PlanError> {
    let mut from = vec![Moving {
        name: root_name(root, kind).unwrap_or_else(|| repo.to_string()),
        dir:  ".".to_string(),
    }];
    if kind.has_crate() {
        let bumped = version_lines::bumped(root, layout)?;
        from.extend(bumped.into_iter().filter(|m| m.dir != "."));
    }
    let mut out = Vec::new();
    for m in from {
        if let Some(command) = lines::declaration(root, &m.dir)?.pre_release_hook {
            out.push(Hook {
                dir: m.dir,
                package: m.name,
                command,
            });
        }
    }
    Ok(out)
}

/// The name of the package the root of a repository of `kind` declares.
fn root_name(root: &Path, kind: RepoKind) -> Option<String> {
    version::manifests(kind)
        .find_map(|file| packages::declared_name(root, file))
        .or_else(|| packages::packages(root, kind).jsr)
}

/// What the command does not inherit: the variables every git call of homma's loses, and each one
/// the run reads a token from or hands one on in, `named` by the workspace manifest among them.
fn not_inherited(named: &[String]) -> Result<Vec<String>, git::GitError> {
    let handed = auth::ENTRIES.iter().filter_map(auth::Entry::token);
    Ok(git::local_vars()?
        .iter()
        .chain(named)
        .cloned()
        .chain(handed.map(|t| t.env_var.to_string()))
        .chain(GH_TOKENS.map(str::to_string))
        .collect())
}

/// `hook` run in its package's directory for the bump of `from` to `to`, refused with what it
/// printed where it could not be run or did not exit 0.
pub fn run(
    setup: &Setup<'_>,
    root: &Path,
    hook: &Hook,
    from: &Version,
    to: &Version,
) -> Result<(), ReleaseError> {
    let root = std::path::absolute(root)?;
    let dir = std::path::absolute(root.join(&hook.dir))?;
    let (from, to) = (from.to_string(), to.to_string());
    let env = [
        ("PREV_VERSION", from.as_str()),
        ("NEW_VERSION", to.as_str()),
        ("CRATE_NAME", hook.package.as_str()),
        ("CRATE_ROOT", &dir.to_string_lossy()),
        ("WORKSPACE_ROOT", &root.to_string_lossy()),
        ("DRY_RUN", "false"),
    ];
    let args: Vec<&str> = hook.command.args.iter().map(String::as_str).collect();
    let lost = not_inherited(setup.secrets)?;
    let program = &hook.command.program;
    let said = match setup.builder.run(&dir, program, &args, &lost, &env) {
        Ok(out) if out.ok() => return Ok(()),
        Ok(out) => out.log(),
        Err(e) => e.to_string(),
    };
    Err(ReleaseError::PreRelease {
        hook: hook.to_string(),
        said,
    })
}
