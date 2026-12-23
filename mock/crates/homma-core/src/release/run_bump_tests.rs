//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What the bump commit holds beside the manifest, the locks and the files a repository makes from
//! others, and what a bump that is refused leaves.

use super::*;

/// The toolchain of this repository, so a fixture builds under one that is installed.
const TOOLCHAIN: &str = include_str!("../../../../rust-toolchain.toml");

/// Runs cargo's update and any program but cargo for real, and records the rest as `Fake` does.
struct Updating {
    fake:  Fake,
    /// The directory, from the root, whose update fails with what cargo is made to say.
    fails: Option<&'static str>,
}

/// What a failing update says.
const SAID: &str = "error: no matching package named `far` found";

impl Updating {
    fn new() -> Self {
        Self::failing(None)
    }

    fn failing(fails: Option<&'static str>) -> Self {
        Updating {
            fake: Fake(RefCell::new(Vec::new())),
            fails,
        }
    }
}

impl Runner for Updating {
    fn run(
        &self,
        cwd: &Path,
        program: &str,
        args: &[&str],
        env: &[(&str, &str)],
    ) -> Result<sh::Output, sh::Spawn> {
        let update = args.first() == Some(&"update");
        if update && self.fails.is_some_and(|dir| cwd.ends_with(dir)) {
            return Ok(sh::Output {
                program: program.into(),
                args:    args.iter().map(|a| a.to_string()).collect(),
                status:  Some(101),
                stdout:  String::new(),
                stderr:  SAID.into(),
            });
        }
        if program == "cargo" && !update {
            return self.fake.run(cwd, program, args, env);
        }
        sh::run_with_env(cwd, program, args, env)
    }
}

fn put(f: &Fixture, path: &str, text: &str) {
    let at = f.root().join(path);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

fn read(f: &Fixture, path: &str) -> String {
    std::fs::read_to_string(f.root().join(path)).unwrap()
}

/// Everything in the tree of `f` committed on `dev` and pushed.
fn land(f: &Fixture) {
    f.git(&["add", "."]);
    f.git(&["commit", "--quiet", "-m", "feat: the rest of it"]);
    f.git(&["push", "--quiet", "origin", "dev"]);
}

fn patch(
    f: &Fixture,
    runner: &dyn Runner,
    dry: bool,
) -> Result<Result<Released, Plan>, ReleaseError> {
    let tip = f.git(&["rev-parse", "dev"]);
    let forge = Recorder::default();
    let p = published();
    release(
        &setup(runner, &client(&forge), &p, "dev"),
        f.root(),
        Level::Patch,
        Some(&green_run(&tip)),
        dry,
    )
}

fn lock_of(packages: &[(&str, &str)]) -> String {
    packages
        .iter()
        .fold("version = 3\n".to_string(), |lock, (name, rest)| {
            format!("{lock}\n[[package]]\nname = \"{name}\"\nversion = \"0.1.0\"\n{rest}")
        })
}

/// A lock naming a package of a registry this machine never fetched, kept beside its manifest.
const APART: &str = "version = 3\n\n[[package]]\nname = \"apart\"\nversion = \"0.1.0\"\ndependencies = [\n \"never-fetched\",\n]\n\n[[package]]\nname = \"never-fetched\"\nversion = \"9.9.9\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"0000000000000000000000000000000000000000000000000000000000000000\"\n";

/// The crate `x` at the root and a second cargo workspace under `mock/` whose `eng` takes it by
/// path, each with its lock, beside a recorded experiment with a lock of its own.
fn two_workspaces() -> Fixture {
    let f = Fixture::with_manifest(
        "Cargo.toml",
        "[package]\nname = \"x\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    put(&f, "rust-toolchain.toml", TOOLCHAIN);
    put(&f, "src/lib.rs", "pub fn x() {}\n");
    put(&f, "Cargo.lock", &lock_of(&[("x", "")]));
    put(
        &f,
        "mock/Cargo.toml",
        "[workspace]\nmembers = [\"eng\"]\nresolver = \"2\"\n",
    );
    put(
        &f,
        "mock/eng/Cargo.toml",
        "[package]\nname = \"eng\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nx = { path = \"../..\" }\n",
    );
    put(&f, "mock/eng/src/main.rs", "fn main() {\n    x::x();\n}\n");
    put(
        &f,
        "mock/Cargo.lock",
        &lock_of(&[("eng", "dependencies = [\n \"x\",\n]\n"), ("x", "")]),
    );
    put(
        &f,
        "notes/apart/Cargo.toml",
        "[package]\nname = \"apart\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n\n[dependencies]\nnever-fetched = \"9\"\n",
    );
    put(&f, "notes/apart/src/lib.rs", "");
    put(&f, "notes/apart/Cargo.lock", APART);
    land(&f);
    f
}

/// Everything a refused step may have touched, as text: the branches, what is checked out, what git
/// says of the tree, what the index holds with what is set on each entry, and every file on disk
/// whatever git says of it.
fn stood(f: &Fixture) -> String {
    let mut files = Vec::new();
    let mut dirs = vec![f.root().to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let at = entry.unwrap().path();
            let kind = std::fs::symlink_metadata(&at).unwrap().file_type();
            if kind.is_dir() {
                if at != f.root().join(".git") {
                    dirs.push(at);
                }
            } else if kind.is_symlink() {
                files.push(format!("{at:?} to {:?}", std::fs::read_link(&at).unwrap()));
            } else {
                let held = std::fs::read(&at).unwrap();
                files.push(format!("{at:?} {}", String::from_utf8_lossy(&held)));
            }
        }
    }
    files.sort();
    let said = [
        f.git(&["for-each-ref"]),
        f.git(&["rev-parse", "HEAD", "--symbolic-full-name", "HEAD"]),
        f.git(&["status", "--porcelain"]),
        f.git(&["ls-files", "-v", "--stage"]),
    ];
    format!("{}\n{}", said.join("\n"), files.join("\n"))
}

#[test]
fn a_trunk_of_two_cargo_workspaces_builds_locked_after_the_bump() {
    // Mutation: an update at the root alone leaves `mock/Cargo.lock` naming x at 0.1.0, and the
    // second build refuses; one over every lock fails on the experiment's.
    let f = two_workspaces();
    let done = patch(&f, &Updating::new(), false).unwrap().unwrap();
    let changed = f.git(&["show", "--name-only", "--format=", &done.bump_sha]);
    let mut changed: Vec<&str> = changed.lines().collect();
    changed.sort_unstable();
    assert_eq!(changed, [
        "CHANGELOG.md",
        "Cargo.lock",
        "Cargo.toml",
        "mock/Cargo.lock"
    ]);
    assert_eq!(read(&f, "notes/apart/Cargo.lock"), APART);

    let trunk = tempfile::tempdir().unwrap();
    let origin = f.origin().to_str().unwrap();
    let cloned = sh::run(trunk.path(), "git", &[
        "clone", "--quiet", "-b", "dev", origin, ".",
    ]);
    assert!(cloned.unwrap().ok());
    let target = trunk.path().join("target");
    for dir in [".", "mock"] {
        let built = sh::run_with_env(
            &trunk.path().join(dir),
            "cargo",
            &["build", "--locked", "--offline"],
            &[("CARGO_TARGET_DIR", target.to_str().unwrap())],
        )
        .unwrap();
        assert!(built.ok(), "{dir}: {}", built.log());
    }
}

#[test]
fn a_lock_whose_update_fails_refuses_the_bump_and_leaves_the_tree_as_it_was() {
    // Mutation: the answer dropped commits the lock at the old version beside the new manifest; a
    // refusal without the tree put back leaves the manifest and the root's lock moved.
    let f = two_workspaces();
    let before = stood(&f);
    let said = patch(&f, &Updating::failing(Some("mock")), false)
        .unwrap_err()
        .to_string();
    assert!(
        said.contains("mock/Cargo.lock") && said.contains(SAID),
        "{said}"
    );
    assert_eq!(stood(&f), before);
    assert!(!f.root().join("CHANGELOG.md").exists());
}

#[test]
fn a_root_lock_whose_update_fails_refuses_the_bump() {
    // Mutation: the answer of the root's update dropped, as it was, commits the old lock.
    let f = two_workspaces();
    let before = stood(&f);
    let root = f.root().file_name().unwrap().to_str().unwrap().to_string();
    let runner = Updating::failing(Some(Box::leak(root.into_boxed_str())));
    let said = patch(&f, &runner, false).unwrap_err().to_string();
    assert!(said.contains("Cargo.lock") && said.contains(SAID), "{said}");
    assert_eq!(stood(&f), before);
}

#[test]
fn a_lock_the_root_ignores_moves_and_is_not_committed_and_goes_back_with_a_refusal() {
    // Mutation: the lock named on the commit is refused by git, which ignores it; one left where
    // it was refuses the publish under `--locked`; and one not looked at stays moved.
    let f = two_workspaces();
    f.git(&["rm", "--quiet", "--cached", "Cargo.lock"]);
    put(&f, ".gitignore", "/Cargo.lock\n");
    land(&f);
    let was = read(&f, "Cargo.lock");
    let before = stood(&f);
    patch(&f, &Updating::failing(Some("mock")), false).unwrap_err();
    assert_eq!(stood(&f), before);
    assert_eq!(read(&f, "Cargo.lock"), was);

    let done = patch(&f, &Updating::new(), false).unwrap().unwrap();
    let changed = f.git(&["show", "--name-only", "--format=", &done.bump_sha]);
    assert!(!changed.lines().any(|l| l == "Cargo.lock"), "{changed}");
    assert!(read(&f, "Cargo.lock").contains("version = \"0.1.1\""));
}

/// `hook` as the commit hook of `f`, whatever hooks this machine runs for every repository.
fn commit_hook(f: &Fixture, hook: &str) {
    use std::os::unix::fs::PermissionsExt;
    let dir = f.root().join(".git/hooks");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("pre-commit"), hook).unwrap();
    std::fs::set_permissions(
        dir.join("pre-commit"),
        std::fs::Permissions::from_mode(0o755),
    )
    .unwrap();
    f.git(&["config", "core.hooksPath", dir.to_str().unwrap()]);
}

/// A commit hook that refuses `made/version.md` where it is behind the manifest, and says so.
const HOLDS_IT_FRESH: &str = "#!/bin/sh\ngrep -qxF \"$(grep '^version' Cargo.toml)\" made/version.md && exit 0\necho 'made/version.md is behind its source' >&2\nexit 1\n";

/// What makes `made/version.md`, a new file beside it, and one git ignores.
const MAKE: &str = "set -e\ngrep '^version' Cargo.toml > made/version.md\necho \"$PREV_VERSION $NEW_VERSION $CRATE_NAME $DRY_RUN\" > made/moved.md\necho \"$CRATE_ROOT $WORKSPACE_ROOT\" > ignored.txt\n";

/// The fixture crate with a file made from its manifest, a commit hook that refuses it stale, and
/// `release.toml` holding `declared`.
fn generated(declared: &str) -> Fixture {
    let f = Fixture::new();
    put(&f, "make.sh", MAKE);
    put(&f, "made/version.md", "version = \"0.1.0\"\n");
    put(&f, ".gitignore", "ignored.txt\n");
    put(&f, "release.toml", declared);
    commit_hook(&f, HOLDS_IT_FRESH);
    land(&f);
    f
}

#[test]
fn a_file_made_from_the_manifest_is_made_again_before_the_commit_the_hook_judges() {
    // Mutation: no command run, or one run after the commit, and the hook refuses the bump; the
    // files it changed left out of the commit leave the new one in the tree.
    let f = generated("pre-release-hook = [\"sh\", \"make.sh\"]\n");
    let done = patch(&f, &Updating::new(), false).unwrap().unwrap();
    let changed = f.git(&["show", "--name-only", "--format=", &done.bump_sha]);
    let changed: Vec<&str> = changed.lines().collect();
    assert!(changed.contains(&"made/version.md"), "{changed:?}");
    assert!(changed.contains(&"made/moved.md"), "{changed:?}");
    assert_eq!(
        f.git(&["show", "v0.1.1:made/version.md"]),
        "version = \"0.1.1\""
    );
    // the variables cargo-release hands its own command
    assert_eq!(
        f.git(&["show", "v0.1.1:made/moved.md"]),
        "0.1.0 0.1.1 x false"
    );
    let root = f.root().to_str().unwrap();
    assert_eq!(read(&f, "ignored.txt"), format!("{root} {root}\n"));
    assert!(git::is_clean(f.root()).unwrap());
}

#[test]
fn a_commit_the_repositorys_hook_refuses_leaves_the_tree_as_it_was_and_says_what_it_said() {
    // Mutation: the refusal returned with nothing put back leaves the manifest and the changelog
    // changed and staged, and the check refuses the next run over them.
    let f = generated("");
    let before = stood(&f);
    let said = patch(&f, &Updating::new(), false).unwrap_err().to_string();
    assert!(
        said.contains("made/version.md is behind its source"),
        "{said}"
    );
    assert_eq!(stood(&f), before);
    // the cause settled, the same run goes through
    put(
        &f,
        "release.toml",
        "pre-release-hook = [\"sh\", \"make.sh\"]\n",
    );
    land(&f);
    patch(&f, &Updating::new(), false).unwrap().unwrap();
}

#[test]
fn a_command_that_does_not_read_as_one_refuses_the_plan() {
    // Mutation: a key of another shape, an empty command or a placeholder nothing fills, passed
    // over or handed on, releases with the setting doing nothing or the wrong thing.
    for (declared, why) in [
        ("pre-release-hook = true\n", "neither"),
        ("pre-release-hook = [\"sh\", 1]\n", "neither"),
        ("pre-release-hook = []\n", "names no program"),
        ("pre-release-hook = \"\"\n", "names no program"),
        (
            "pre-release-hook = [\"sh\", \"{{version}}\"]\n",
            "{{version}}",
        ),
    ] {
        let said = patch(&generated(declared), &Updating::new(), true)
            .unwrap_err()
            .to_string();
        assert!(
            said.contains(why) && said.contains("pre-release-hook"),
            "{declared}: {said}"
        );
    }
}

#[test]
fn the_plan_names_the_locks_that_move_and_the_commands_that_run() {
    // Mutation: a plan that keeps them to itself says nothing of a file the bump will commit.
    let f = two_workspaces();
    put(&f, "release.toml", "pre-release-hook = \"make-it\"\n");
    land(&f);
    let printed = patch(&f, &Updating::new(), true)
        .unwrap()
        .unwrap_err()
        .to_string();
    assert!(
        printed.contains(
            "lock files moving with the version:\n  Cargo.lock\n  mock/Cargo.lock\n\
             run before the bump is committed:\n  `make-it` in .\n"
        ),
        "{printed}"
    );
    let bare = patch(&Fixture::new(), &Updating::new(), true)
        .unwrap()
        .unwrap_err()
        .to_string();
    assert!(
        !bare.contains("lock files") && !bare.contains("run before"),
        "{bare}"
    );
}

/// The fixture crate whose command is `script`, run by `sh`, which refuses the bump where it does
/// not end well.
fn commanded(script: &str) -> Fixture {
    let f = generated("pre-release-hook = [\"sh\", \"broken.sh\"]\n");
    put(&f, "broken.sh", script);
    put(&f, "local.conf", "shared\n");
    land(&f);
    f
}

fn refused(f: &Fixture) -> String {
    patch(f, &Updating::new(), false).unwrap_err().to_string()
}

#[test]
fn a_file_git_ignored_before_the_step_is_never_committed() {
    // Mutation: every file new after the command committed with the bump publishes what the rules
    // it rewrote were hiding.
    let f = commanded("sh make.sh\n: > .gitignore\necho new > made/new.md\n");
    put(&f, "ignored.txt", "a token\n");
    let done = patch(&f, &Updating::new(), false).unwrap().unwrap();
    let held = f.git(&["show", "--name-only", "--format=", &done.bump_sha]);
    let held: Vec<&str> = held.lines().collect();
    assert!(
        held.contains(&"made/new.md") && held.contains(&".gitignore"),
        "{held:?}"
    );
    assert!(!held.contains(&"ignored.txt"), "{held:?}");
}

#[test]
fn what_a_command_moves_or_removes_through_git_is_committed_as_changed() {
    // Mutation: a path the command took out of the index named on `git add` matches nothing, and
    // a bump that is right is refused.
    let f = commanded(
        "sh make.sh\ngit rm -q --cached make.sh\nrm make.sh\ngit mv local.conf moved.conf\n",
    );
    let done = patch(&f, &Updating::new(), false).unwrap().unwrap();
    let held = f.git(&["show", "--no-renames", "--name-status", "--format=", &done.bump_sha]);
    for line in ["D\tmake.sh", "D\tlocal.conf", "A\tmoved.conf"] {
        assert!(held.lines().any(|l| l == line), "{line}: {held}");
    }
    assert!(git::is_clean(f.root()).unwrap());
}

#[test]
fn a_command_that_cannot_be_started_refuses_the_bump() {
    // Mutation: a program that is not there read as one with nothing to do.
    let f = generated("pre-release-hook = \"homma-no-such-program-xyz\"\n");
    let before = stood(&f);
    let said = refused(&f);
    assert!(said.contains("homma-no-such-program-xyz"), "{said}");
    assert_eq!(stood(&f), before);
}

#[test]
fn the_roots_command_runs_and_then_each_bumped_packages_in_its_own_directory() {
    // Mutation: one command run of several, or each in the root, or the ones of packages that
    // never publish or of a root that is none passed over, as the lines that move are.
    let f = Fixture::with_manifest(
        "Cargo.toml",
        "[workspace]\nmembers = [\"in\", \"apart\"]\n\n[workspace.package]\nversion = \"0.1.0\"\n",
    );
    let said = "pre-release-hook = [\"sh\", \"-c\", \"echo $CRATE_NAME > made\"]\n";
    for (dir, version) in [
        ("in", "version.workspace = true\npublish = false"),
        ("apart", "version = \"3.0.0\""),
    ] {
        put(
            &f,
            &format!("{dir}/Cargo.toml"),
            &format!("[package]\nname = \"{dir}\"\n{version}\n"),
        );
        put(&f, &format!("{dir}/release.toml"), said);
    }
    put(&f, "release.toml", said);
    land(&f);
    let plan = plan::plan(
        f.root(),
        "x",
        homma_api::Markers::defaults(),
        "dev",
        Level::Patch,
        "d",
    )
    .unwrap();
    let dirs: Vec<&str> = plan.hooks.iter().map(|h| h.dir.as_str()).collect();
    assert_eq!(dirs, [".", "in"]);
    let runner = Updating::new();
    let forge = Recorder::default();
    let p = published();
    let w = client(&forge);
    step_bump(&setup(&runner, &w, &p, "dev"), f.root(), &plan, None).unwrap();
    // the repository is `x` where the workspace names it
    assert_eq!(f.git(&["show", "dev:made"]), "x");
    assert_eq!(f.git(&["show", "dev:in/made"]), "in");
    assert!(!f.root().join("apart/made").exists());
}

#[test]
fn a_nutshell_repositorys_command_is_read() {
    // Mutation: the packages read off cargo's manifests alone leave such a repository's out.
    let f = Fixture::with_manifest(
        "nut.toml",
        "[package]\nname = \"lib\"\nversion = \"0.1.0\"\n",
    );
    put(&f, "release.toml", "pre-release-hook = \"make-it\"\n");
    land(&f);
    let hooks = crate::release::pre_release::planned(
        f.root(),
        "x",
        homma_api::RepoKind::Nut,
        &crate::release::workspace::Layout::Single,
    )
    .unwrap();
    assert_eq!(hooks.len(), 1);
    assert_eq!(
        (hooks[0].dir.as_str(), hooks[0].package.as_str()),
        (".", "lib")
    );
}

#[test]
fn a_run_whose_version_does_not_move_moves_no_lock_and_runs_no_command() {
    // Mutation: both planned whatever the version does.
    let f = two_workspaces();
    put(&f, "release.toml", "pre-release-hook = \"make-it\"\n");
    put(
        &f,
        "Cargo.toml",
        "[package]\nname = \"x\"\nversion = \"0.1.1\"\nedition = \"2021\"\n",
    );
    land(&f);
    let plan = patch(&f, &Updating::new(), true).unwrap().unwrap_err();
    assert_eq!(plan.current, plan.next);
    assert!(plan.locks.is_empty() && plan.hooks.is_empty(), "{plan}");
}

#[test]
fn a_lock_is_moved_with_nothing_fetched() {
    // Mutation: an update that may fetch moves versions nobody asked for.
    let f = Fixture::new();
    put(&f, "Cargo.lock", &lock_of(&[("x", "")]));
    land(&f);
    let tip = f.git(&["rev-parse", "dev"]);
    let runner = Fake(RefCell::new(Vec::new()));
    let forge = Recorder::default();
    let p = published();
    let w = client(&forge);
    release(
        &setup(&runner, &w, &p, "dev"),
        f.root(),
        Level::Patch,
        Some(&green_run(&tip)),
        false,
    )
    .unwrap()
    .unwrap();
    let ran = runner.0.borrow();
    assert!(
        ran.iter()
            .any(|l| l == "cargo update --workspace --offline"),
        "{ran:?}"
    );
}

#[path = "run_bump_refusal_tests.rs"]
mod refusal;
