//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! A bump whose staged files are edited again, one written through a link, what its command
//! inherits, and what a command that ends well may leave of it.

use super::*;

#[test]
fn a_commit_hook_that_edits_what_is_staged_and_refuses_leaves_the_tree_as_it_was() {
    // Mutation: an index set by a merge that refuses an entry edited since leaves the whole bump
    // staged, and the next run is refused over the tree.
    for edit in ["echo '# formatted' >> Cargo.toml", "echo formatted >> CHANGELOG.md"] {
        let f = generated("");
        commit_hook(
            &f,
            &format!("#!/bin/sh\n{edit}\necho 'not as it is formatted' >&2\nexit 1\n"),
        );
        let before = stood(&f);
        let said = refused(&f);
        assert!(said.contains("not as it is formatted"), "{said}");
        assert!(!said.contains("not all of the tree"), "{said}");
        assert_eq!(stood(&f), before, "{edit}");
    }
}

#[test]
fn a_command_that_edits_what_it_staged_is_put_back_where_it_fails() {
    // Mutation: as above, by the command: the file is left holding what was staged, and staged.
    let f = commanded("echo one > lib.rs\ngit add lib.rs\necho two > lib.rs\nexit 3\n");
    let before = stood(&f);
    let said = refused(&f);
    assert!(!said.contains("not all of the tree"), "{said}");
    assert_eq!(stood(&f), before);
}

#[test]
fn a_command_that_edits_what_it_staged_has_the_file_as_it_is_committed() {
    // Mutation: a bump that is right refused over what its command staged on the way.
    let f = commanded("sh make.sh\necho one > lib.rs\ngit add lib.rs\necho two > lib.rs\n");
    let done = patch(&f, &Updating::new(), false).unwrap().unwrap();
    assert_eq!(
        f.git(&["show", &format!("{}:lib.rs", done.bump_sha)]),
        "two"
    );
    assert!(git::is_clean(f.root()).unwrap());
}

/// The bump of `plan` made on `f` as it is, by a run whose manifest names a token in each of
/// `secrets`.
pub(super) fn stepped(
    f: &Fixture,
    plan: &Plan,
    secrets: &[String],
) -> Result<String, ReleaseError> {
    let runner = Updating::new();
    let forge = Recorder::default();
    let p = published();
    let writes = client(&forge);
    let s = Setup {
        secrets,
        ..setup(&runner, &writes, &p, "dev")
    };
    step_bump(&s, f.root(), plan, None)
}

/// The fixture crate whose `name` is a tracked link to `to`, and whose command is `script`.
fn linked(name: &str, to: &str, script: &str) -> Fixture {
    let f = commanded(script);
    let at = f.root().join(name);
    let _ = std::fs::remove_file(&at);
    std::os::unix::fs::symlink(to, at).unwrap();
    put(&f, "docs/page.md", "x = \"0.1.0\"\n");
    land(&f);
    f
}

/// Refused before a write, whether its command would fail or not, over `name` and for `why`.
pub(super) fn refused_over_a_link(name: &str, to: &str, why: &str, prepare: impl Fn(&Fixture)) {
    for script in ["exit 3\n", "sh make.sh\n"] {
        let f = linked(name, to, script);
        prepare(&f);
        let before = stood(&f);
        let said = refused(&f);
        assert!(said.contains(name) && said.contains(why), "{to}: {said}");
        assert!(said.contains("nothing was written"), "{to}: {said}");
        assert_eq!(stood(&f), before, "{to}");
    }
}

#[test]
fn a_file_written_through_a_link_to_one_git_ignores_refuses_before_a_write() {
    // Mutation: the name alone asked about writes the block where no commit holds it, and the
    // release goes out without it.
    refused_over_a_link("CHANGELOG.md", "ignored.txt", "ignores", |f| {
        put(f, "ignored.txt", "# Changelog\n")
    });
    // one that is not there yet is made by the write
    refused_over_a_link("CHANGELOG.md", "ignored.txt", "ignores", |_| {});
    // and a file of the version lines is written the same way
    refused_over_a_link("README.md", "ignored.txt", "ignores", |f| {
        put(f, "ignored.txt", "x = \"0.1.0\"\n")
    });
}

#[test]
fn a_file_written_through_a_link_to_one_git_passes_over_refuses_before_a_write() {
    // Mutation: as above, for a file whose owner has an edit in it that git lists nowhere.
    for flag in ["--skip-worktree", "--assume-unchanged"] {
        refused_over_a_link("CHANGELOG.md", "docs/page.md", "pass over", |f| {
            f.git(&["update-index", flag, "docs/page.md"]);
            put(f, "docs/page.md", "mine\n");
        });
    }
}

#[test]
fn a_file_written_through_a_link_to_where_git_commits_nothing_refuses_before_a_write() {
    // Mutation: a file outside the repository, or in one of its own inside it, or in git's own
    // directory, written with nothing said.
    let apart = tempfile::tempdir().unwrap();
    let outside = apart.path().join("notes.md");
    std::fs::write(&outside, "mine\n").unwrap();
    refused_over_a_link(
        "CHANGELOG.md",
        outside.to_str().unwrap(),
        "out of the repository",
        |_| {},
    );
    assert_eq!(std::fs::read_to_string(&outside).unwrap(), "mine\n");
    refused_over_a_link("CHANGELOG.md", ".git/notes.md", "git's own", |f| {
        put(f, ".git/notes.md", "mine\n")
    });
    refused_over_a_link("CHANGELOG.md", "inner/notes.md", "of its own", |f| {
        put(f, "inner/notes.md", "mine\n");
        crate::testing::init_repo(&f.root().join("inner"));
        // listed as new, it would stop the run before the step
        put(f, ".git/info/exclude", "inner/\n");
    });
}

#[test]
fn a_file_written_through_links_to_one_not_there_yet_is_committed_where_it_lies() {
    // Mutation: every link that names nothing refused, or read as a file that is there.
    let f = linked("CHANGELOG.md", "docs/again", "sh make.sh\n");
    std::os::unix::fs::symlink("CHANGES.md", f.root().join("docs/again")).unwrap();
    land(&f);
    let done = patch(&f, &Updating::new(), false).unwrap().unwrap();
    let held = f.git(&["show", &format!("{}:docs/CHANGES.md", done.bump_sha)]);
    assert!(held.contains("## 0.1.1"), "{held}");
    assert!(git::is_clean(f.root()).unwrap());
}

/// What the command below prints for a variable it was not handed.
const NOT_HANDED: &str = "none";

#[test]
fn the_command_inherits_neither_gits_variables_nor_a_credential_of_the_run() {
    // Mutation: homma's environment handed on whole has a git the command starts answer for the
    // repository of whichever hook the run was started from, and gives a token the publish needs
    // to a command that makes a page.
    let Some(own) = homma_fixture::own_process() else {
        return;
    };
    let lost = [
        "GIT_DIR",
        "GIT_INDEX_FILE",
        "CARGO_REGISTRY_TOKEN",
        "JSR_AUTH_TOKEN",
        "NPM_CONFIG_USERCONFIG",
        "GH_TOKEN",
        "GITHUB_TOKEN",
        "GH_ENTERPRISE_TOKEN",
        "GITHUB_ENTERPRISE_TOKEN",
        "NAMED_BY_THE_MANIFEST",
    ];
    let script: String = lost
        .iter()
        .chain(&["HANDED_ON"])
        .map(|var| format!("echo \"{var} ${{{var}-{NOT_HANDED}}}\"\n"))
        .collect();
    let f = commanded(&format!(
        "sh make.sh\n{{\n{script}git rev-parse --show-toplevel\n}} > made/handed.md\n"
    ));
    let plan = patch(&f, &Updating::new(), true).unwrap().unwrap_err();
    let other = tempfile::tempdir().unwrap();
    crate::testing::init_repo(other.path());
    let git_dir = other.path().join(".git");
    for var in lost.iter().chain(&["HANDED_ON"]) {
        let value = match *var {
            "GIT_DIR" => git_dir.clone(),
            "GIT_INDEX_FILE" => git_dir.join("index"),
            _ => "handed".into(),
        };
        // SAFETY: this test's own process, and the test has started no thread.
        unsafe { own.set_var(var, value) };
    }
    stepped(&f, &plan, &["NAMED_BY_THE_MANIFEST".to_string()]).unwrap();
    let handed = read(&f, "made/handed.md");
    for var in lost {
        assert!(
            handed.lines().any(|l| l == format!("{var} {NOT_HANDED}")),
            "{var}: {handed}"
        );
    }
    // the rest of the environment is the command's as it was
    assert!(handed.contains("HANDED_ON handed"), "{handed}");
    let root = f.root().canonicalize().unwrap();
    assert!(handed.contains(root.to_str().unwrap()), "{handed}");
}

#[test]
fn a_command_that_ends_well_and_undoes_the_bump_refuses_it() {
    // Mutation: what the command left taken for the bump releases a version its own manifest does
    // not hold, or a trunk with no lock.
    for (script, why) in [
        ("git show HEAD:Cargo.toml > Cargo.toml", "0.1.0"),
        ("rm Cargo.toml", "Cargo.toml"),
        ("rm CHANGELOG.md", "CHANGELOG.md"),
        ("rm mock/Cargo.lock", "mock/Cargo.lock"),
        (
            "git show HEAD:mock/Cargo.lock > mock/Cargo.lock",
            "mock/Cargo.lock",
        ),
        ("rm Cargo.lock", "Cargo.lock"),
    ] {
        let f = two_workspaces();
        put(&f, "undo.sh", &format!("{script}\n"));
        put(
            &f,
            "release.toml",
            "pre-release-hook = [\"sh\", \"undo.sh\"]\n",
        );
        land(&f);
        let before = stood(&f);
        let said = refused(&f);
        assert!(
            said.contains("sh undo.sh") && said.contains("ended well") && said.contains(why),
            "{script}: {said}"
        );
        assert_eq!(stood(&f), before, "{script}");
    }
}

#[test]
fn a_lock_git_ignores_that_the_command_took_away_refuses_the_bump() {
    // Mutation: the locks the commit holds looked at alone let a publish run with none.
    let f = commanded("rm Cargo.lock\n");
    put(&f, ".gitignore", "ignored.txt\nCargo.lock\n");
    put(&f, "rust-toolchain.toml", TOOLCHAIN);
    put(&f, "src/lib.rs", "");
    land(&f);
    put(&f, "Cargo.lock", &lock_of(&[("x", "")]));
    let before = stood(&f);
    let said = refused(&f);
    assert!(
        said.contains("Cargo.lock") && said.contains("ended well"),
        "{said}"
    );
    assert_eq!(stood(&f), before);
}

#[test]
fn a_lock_the_command_made_again_is_taken() {
    // Mutation: a lock held to the bytes the step left refuses a command that updates it itself.
    let f = two_workspaces();
    put(&f, "again.sh", "echo '# made again' >> mock/Cargo.lock\n");
    put(
        &f,
        "release.toml",
        "pre-release-hook = [\"sh\", \"again.sh\"]\n",
    );
    land(&f);
    let done = patch(&f, &Updating::new(), false).unwrap().unwrap();
    let held = f.git(&["show", &format!("{}:mock/Cargo.lock", done.bump_sha)]);
    assert!(held.contains("# made again"), "{held}");
}

#[test]
fn a_command_that_commits_is_said_once_and_not_as_one_that_failed() {
    // Mutation: the refusal and the list of what is left each say it whole, and an exit of 0 is
    // reported as a failure.
    let f = commanded("sh make.sh\ngit commit -q --allow-empty -m 'chore: mine'\n");
    let said = refused(&f);
    let is = f.git(&["rev-parse", "HEAD"]);
    assert_eq!(said.matches(&is).count(), 1, "{said}");
    assert!(
        said.contains("ended well") && !said.contains("failed"),
        "{said}"
    );
}

/// A crate named `name` at 0.1.0 with nothing in it, at `dir`.
pub(super) fn empty_crate(f: &Fixture, dir: &str, name: &str, version: &str) {
    put(
        f,
        &format!("{dir}/Cargo.toml"),
        &format!("[package]\nname = \"{name}\"\n{version}\nedition = \"2021\"\n"),
    );
    put(f, &format!("{dir}/src/lib.rs"), "");
}

/// A cargo workspace of its own at `fork`, whose one package takes each of `deps`, a name and the
/// directory it lies in from there, with its lock.
pub(super) fn fork(f: &Fixture, deps: &[(&str, &str)]) {
    let taken: String = deps
        .iter()
        .map(|(name, at)| format!("{name} = {{ path = \"{at}\" }}\n"))
        .collect();
    put(
        f,
        "fork/Cargo.toml",
        &format!(
            "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n\n[dependencies]\n{taken}"
        ),
    );
    put(f, "fork/src/lib.rs", "");
    let named: String = deps
        .iter()
        .map(|(name, _)| format!(" \"{name}\",\n"))
        .collect();
    let app = format!("dependencies = [\n{named}]\n");
    let mut packages = vec![("app", app.as_str())];
    packages.extend(deps.iter().map(|(name, _)| (*name, "")));
    put(f, "fork/Cargo.lock", &lock_of(&packages));
}

#[test]
fn a_lock_that_names_a_copy_of_the_bumped_package_holds_no_command() {
    // Mutation: a lock read after the command alone has the copy, which the bump cannot move, taken
    // for the bump undone.
    let f = two_workspaces();
    empty_crate(&f, "copy", "x", "version = \"0.1.0\"");
    fork(&f, &[("x", "../copy")]);
    put(&f, "release.toml", "pre-release-hook = \"true\"\n");
    land(&f);
    let done = patch(&f, &Updating::new(), false).unwrap().unwrap();
    let held = |path: &str| f.git(&["show", &format!("{}:{path}", done.bump_sha)]);
    assert!(held("mock/Cargo.lock").contains("name = \"x\"\nversion = \"0.1.1\""));
    assert!(held("fork/Cargo.lock").contains("name = \"x\"\nversion = \"0.1.0\""));
}

#[test]
fn a_copy_in_a_lock_excuses_its_own_name_and_no_other() {
    // Mutation: a lock that names any copy passed over whole takes one the command put back.
    let f = Fixture::with_manifest(
        "Cargo.toml",
        "[package]\nname = \"x\"\nversion.workspace = true\nedition = \"2021\"\n\n[workspace]\nmembers = [\"y\"]\n\n[workspace.package]\nversion = \"0.1.0\"\n",
    );
    put(&f, "rust-toolchain.toml", TOOLCHAIN);
    put(&f, "src/lib.rs", "");
    empty_crate(&f, "y", "y", "version.workspace = true\npublish = false");
    put(&f, "Cargo.lock", &lock_of(&[("x", ""), ("y", "")]));
    empty_crate(&f, "copy", "x", "version = \"0.1.0\"");
    fork(&f, &[("x", "../copy"), ("y", "../y")]);
    put(
        &f,
        "undo.sh",
        "git show HEAD:fork/Cargo.lock > fork/Cargo.lock\n",
    );
    put(
        &f,
        "release.toml",
        "pre-release-hook = [\"sh\", \"undo.sh\"]\n",
    );
    land(&f);
    let before = stood(&f);
    let said = refused(&f);
    assert!(
        said.contains("fork/Cargo.lock names y at 0.1.0, which its update moves"),
        "{said}"
    );
    assert_eq!(stood(&f), before);
}

#[test]
fn a_lock_whose_workspace_the_command_gave_a_copy_is_taken() {
    // Mutation: a name the lock did not hold at the version before the command ran taken for the bump
    // undone, though the lock is what its workspace's own manifests make of it; or that lock left in
    // the form the asking gave it. The controls are the same lock where the workspace takes the
    // package itself, and where it takes none of the name.
    for (takes, goes) in [("s|\"[.][.]\"|\"../copy\"|", true), ("", false), ("/^x = /d", false)] {
        let f = two_workspaces();
        empty_crate(&f, "copy", "x", "version = \"0.1.0\"");
        fork(&f, &[("x", "..")]);
        put(
            &f,
            "again.sh",
            &format!(
                "sed '{takes}' fork/Cargo.toml > made.toml\nmv made.toml fork/Cargo.toml\ngit show HEAD:fork/Cargo.lock > fork/Cargo.lock\n"
            ),
        );
        put(
            &f,
            "release.toml",
            "pre-release-hook = [\"sh\", \"again.sh\"]\n",
        );
        land(&f);
        let before = stood(&f);
        if goes {
            let done = patch(&f, &Updating::new(), false).unwrap().unwrap();
            let held = |path: &str| f.git(&["show", &format!("{}:{path}", done.bump_sha)]);
            assert_eq!(
                held("fork/Cargo.lock"),
                f.git(&["show", &format!("{}~1:fork/Cargo.lock", done.bump_sha)])
            );
            assert!(held("fork/Cargo.toml").contains("../copy"));
        } else {
            let said = refused(&f);
            assert!(
                said.contains("fork/Cargo.lock names x at 0.1.0, which its update moves"),
                "{said}"
            );
            assert_eq!(stood(&f), before);
        }
    }
}
