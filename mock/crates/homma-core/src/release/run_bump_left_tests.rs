//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What a command leaves of the bump that refuses it, and what a refused bump puts back beside the
//! bytes of a file.

use std::os::unix::fs::PermissionsExt;

use super::again::{empty_crate, fork, refused_over_a_link, stepped};
use super::*;

/// The fixture crate whose command is `script`, with the plan of its bump, made while nothing in
/// the tree was changed.
pub(super) fn planned(script: &str) -> (Fixture, Plan) {
    let f = commanded(script);
    let plan = patch(&f, &Updating::new(), true).unwrap().unwrap_err();
    (f, plan)
}

pub(super) fn mode(f: &Fixture, path: &str) -> u32 {
    let at = std::fs::metadata(f.root().join(path)).unwrap();
    at.permissions().mode() & 0o777
}

pub(super) fn set_mode(f: &Fixture, path: &str, mode: u32) {
    let at = f.root().join(path);
    std::fs::set_permissions(at, std::fs::Permissions::from_mode(mode)).unwrap();
}

#[test]
fn a_file_that_was_there_has_its_mode_again_after_a_refusal() {
    // Mutation: the bytes held alone give a file only its owner may read to everyone, and a script
    // back as one that does not run, with nothing said.
    let (f, plan) = planned(
        "rm token\necho theirs > run.sh\nchmod 600 run.sh\nchmod 644 same\nrm local.conf\nexit 3\n",
    );
    f.git(&["update-index", "--skip-worktree", "local.conf"]);
    let modes = [("token", 0o600), ("run.sh", 0o755), ("same", 0o640), ("local.conf", 0o600)];
    for (path, mode) in modes {
        put(&f, path, "mine\n");
        set_mode(&f, path, mode);
    }
    let before = stood(&f);
    let said = stepped(&f, &plan, &[]).unwrap_err().to_string();
    assert!(!said.contains("not all of the tree"), "{said}");
    for (path, was) in modes {
        assert_eq!(mode(&f, path), was, "{path}");
    }
    assert_eq!(stood(&f), before);
}

#[test]
fn an_entry_that_is_only_meant_to_be_added_is_one_after_the_step() {
    // Mutation: the index brought back as a tree alone, which holds no such entry, loses it after a
    // refusal and after a bump that goes through alike.
    for (script, goes) in [("exit 3\n", false), ("sh make.sh\n", true)] {
        let (f, plan) = planned(script);
        put(&f, "meant.rs", "// meant");
        f.git(&["add", "--intent-to-add", "meant.rs"]);
        let before = stood(&f);
        let done = stepped(&f, &plan, &[]);
        assert_eq!(done.is_ok(), goes);
        if let Err(said) = done {
            assert!(!said.to_string().contains("not all of the tree"), "{said}");
            assert_eq!(stood(&f), before);
        }
        let entries = git::status_entries(f.root(), &[]).unwrap();
        assert!(
            entries.iter().any(|e| e.xy == " A" && e.path == "meant.rs"),
            "{entries:?}"
        );
    }
}

/// `f` with a branch `side` whose one commit writes `one.md`, and `lib.rs` where `at_odds`, which the
/// tip of `dev` writes another way.
pub(super) fn with_a_side(f: &Fixture, at_odds: bool) {
    f.git(&["switch", "--quiet", "-c", "side", "HEAD^"]);
    put(f, "one.md", "one\n");
    if at_odds {
        put(f, "lib.rs", "// theirs");
    }
    f.git(&["add", "."]);
    f.git(&["commit", "--quiet", "-m", "docs: one"]);
    f.git(&["switch", "--quiet", "dev"]);
    put(f, "lib.rs", "// ours");
    land(f);
}

#[test]
fn what_a_command_begins_and_does_not_end_refuses_the_bump_and_is_forgotten() {
    // Mutation: the index and the files put back and git left with a merge under way, which nothing
    // says and the next commit ends; or a command that ends well over one handed on to a commit
    // that fails for it, in words that name no command.
    for (begins, what) in [
        ("git merge -q --no-commit --no-ff side", "merge"),
        ("git cherry-pick side", "cherry-pick"),
    ] {
        for at_odds in [false, true] {
            if what == "cherry-pick" && !at_odds {
                continue; // one that goes through is a commit
            }
            for end in ["exit 3", "exit 0"] {
                let f = commanded(&format!("{begins} >&2\n{end}\n"));
                with_a_side(&f, at_odds);
                let before = stood(&f);
                let said = refused(&f);
                let named = format!("ended well and the bump is refused: a {what} is under way");
                assert_eq!(said.contains(&named), end == "exit 0", "{begins}: {said}");
                assert!(!said.contains("not all of the tree"), "{begins}: {said}");
                assert_eq!(git::under_way(f.root()), None, "{begins}");
                assert_eq!(stood(&f), before, "{begins}, {at_odds}");
            }
        }
    }
}

#[test]
fn a_line_that_names_the_version_put_back_refuses_the_bump() {
    // Mutation: the manifest, the locks and the changelog alone read again release a readme that
    // names the version before.
    let f = commanded("git show HEAD:README.md > README.md\n");
    put(&f, "README.md", "# x\n\nx = \"0.1.0\"\n");
    land(&f);
    let before = stood(&f);
    let said = refused(&f);
    assert!(
        said.contains("ended well")
            && said.contains("README.md:3 names x at 0.1.0, the version moved from"),
        "{said}"
    );
    assert_eq!(stood(&f), before);
    // one the package's own file declares, gone
    let f = commanded("rm page.md\n");
    put(&f, "page.md", "x 0.1.0\n");
    put(
        &f,
        "release.toml",
        "pre-release-hook = [\"sh\", \"broken.sh\"]\nversion-lines = [{ file = \"page.md\", line = \"{package} {version}\" }]\n",
    );
    land(&f);
    let said = refused(&f);
    assert!(
        said.contains("ended well") && said.contains("page.md"),
        "{said}"
    );
    // one written on purpose reads the same, and is told by what it is and not as a line put back
    let f = commanded("sh make.sh\nprintf 'to move from x = \"0.1.0\", read on\\n' >> README.md\n");
    put(&f, "README.md", "x = \"0.1.0\"\n");
    land(&f);
    let said = refused(&f);
    assert!(
        said.contains("README.md:2 names x at 0.1.0, the version moved from")
            && !said.contains("again"),
        "{said}"
    );
    // the control: a command that writes the file again at the new version is as good as the step
    let f = commanded("sh make.sh\nprintf '# x, again\\n\\n\\nx = \"0.1.1\"\\n' > README.md\n");
    put(&f, "README.md", "x = \"0.1.0\"\n");
    land(&f);
    let done = patch(&f, &Updating::new(), false).unwrap().unwrap();
    let held = f.git(&["show", &format!("{}:README.md", done.bump_sha)]);
    assert!(held.starts_with("# x, again"), "{held}");
}

/// Two workspaces whose command is `script`.
fn two_commanded(script: &str) -> Fixture {
    let f = two_workspaces();
    put(&f, "undo.sh", script);
    put(
        &f,
        "release.toml",
        "pre-release-hook = [\"sh\", \"undo.sh\"]\n",
    );
    f
}

#[test]
fn a_lock_a_command_left_with_no_package_refuses_the_bump() {
    // Mutation: a lock that names nothing taken for one with nothing at the old version.
    for left in [": > mock/Cargo.lock", "echo '[[package' > mock/Cargo.lock"] {
        let f = two_commanded(&format!("{left}\n"));
        land(&f);
        let before = stood(&f);
        let said = refused(&f);
        assert!(
            said.contains("mock/Cargo.lock holds no package any more"),
            "{left}: {said}"
        );
        assert_eq!(stood(&f), before, "{left}");
    }
}

#[test]
fn a_lock_that_was_behind_and_is_put_back_refuses_though_it_names_a_copy() {
    // Mutation: a copy in the updated lock excuses its name whatever became of the package beside it.
    let f = two_commanded("git show HEAD:fork/Cargo.lock > fork/Cargo.lock\n");
    empty_crate(&f, "copy", "x", "version = \"0.1.0\"");
    fork(&f, &[("x", "../copy")]);
    // the manifest takes both, and its lock was made when it took the copy alone
    let manifest = read(&f, "fork/Cargo.toml");
    put(
        &f,
        "fork/Cargo.toml",
        &format!("{manifest}real = {{ package = \"x\", path = \"..\" }}\n"),
    );
    land(&f);
    let before = stood(&f);
    let said = refused(&f);
    assert!(
        said.contains("fork/Cargo.lock does not name x at 0.1.1, which its workspace takes"),
        "{said}"
    );
    assert_eq!(stood(&f), before);
}

#[test]
fn a_lock_that_names_the_package_otherwise_than_its_workspace_takes_it_refuses() {
    // Mutation: a lock asked about at the version moved from alone releases one with the package
    // taken out, or at a version nobody has, whose `--locked` build refuses.
    let apart = "echo '[package' >> mock/Cargo.toml\n";
    let back = "git show HEAD:mock/Cargo.lock > mock/Cargo.lock\n";
    let to = |version: &str| {
        format!(
            "sed 's/^version = \"0.1.1\"/version = \"{version}\"/' mock/Cargo.lock > made\nmv made mock/Cargo.lock\n"
        )
    };
    for (script, why) in [
        (to("0.1.5"), Some("names x at 0.1.5, which its update moves")),
        (
            "printf 'version = 3\\n\\n[[package]]\\nname = \"eng\"\\nversion = \"0.1.0\"\\n' > mock/Cargo.lock\n".to_string(),
            Some("does not name x at 0.1.1, which its workspace takes"),
        ),
        // a package the bump does not move, as the workspace takes it by path no less
        (
            "sed '/^name = \"eng\"/{n;s/0.1.0/0.0.7/;}' mock/Cargo.lock > made\nmv made mock/Cargo.lock\n".to_string(),
            Some("names eng at 0.0.7, which its update moves"),
        ),
        // an update that cannot be made says nothing of the lock, but for one that was put back
        (format!("{back}{apart}"), Some("names x at 0.1.0, ")),
        (format!("echo '# again' >> mock/Cargo.lock\n{apart}"), None),
    ] {
        let f = two_commanded(&script);
        land(&f);
        let before = stood(&f);
        match why {
            Some(why) => {
                let said = refused(&f);
                assert!(
                    said.contains(&format!("mock/Cargo.lock {why}")),
                    "{script}: {said}"
                );
                assert_eq!(stood(&f), before, "{script}");
            },
            None => {
                patch(&f, &Updating::new(), false).unwrap().unwrap();
            },
        }
    }
}

#[test]
fn a_changelog_that_leads_nowhere_a_file_can_be_is_named_before_a_write() {
    // Mutation: the machine's own words alone, which name no file.
    refused_over_a_link(
        "CHANGELOG.md",
        "nowhere/notes.md",
        "that is not there",
        |_| {},
    );
    refused_over_a_link("CHANGELOG.md", "docs", "leads to a directory", |_| {});
    refused_over_a_link(
        "CHANGELOG.md",
        "docs/again",
        "where it leads cannot be read",
        |f| {
            std::os::unix::fs::symlink("../CHANGELOG.md", f.root().join("docs/again")).unwrap();
            land(f);
        },
    );
}

#[test]
fn a_link_git_ignores_is_named_though_the_file_it_leads_to_is_tracked() {
    // Mutation: the file at the end alone asked about, and the link's name fails the commit.
    refused_over_a_link("CHANGELOG.md", "docs/page.md", "ignores", |f| {
        f.git(&["rm", "--quiet", "--cached", "CHANGELOG.md"]);
        put(f, ".gitignore", "ignored.txt\n/CHANGELOG.md\n");
        land(f);
    });
}

#[test]
fn the_command_of_a_root_that_never_publishes_runs() {
    // Mutation: the root's command read of the packages a registry is sent.
    let f = Fixture::with_manifest(
        "Cargo.toml",
        "[package]\nname = \"x\"\nversion = \"0.1.0\"\npublish = false\n",
    );
    let said = "pre-release-hook = [\"sh\", \"-c\", \"echo $CRATE_NAME > made\"]\n";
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
    assert!(plan.publishes.is_empty(), "{plan}");
    let bump = stepped(&f, &plan, &[]).unwrap();
    assert_eq!(f.git(&["show", &format!("{bump}:made")]), "x");
}

#[test]
fn a_fixture_is_its_own_repository_whatever_the_tests_were_started_from() {
    // Mutation: a git that inherits the variables of a hook writes the fixture's settings and its
    // commits into the repository the hook is of.
    let Some(own) = homma_fixture::own_process() else {
        return;
    };
    let other = tempfile::tempdir().unwrap();
    crate::testing::init_repo(other.path());
    let config = other.path().join(".git/config");
    let before = std::fs::read_to_string(&config).unwrap();
    for (key, value) in crate::testing::a_hook_s_variables(other.path()) {
        // SAFETY: this test's own process, and the test has started no thread.
        unsafe { own.set_var(key, value) };
    }
    let f = Fixture::new();
    assert_eq!(std::fs::read_to_string(&config).unwrap(), before);
    assert_eq!(f.git(&["log", "-1", "--format=%s"]), "feat: the thing");
}
