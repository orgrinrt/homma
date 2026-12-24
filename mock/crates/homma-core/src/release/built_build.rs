//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The build of a declared file and its check, run between the bump and the
//! merge: the tree the merge will make is worked out without moving either
//! branch, checked out on its own, built there with the environment the
//! deep dive gives it, digested, run where it declares what it answers, and
//! kept.

use std::fmt;
use std::path::{Path, PathBuf};

use super::built::Built;
use super::landing::Landed;
use super::plan::Plan;
use super::run::{ReleaseError, Setup};
use super::{built_rows, git, sh};

/// The variables a build does not inherit: the flags and the target and the
/// target directory the caller chose, and the ones that choose a toolchain, so
/// the toolchain that answers in the checkout is the one that builds.
const CLEARED: [&str; 14] = [
    "RUSTFLAGS",
    "CARGO_ENCODED_RUSTFLAGS",
    "CARGO_BUILD_RUSTFLAGS",
    "CARGO_BUILD_TARGET",
    "CARGO_TARGET_DIR",
    "CARGO_BUILD_TARGET_DIR",
    "RUSTUP_TOOLCHAIN",
    "RUSTC",
    "RUSTC_WRAPPER",
    "RUSTC_WORKSPACE_WRAPPER",
    "RUSTDOC",
    "CARGO_BUILD_RUSTC",
    "CARGO_BUILD_RUSTC_WRAPPER",
    "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER",
];

/// Where a path of the checkout and of the cargo home appear in a built file.
const CHECKOUT_AS: &str = "/build";
const CARGO_HOME_AS: &str = "/cargo";

/// How the build, and a repository's own command, reach a program: with variables taken out of
/// the environment it inherits, which the release's `Runner` cannot do.
pub trait Builder {
    /// `program` in `cwd` with every variable of `cleared` removed and `env`
    /// set, capturing what it printed.
    fn run(
        &self,
        cwd: &Path,
        program: &str,
        args: &[&str],
        cleared: &[String],
        env: &[(&str, &str)],
    ) -> Result<sh::Output, sh::Spawn>;

    /// The cargo home the build's dependencies are read from.
    fn cargo_home(&self) -> Result<PathBuf, String>;
}

/// The builder that spawns the programs and reads the machine's cargo home.
pub struct RealBuild;

impl Builder for RealBuild {
    fn run(
        &self,
        cwd: &Path,
        program: &str,
        args: &[&str],
        cleared: &[String],
        env: &[(&str, &str)],
    ) -> Result<sh::Output, sh::Spawn> {
        sh::run_clearing(cwd, program, args, cleared, env, None)
    }

    fn cargo_home(&self) -> Result<PathBuf, String> {
        let set = |k: &str| {
            std::env::var_os(k)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        };
        set("CARGO_HOME")
            .or_else(|| set("HOME").map(|h| h.join(".cargo")))
            .ok_or_else(|| "neither CARGO_HOME nor HOME is set".to_string())
    }
}

/// One file the release built and kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltFile {
    pub bin:     String,
    pub pin_key: String,
    /// The toolchain's host, which the file runs on.
    pub target:  String,
    /// `<bin>-<tag>-<target>`.
    pub name:    String,
    /// The sha256 of the file's bytes, in lower-case hex.
    pub sha256:  String,
    /// Where the copy is kept. It is taken away once the file is attached, so
    /// after an attach the path names a copy that is no longer there.
    pub kept:    PathBuf,
}

/// What step 4's last act made: the tree the files were built from, and the
/// files in the order the repository declares them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltRun {
    pub tree:  String,
    pub files: Vec<BuiltFile>,
}

/// Why a file was not built or was refused.
#[derive(Debug)]
pub enum BuildError {
    /// The tree could not be checked out.
    Checkout(String),
    Spawn(sh::Spawn),
    /// The cargo home could not be found.
    Home(String),
    /// `rustc -vV` named no host.
    NoHost {
        bin: String,
    },
    /// `cargo build` failed.
    Failed {
        bin: String,
        log: String,
    },
    /// The build made no file where cargo puts it.
    Missing {
        bin: String,
        at:  PathBuf,
    },
    /// The built file did not answer as the declaration says.
    Refused {
        bin: String,
        why: String,
    },
    Io(String),
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuildError::Checkout(why) => {
                write!(f, "the tree to build could not be checked out: {why}")
            },
            BuildError::Spawn(e) => write!(f, "{e}"),
            BuildError::Home(why) => write!(f, "no cargo home to remap: {why}"),
            BuildError::NoHost {
                bin,
            } => write!(f, "`rustc -vV` names no host for `{bin}`"),
            BuildError::Failed {
                bin,
                log,
            } => write!(f, "the build of `{bin}` failed:\n{}", log.trim_end()),
            BuildError::Missing {
                bin,
                at,
            } => write!(f, "the build of `{bin}` left no file at {}", at.display()),
            BuildError::Refused {
                bin,
                why,
            } => write!(f, "the built `{bin}` is refused: {why}"),
            BuildError::Io(why) => write!(f, "{why}"),
        }
    }
}

impl std::error::Error for BuildError {}

impl From<sh::Spawn> for BuildError {
    fn from(e: sh::Spawn) -> Self {
        BuildError::Spawn(e)
    }
}

/// The sha256 of `bytes`, in lower-case hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = ring::digest::digest(&ring::digest::SHA256, bytes);
    digest.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

/// Whether `said` holds `tag` as a word of its own: set off by white space or
/// by quotes, brackets, commas, colons or semicolons, so `0.1.0` is not found
/// in `0.1.0-rc.1` or in `10.1.0`.
pub fn holds_word(said: &str, tag: &str) -> bool {
    said.split(|c: char| c.is_whitespace() || "\"'()[]<>,;:".contains(c))
        .any(|w| w == tag)
}

/// The tree the release's merge makes, worked out without moving either
/// branch, and refused where it does not merge cleanly: a merge with a
/// conflict has no tree, so the run stops where it cannot build.
fn merged_tree(
    setup: &Setup<'_>,
    root: &Path,
    landed: Option<&Landed>,
) -> Result<String, ReleaseError> {
    if setup.trunk == setup.release {
        return Ok(git::tree(root, "HEAD")?);
    }
    match landed {
        Some(Landed::Release(merge)) => Ok(git::tree(root, merge)?),
        Some(Landed::Unmeasured(merge)) => {
            Err(ReleaseError::NotLanded {
                base: setup.release.to_string(),
                at:   merge.clone(),
                tip:  git::head(root)?,
            })
        },
        _ => Ok(git::merge_tree(root, setup.release, setup.trunk)?),
    }
}

/// Step 5's refusal: the merge `sha` holds another tree than `built`, the tree
/// the declared files were built from. Where nothing was built there is no tree
/// to hold to.
pub fn refuse_other_tree(root: &Path, sha: &str, built: Option<&str>) -> Result<(), ReleaseError> {
    let Some(built) = built else {
        return Ok(());
    };
    let has = git::tree(root, sha)?;
    if has == built {
        return Ok(());
    }
    Err(ReleaseError::NotBuilt {
        merge: sha.to_string(),
        has,
        built: built.to_string(),
    })
}

/// Step 4's last act: every file the plan declares built and checked from the
/// tree step 5 will tag, each in a checkout of its own that is gone again when
/// the step ends, and kept under the cache. `None` where nothing is declared.
pub fn step_build(
    setup: &Setup<'_>,
    root: &Path,
    plan: &Plan,
    landed: Option<&Landed>,
) -> Result<Option<BuiltRun>, ReleaseError> {
    if plan.built.is_empty() {
        return Ok(None);
    }
    let tree = merged_tree(setup, root, landed)?;
    let files = build_tree(setup, root, &plan.tag, &plan.built, &tree)?;
    Ok(Some(BuiltRun {
        tree,
        files,
    }))
}

/// `declared` built from `tree` for the release of `tag`, each in a checkout that is gone again
/// when the call ends, and kept under the cache where the release's own files are kept. A run that
/// finishes a release builds the tag's tree again by this.
pub(super) fn build_tree(
    setup: &Setup<'_>,
    root: &Path,
    tag: &str,
    declared: &[Built],
    tree: &str,
) -> Result<Vec<BuiltFile>, ReleaseError> {
    let held = setup.cache.join("release").join(setup.repo);
    let work = held.join(format!("{tag}.build"));
    let kept = held.join(tag);
    let built = build_in(setup.builder, root, tag, declared, tree, &work, &kept);
    let _ = std::fs::remove_dir_all(&work);
    Ok(built?)
}

/// `declared` built from `tree` of the repository at `root`, in a checkout
/// made under `work`, the files kept under `kept`.
fn build_in(
    builder: &dyn Builder,
    root: &Path,
    tag: &str,
    declared: &[Built],
    tree: &str,
    work: &Path,
    kept: &Path,
) -> Result<Vec<BuiltFile>, BuildError> {
    let checkout = work.join("checkout");
    check_out(root, tree, work, &checkout)?;
    std::fs::create_dir_all(kept)
        .map_err(|e| BuildError::Io(format!("{}: {e}", kept.display())))?;
    let home = builder.cargo_home().map_err(BuildError::Home)?;
    declared
        .iter()
        .map(|b| one(builder, tag, b, &checkout, &home, kept))
        .collect()
}

/// The tree checked out under `checkout`, by an index of its own, so the
/// clone's index and work tree are never touched.
fn check_out(root: &Path, tree: &str, work: &Path, checkout: &Path) -> Result<(), BuildError> {
    let fail = |e: &dyn fmt::Display| BuildError::Checkout(e.to_string());
    let _ = std::fs::remove_dir_all(work);
    std::fs::create_dir_all(checkout).map_err(|e| fail(&e))?;
    let index = work.join("index");
    let env = [("GIT_INDEX_FILE", index.to_string_lossy().into_owned())];
    let env: Vec<(&str, &str)> = env.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let prefix = format!("--prefix={}/", checkout.display());
    for args in [vec!["read-tree", tree], vec!["checkout-index", "--all", &prefix]] {
        let out = git::named(root, &args, &env, None)?;
        if !out.ok() {
            return Err(fail(&out.stderr.trim()));
        }
    }
    Ok(())
}

/// One declared file: built, found, digested, checked and kept.
fn one(
    builder: &dyn Builder,
    tag: &str,
    b: &Built,
    checkout: &Path,
    home: &Path,
    kept: &Path,
) -> Result<BuiltFile, BuildError> {
    let dir = checkout.join(&b.dir);
    let mut cleared: Vec<String> = CLEARED.iter().map(|k| k.to_string()).collect();
    cleared.extend(b.revision_var.clone());
    let target = host(builder, &dir, &cleared, &b.bin)?;
    // a file whose row could not be written is refused before it is built, and before anything
    // is merged
    built_rows::refuse_unwritable(&b.bin, &b.pin_key, &target)?;
    let target_dir = checkout.join("target");
    let flags = [
        format!("--remap-path-prefix={}={CHECKOUT_AS}", checkout.display()),
        format!("--remap-path-prefix={}={CARGO_HOME_AS}", home.display()),
    ]
    .into_iter()
    .chain(b.rustflags.iter().cloned())
    .collect::<Vec<_>>()
    .join("\x1f");
    let target_dir_text = target_dir.to_string_lossy();
    let mut env: Vec<(&str, &str)> =
        vec![("CARGO_ENCODED_RUSTFLAGS", &flags), ("CARGO_TARGET_DIR", &target_dir_text)];
    if let Some(var) = &b.revision_var {
        env.push((var, tag));
    }
    let args = ["build", "--release", "--locked", "-p", &b.package, "--bin", &b.bin];
    let out = builder.run(&dir, "cargo", &args, &cleared, &env)?;
    if !out.ok() {
        return Err(BuildError::Failed {
            bin: b.bin.clone(),
            log: out.log(),
        });
    }
    let exe = if target.contains("windows") {
        format!("{}.exe", b.bin)
    } else {
        b.bin.clone()
    };
    let file = target_dir.join("release").join(exe);
    let bytes = std::fs::read(&file).map_err(|_| {
        BuildError::Missing {
            bin: b.bin.clone(),
            at:  file.clone(),
        }
    })?;
    if let Some(answers) = &b.answers {
        refuse_unless_it_answers(builder, &dir, &file, answers, b, tag)?;
    }
    let name = format!("{}-{tag}-{target}", b.bin);
    let copy = kept.join(&name);
    std::fs::copy(&file, &copy).map_err(|e| BuildError::Io(format!("{}: {e}", copy.display())))?;
    Ok(BuiltFile {
        bin: b.bin.clone(),
        pin_key: b.pin_key.clone(),
        target,
        name,
        sha256: sha256_hex(&bytes),
        kept: copy,
    })
}

/// The host the toolchain that answers in `dir` builds for.
fn host(
    builder: &dyn Builder,
    dir: &Path,
    cleared: &[String],
    bin: &str,
) -> Result<String, BuildError> {
    let out = builder.run(dir, "rustc", &["-vV"], cleared, &[])?;
    out.stdout
        .lines()
        .find_map(|l| l.strip_prefix("host: "))
        .filter(|h| out.ok() && !h.trim().is_empty())
        .map(|h| h.trim().to_string())
        .ok_or_else(|| {
            BuildError::NoHost {
                bin: bin.to_string(),
            }
        })
}

/// The file run with `answers`: refused unless it exits 0 and its standard
/// output holds the tag as a word of its own.
fn refuse_unless_it_answers(
    builder: &dyn Builder,
    dir: &Path,
    file: &Path,
    answers: &[String],
    b: &Built,
    tag: &str,
) -> Result<(), BuildError> {
    let refused = |why: String| {
        BuildError::Refused {
            bin: b.bin.clone(),
            why,
        }
    };
    let args: Vec<&str> = answers.iter().map(String::as_str).collect();
    let out = builder.run(dir, &file.to_string_lossy(), &args, &[], &[])?;
    if !out.ok() {
        return Err(refused(format!("`{}` did not exit 0", out.command_line())));
    }
    if !holds_word(&out.stdout, tag) {
        return Err(refused(format!(
            "its standard output does not hold `{tag}` as a word of its own: {}",
            out.stdout.trim()
        )));
    }
    Ok(())
}

#[cfg(test)]
#[path = "built_build_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "built_bytes_tests.rs"]
mod bytes_tests;
