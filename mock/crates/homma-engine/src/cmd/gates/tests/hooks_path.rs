//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The gate over the hooks path: which value counts as a surface of mockspace's, read off homma's
//! answer, and what the gate does where the answer lacks it.

use std::fs;
use std::path::Path;

use super::*;

/// Point a repo's `core.hooksPath` at the directory git-shook generates,
/// which is what `git shook install` writes and where its dispatcher runs
/// the entries a repository's manifests declare.
fn point_hooks_path_at_shook(repo: &Path) {
    std::process::Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(repo)
        .output()
        .unwrap();
    let common = std::process::Command::new("git")
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .current_dir(repo)
        .output()
        .unwrap();
    let common = String::from_utf8_lossy(&common.stdout).trim().to_string();
    std::process::Command::new("git")
        .args(["config", "core.hooksPath", &format!("{common}/shook/hooks")])
        .current_dir(repo)
        .output()
        .unwrap();
}

#[test]
fn gate_e2e_a_git_shook_hooks_path_is_not_a_mockspace_surface() {
    // A repository that never adopted mockspace and did adopt git-shook:
    // no mock/, no alias, and a hooks path pointing at git-shook's own
    // dispatcher directory. Counting that as mockspace's reads one surface
    // of three, which is drift, and refuses every commit in a repository
    // with nothing wrong with it and nothing `homma agent regen` can fix.
    let dir = tempfile::tempdir().unwrap();
    let repo = fake_repo(dir.path(), "acre", false, false);
    fs::write(repo.join("mockspace.toml"), "mock_dir = \"mock\"\n").unwrap();
    point_hooks_path_at_shook(&repo);
    let repos = vec![("acre".to_string(), repo.to_string_lossy().to_string())];
    let input = input_json("git commit -m hi", &repo.to_string_lossy());
    let out = run_gate(&repos, &input);
    assert!(
        !out.contains("\"permissionDecision\":\"deny\""),
        "git-shook's hooks path is not mockspace's; got: {out}",
    );
}

#[test]
fn gate_e2e_a_git_shook_hooks_path_counts_in_a_repo_that_adopted_mockspace() {
    // applets and homma: the mock directory, the launcher pin, and the hooks
    // path at git-shook's dispatcher, through which mockspace's hooks run.
    // That is full adoption, and reading the path as unset refused every
    // commit in them.
    let dir = tempfile::tempdir().unwrap();
    let repo = fake_repo(dir.path(), "applets", true, false);
    fs::write(
        repo.join("mockspace.toml"),
        "mock_dir = \"mock\"\nmockspace_branch = \"dev\"\n",
    )
    .unwrap();
    point_hooks_path_at_shook(&repo);
    let repos = vec![("applets".to_string(), repo.to_string_lossy().to_string())];
    let input = input_json("git commit -m hi", &repo.to_string_lossy());
    let out = run_gate(&repos, &input);
    assert!(
        !out.contains("\"permissionDecision\":\"deny\""),
        "mock dir, pin and git-shook's hooks path is full adoption; got: {out}",
    );
}

#[test]
fn gate_e2e_a_git_shook_hooks_path_with_the_mock_dir_still_wants_the_pin() {
    // The shook path counts once the repo adopted mockspace, and the gate
    // still names what is missing: here the pin, and not the hooks path.
    let dir = tempfile::tempdir().unwrap();
    let repo = fake_repo(dir.path(), "applets", true, false);
    fs::write(repo.join("mockspace.toml"), "mock_dir = \"mock\"\n").unwrap();
    point_hooks_path_at_shook(&repo);
    let repos = vec![("applets".to_string(), repo.to_string_lossy().to_string())];
    let input = input_json("git commit -m hi", &repo.to_string_lossy());
    let out = run_gate(&repos, &input);
    assert!(
        out.contains("\"permissionDecision\":\"deny\"") && out.contains("no launcher pin"),
        "the missing pin is still drift; got: {out}",
    );
    assert!(
        !out.contains("core.hooksPath is not set"),
        "git-shook's path in an adopted repo is the hooks surface; got: {out}",
    );
}

#[test]
fn gate_e2e_a_hooks_path_that_is_not_git_shooks_still_counts() {
    // The boundary, and the reason the check compares against the
    // directory git-shook generates rather than matching a spelling: any
    // other hooks path is still evidence that mockspace's hooks are wired,
    // so a repository carrying that and nothing else is still drift.
    let dir = tempfile::tempdir().unwrap();
    let repo = fake_repo(dir.path(), "acre", false, true);
    fs::write(repo.join("mockspace.toml"), "mock_dir = \"mock\"\n").unwrap();
    let repos = vec![("acre".to_string(), repo.to_string_lossy().to_string())];
    let input = input_json("git commit -m hi", &repo.to_string_lossy());
    let out = run_gate(&repos, &input);
    assert!(
        out.contains("\"permissionDecision\":\"deny\""),
        "a hooks path that is not git-shook's is still a surface; got: {out}",
    );
}

/// `repo` made a git repository, with `core.hooksPath` set to `value` as written.
fn set_hooks_path_value(repo: &Path, value: &str) {
    for args in [vec!["init", "--quiet"], vec!["config", "core.hooksPath", value]] {
        let out = std::process::Command::new("git")
            .args(&args)
            .current_dir(repo)
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}");
    }
}

/// git's common directory for `repo`, absolute, which is where git-shook
/// generates its dispatcher directory.
fn common_dir_of(repo: &Path) -> String {
    let out = std::process::Command::new("git")
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .current_dir(repo)
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// A link named `clone` to `target`, in a directory of its own which the
/// caller keeps.
fn linked_clone(target: &Path) -> (tempfile::TempDir, std::path::PathBuf) {
    let holder = tempfile::tempdir().unwrap();
    let link = holder.path().join("clone");
    std::os::unix::fs::symlink(target, &link).unwrap();
    (holder, link)
}

/// Whether the gate lets a commit in `repo` through, run on the repository as
/// it is reached by `reached`.
fn gate_allows(name: &str, reached: &Path) -> bool {
    let repos = vec![(name.to_string(), reached.to_string_lossy().to_string())];
    let input = input_json("git commit -m hi", &reached.to_string_lossy());
    !run_gate(&repos, &input).contains("\"permissionDecision\":\"deny\"")
}

#[test]
fn gate_e2e_a_spelling_of_git_shooks_directory_is_git_shooks_in_a_repo_with_neither_surface() {
    // The same directory spelled four other ways than git-shook writes it:
    // each is git-shook's alone in a repository with neither the mock
    // directory nor the pin, so none of them is a surface and none is drift.
    for spelling in ["relative", "trailing slash", "current directory step", "through a link"] {
        let dir = tempfile::tempdir().unwrap();
        let repo = fake_repo(dir.path(), "acre", false, false);
        fs::write(repo.join("mockspace.toml"), "mock_dir = \"mock\"\n").unwrap();
        set_hooks_path_value(&repo, "unset");
        let common = common_dir_of(&repo);
        let (_holder, link) = linked_clone(&repo);
        let (value, reached) = match spelling {
            "relative" => (".git/shook/hooks".to_string(), repo.clone()),
            "trailing slash" => (format!("{common}/shook/hooks/"), repo.clone()),
            "current directory step" => (format!("{common}/./shook/hooks"), repo.clone()),
            _ => (format!("{}/.git/shook/hooks", link.display()), link.clone()),
        };
        set_hooks_path_value(&repo, &value);
        assert!(
            gate_allows("acre", &reached),
            "{spelling}: {value} is git-shook's directory and counts as no surface"
        );
    }
}

#[test]
fn gate_e2e_git_shooks_directory_with_the_pin_and_no_mock_dir_names_the_mock_dir() {
    // The control, held as it was: the pin and git-shook's directory without
    // the mock directory is two surfaces of three, and the gate names the
    // directory that is missing and not the hooks path.
    let dir = tempfile::tempdir().unwrap();
    let repo = fake_repo(dir.path(), "applets", false, false);
    fs::write(
        repo.join("mockspace.toml"),
        "mock_dir = \"mock\"\nmockspace_branch = \"dev\"\n",
    )
    .unwrap();
    point_hooks_path_at_shook(&repo);
    let repos = vec![("applets".to_string(), repo.to_string_lossy().to_string())];
    let input = input_json("git commit -m hi", &repo.to_string_lossy());
    let out = run_gate(&repos, &input);
    assert!(
        out.contains("\"permissionDecision\":\"deny\"") && out.contains("is missing but other"),
        "the missing mock directory is drift; got: {out}",
    );
    assert!(
        !out.contains("core.hooksPath is not set"),
        "git-shook's path in a repo with the pin is the hooks surface; got: {out}",
    );
}

/// One state of a repo the gate asks about: the mock directory, the pin, whether a hooks path is set
/// and whether it counts, with what the gate does under the answer whole.
struct State {
    mock_dir: bool,
    pin:      bool,
    set:      bool,
    counts:   bool,
    denied:   bool,
}

/// Every state there is. A path that is set counts beside another surface, so it is left to say in a
/// repo with neither alone.
fn every_state() -> Vec<State> {
    let mut states = Vec::new();
    for (mock_dir, pin) in [(true, true), (true, false), (false, true), (false, false)] {
        for (set, counts) in [(false, false), (true, false), (true, true)] {
            if set && !counts && (mock_dir || pin) {
                continue;
            }
            let surfaces = [mock_dir, pin, counts].into_iter().filter(|s| *s).count();
            states.push(State {
                mock_dir,
                pin,
                set,
                counts,
                denied: surfaces == 1 || surfaces == 2,
            });
        }
    }
    states
}

/// The answer to `agent status` of a repo in `state`, with whether the path counts left out where
/// `older`, as a homma of before that field answers.
fn answer(state: &State, older: bool) -> Answer {
    let mut surfaces = serde_json::json!({
        "mockspace_toml": true,
        "mock_dir_name": "mock",
        "mock_dir": state.mock_dir,
        "launcher_pin": state.pin,
        "git_hooks_path": state.set,
    });
    if !older {
        surfaces["mockspace_hooks"] = state.counts.into();
    }
    Answer::Text(serde_json::json!({ "repos": [{ "surfaces": surfaces }] }).to_string())
}

/// Whether the gate refused, and what it wrote on standard error.
fn judged(answer: Answer) -> (bool, String) {
    let out = gate_in_a_workspace(Some("exit 0"), true, answer, false);
    (
        String::from_utf8_lossy(&out.stdout).contains("\"permissionDecision\":\"deny\""),
        String::from_utf8(out.stderr).unwrap(),
    )
}

#[test]
fn gate_e2e_a_homma_older_than_the_gate_is_judged_by_all_its_answer_decides() {
    // The older answer lacks whether the path counts and says whether one is set. That decides
    // every state but a path beside neither other surface, which alone goes through, and is said.
    let states = every_state();
    assert_eq!(states.len(), 9);
    let mut failed = Vec::new();
    for state in &states {
        let State {
            mock_dir,
            pin,
            set,
            counts,
            denied,
        } = *state;
        let named = format!("mock dir {mock_dir}, pin {pin}, path set {set}, counts {counts}");
        let whole = judged(answer(state, false));
        if whole != (denied, String::new()) {
            failed.push(format!("whole, {named}: {whole:?}"));
        }
        let undecided = set && !mock_dir && !pin;
        let (refused, said) = judged(answer(state, true));
        let said_so = said.contains("older than this gate") && said.lines().count() == 1;
        if refused != (denied && !undecided) || said_so != undecided || said.is_empty() == undecided
        {
            failed.push(format!("older, {named}: {refused} {said:?}"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn gate_e2e_a_homma_older_than_the_gate_is_still_asked_for_the_shared_configs() {
    let undecided = State {
        mock_dir: false,
        pin:      false,
        set:      true,
        counts:   true,
        denied:   true,
    };
    let out = gate_in_a_workspace(
        Some("echo '  deny.toml is missing, and is required here'; exit 1"),
        true,
        answer(&undecided, true),
        false,
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("\"permissionDecision\":\"deny\""),
        "{stdout}"
    );
    assert!(stdout.contains("deny.toml is missing"), "{stdout}");
    assert!(!stdout.contains("launcher pin"), "{stdout}");
}

#[test]
fn the_gate_counts_the_hooks_path_as_the_reader_reads_it_over_every_spelling() {
    // In a repository with neither the mock directory nor the pin, a value that names git-shook's
    // directory is no surface and the commit goes through, and any other is one surface of three.
    // Every spelling is judged before the test says which failed.
    let spellings: [(&str, bool); 14] = [
        ("as git-shook writes it", true),
        ("relative", true),
        ("trailing slash", true),
        ("current directory step", true),
        ("through a link to the clone", true),
        ("through a link to the git directory", true),
        ("a step back after a directory that is there", true),
        ("outside the clone with no link", false),
        ("a lookalike relative", false),
        ("relative with a parent not made", false),
        ("a home", false),
        ("a step back after a directory that is not there", false),
        ("a link that points nowhere", false),
        ("slashes alone", false),
    ];
    let mut failed = Vec::new();
    for (spelling, is_shook) in spellings {
        let dir = tempfile::tempdir().unwrap();
        let repo = fake_repo(dir.path(), "acre", false, false);
        fs::write(repo.join("mockspace.toml"), "mock_dir = \"mock\"\n").unwrap();
        set_hooks_path_value(&repo, "unset");
        let common = common_dir_of(&repo);
        let (_holder, link) = linked_clone(&repo);
        let alias = dir.path().join("alias");
        std::os::unix::fs::symlink(repo.join(".git"), &alias).unwrap();
        // git-shook's directory is not made, so a link to it points nowhere.
        let nowhere = dir.path().join("nowhere");
        std::os::unix::fs::symlink(repo.join(".git/shook/hooks"), &nowhere).unwrap();
        let outside = tempfile::tempdir().unwrap();
        fs::create_dir_all(outside.path().join("shook/hooks")).unwrap();
        let mut reached = repo.clone();
        let value = match spelling {
            "as git-shook writes it" => format!("{common}/shook/hooks"),
            "relative" => ".git/shook/hooks".to_string(),
            "trailing slash" => format!("{common}/shook/hooks/"),
            "current directory step" => format!("{common}/./shook/hooks"),
            "through a link to the clone" => {
                reached.clone_from(&link);
                format!("{}/.git/shook/hooks", link.display())
            },
            "through a link to the git directory" => format!("{}/shook/hooks", alias.display()),
            "a step back after a directory that is there" => {
                format!("{common}/objects/../shook/hooks")
            },
            "outside the clone with no link" => format!("{}/shook/hooks", outside.path().display()),
            "a lookalike relative" => "shook/hooks".to_string(),
            "relative with a parent not made" => "tooling/hooks".to_string(),
            "a home" => "~/.git/shook/hooks".to_string(),
            "a step back after a directory that is not there" => {
                format!("{common}/missing/../shook/hooks")
            },
            "a link that points nowhere" => nowhere.display().to_string(),
            _ => "//".to_string(),
        };
        set_hooks_path_value(&repo, &value);
        if gate_allows("acre", &reached) != is_shook {
            failed.push(format!("{spelling}: {value}"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
